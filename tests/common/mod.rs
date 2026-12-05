//! The test harness: a realm copied into a scratch directory, a kernel hosting it, a player,
//! and a REPL-shaped way to issue requests, so a test reads like a session at the `ikigai`
//! REPL (`source urn:resmud:look`, `sink urn:resmud:verb:name:take lamp`).
//!
//! The scratch directory is laid out as the repository is: the realm under `realm/first/`,
//! and beside `realm/` the characters' atoms, `character/` and `carries/`, which belong to no
//! realm (travel decision 1). A test names a file by the path it has always used
//! (`carries/alice.ttl`, `thing/lamp.ttl`), and [`World::path`] finds it.
#![allow(dead_code)] // each test binary uses part of the harness

use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use futures::executor::block_on;
use resmud::ikigai_core::{
    ArgRef, Capability, EndpointSpace, Error, Exact, FnEndpoint, Iri, Kernel, ReprType,
    Representation, Request, Result, Scope, Space, Verb,
};
use resmud::Realm;

/// The seed of the test author's Ed25519 key. A TEST key, generated for this suite and
/// never used anywhere else.
pub const ALICE_SEED: [u8; 32] = [
    0x52, 0x65, 0x73, 0x4d, 0x55, 0x44, 0x20, 0x74, 0x65, 0x73, 0x74, 0x20, 0x6b, 0x65, 0x79, 0x2c,
    0x20, 0x6e, 0x65, 0x76, 0x65, 0x72, 0x20, 0x72, 0x65, 0x61, 0x6c, 0x2e, 0x20, 0x30, 0x30, 0x31,
];

/// Where the test author's private key resolves: the player's own, held by the test host,
/// never by the realm.
pub const ALICE_PRIVATE_KEY: &str = "urn:example:key:alice";

/// A PEM document of `label` around `der`.
fn pem(label: &str, der: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(der);
    let mut out = format!("-----BEGIN {label}-----\n");
    for chunk in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(chunk).unwrap());
        out.push('\n');
    }
    out.push_str(&format!("-----END {label}-----\n"));
    out
}

/// The PKCS8 private key for an Ed25519 seed (RFC 8410).
pub fn private_pem(seed: &[u8; 32]) -> String {
    let mut der = vec![
        0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04,
        0x20,
    ];
    der.extend_from_slice(seed);
    pem("PRIVATE KEY", &der)
}

/// The SPKI public key for a raw Ed25519 public key (RFC 8410).
pub fn public_pem(raw: &[u8]) -> String {
    let mut der = vec![
        0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
    ];
    der.extend_from_slice(raw);
    pem("PUBLIC KEY", &der)
}

/// The value of `sig:signer` in a signature graph: the raw public key, base64.
fn signer(graph: &str) -> Vec<u8> {
    let at = graph
        .find("sign#signer>")
        .or_else(|| graph.find("sig:signer"))
        .unwrap_or_else(|| panic!("no sig:signer in\n{graph}"));
    let rest = &graph[at..];
    let open = rest.find('"').unwrap() + 1;
    let close = open + rest[open..].find('"').unwrap();
    base64::engine::general_purpose::STANDARD
        .decode(&rest[open..close])
        .unwrap()
}

/// Copy the directory `from` into `to`, recursively.
pub fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The sample realm, copied from the repository's `realm/first` into `root`, and its
/// characters' atoms from the repository's `character/` and `carries/` into `base` beside
/// it: the one copy every sample world starts from, so a change to the sample's layout
/// changes them all.
fn sample(root: &Path, base: &Path) {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    copy_dir(&repository.join("realm/first"), root);
    for dir in ["character", "carries"] {
        copy_dir(&repository.join(dir), &base.join(dir));
    }
}

/// The line of the sample's `realm/first/shape.ttl` that ends the realm's floor and begins
/// its customs (what the first realm admits). [`World::with_shapes`] keeps what is above it.
pub const CUSTOMS: &str = "# ---- customs: what this realm admits ----";

/// A second TEST key, for a signer who is not alice.
pub const MALLORY_SEED: [u8; 32] = [7; 32];

/// Where the second test key resolves.
pub const MALLORY_PRIVATE_KEY: &str = "urn:example:key:mallory";

/// The host's own names: the players' private keys, which the realm never holds.
fn keys() -> Arc<dyn Space> {
    let key = |name: &'static str, seed: &[u8; 32]| {
        let private = private_pem(seed);
        FnEndpoint::new(name, move |_| {
            Ok(Representation::new(
                ReprType::new("application/x-pem-file"),
                private.clone().into_bytes(),
            ))
        })
    };
    Arc::new(
        EndpointSpace::new()
            .bind(
                Exact::new(ALICE_PRIVATE_KEY),
                key("test-key-alice", &ALICE_SEED),
            )
            .bind(
                Exact::new(MALLORY_PRIVATE_KEY),
                key("test-key-mallory", &MALLORY_SEED),
            ),
    )
}

/// A realm in a scratch directory (its base: `realm/first/`, `character/`, `carries/`), the
/// kernel hosting it, and its one player.
pub struct World {
    pub dir: tempfile::TempDir,
    pub realm: Realm,
    pub kernel: Arc<Kernel>,
}

impl World {
    /// The `first` realm, copied from the repository's `realm/first` into a fresh scratch
    /// directory, and its characters' atoms from the repository's `character/` and `carries/`
    /// beside it, with the test author's public key registered.
    pub fn new() -> World {
        World::prepared(sample)
    }

    /// The `first` realm, as [`World::new`] copies it, with a `shape.ttl` of the realm's floor
    /// (the sample's shapes up to the [`CUSTOMS`] line) and then `turtle`, a test's own shapes.
    ///
    /// Why the floor and not the whole sample: a test that brings its own shapes tests them
    /// alone, as it did before the first realm had customs of its own. The first realm admits
    /// no weapon, so a test of a shape that refuses a weapon would otherwise read two lines,
    /// its own and the realm's, and no longer test its own. [`World::new`] keeps the whole
    /// sample, customs and all. The harness panics if the sample has no [`CUSTOMS`] line, so
    /// it can never keep or drop the realm's customs without saying so.
    ///
    /// The shapes are written before the first request, because the realm reads its files
    /// through the kernel's cache, so a change written behind its back is not seen.
    pub fn with_shapes(turtle: &str) -> World {
        World::prepared(|root, base| {
            sample(root, base);
            let path = root.join("shape.ttl");
            let sample = std::fs::read_to_string(&path).unwrap();
            let at = sample
                .lines()
                .position(|line| line == CUSTOMS)
                .unwrap_or_else(|| {
                    panic!(
                        "realm/first/shape.ttl has no line \"{CUSTOMS}\", so the harness cannot \
                         tell the realm's floor from its customs"
                    )
                });
            let mut shapes: String = sample
                .lines()
                .take(at)
                .flat_map(|line| [line, "\n"])
                .collect();
            shapes.push('\n');
            shapes.push_str(turtle);
            std::fs::write(path, shapes).unwrap();
        })
    }

    /// A `first` realm whose files `fill` writes into a fresh scratch directory: the realm's
    /// own into its root (`realm/first/`), a character's into the base beside it
    /// (`character/`, `carries/`). All three directories exist and are empty when `fill`
    /// runs, since the realm serves a character's atoms only from directories that exist.
    /// The test author's public key is registered after.
    pub fn prepared(fill: impl FnOnce(&Path, &Path)) -> World {
        let dir = tempfile::tempdir().unwrap();
        let base: PathBuf = dir.path().to_path_buf();
        let realm = Realm::new("first", &base).unwrap();
        let root: PathBuf = realm.root().to_path_buf();
        for made in [root.clone(), base.join("character"), base.join("carries")] {
            std::fs::create_dir_all(made).unwrap();
        }
        fill(&root, &base);
        let kernel = Arc::new(resmud::kernel(&realm, vec![keys()]).unwrap());
        let world = World { dir, realm, kernel };
        // Register the author's public key, derived from the private key by signing once.
        let graph = world.text(
            world.issue(
                Request::new(Verb::Source, iri("urn:sign:sign"))
                    .with_arg("in", ArgRef::Inline(b"register".to_vec()))
                    .with_arg("key", ArgRef::Inline(ALICE_PRIVATE_KEY.as_bytes().to_vec())),
                &Capability::root(),
                Scope::empty(),
            ),
        );
        std::fs::write(
            root.join("author/alice.pub.pem"),
            public_pem(&signer(&graph)),
        )
        .unwrap();
        world
    }

    /// The realm's directory, `realm/first/` in the scratch directory.
    pub fn root(&self) -> &Path {
        self.realm.root()
    }

    /// The scratch directory the realm was opened at: it holds `realm/`, and beside it the
    /// characters' atoms in `character/` and `carries/`.
    pub fn base(&self) -> &Path {
        self.realm.base()
    }

    /// Where the file a test calls `rel` is: a character's atom (`character/…`) or what it
    /// carries (`carries/…`) beside `realm/`, where they live outside every realm, and any
    /// other under the realm's own directory. So a test keeps the path it always named.
    pub fn path(&self, rel: &str) -> PathBuf {
        if rel.starts_with("character/") || rel.starts_with("carries/") {
            self.base().join(rel)
        } else {
            self.root().join(rel)
        }
    }

    /// Alice's capability: a player playing the character `alice`.
    pub fn alice(&self) -> Capability {
        resmud::player(&self.realm, "alice")
    }

    /// Issue `request` under `cap` in `scope`.
    pub fn issue(
        &self,
        request: Request,
        cap: &Capability,
        scope: Scope,
    ) -> Result<Representation> {
        block_on(self.kernel.issue_in(request, cap, scope))
    }

    /// The answer as text, or a panic naming the error.
    pub fn text(&self, answer: Result<Representation>) -> String {
        match answer {
            Ok(rep) => String::from_utf8(rep.bytes).unwrap(),
            Err(e) => panic!("refused: {e:?}"),
        }
    }

    /// One REPL line, as alice, in her personal corridor: `source <iri> [k=v …] [value]` or
    /// `sink <iri> [k=v …] [value]`. A trailing bare value is the `content` of a sink, as
    /// the REPL pipes it.
    pub fn play(&self, line: &str) -> Result<String> {
        self.play_as(line, &self.alice(), resmud::corridor("alice"))
    }

    /// One REPL line under `cap` in `scope`.
    pub fn play_as(&self, line: &str, cap: &Capability, scope: Scope) -> Result<String> {
        let request = repl(line);
        self.issue(request, cap, scope)
            .map(|rep| String::from_utf8(rep.bytes).unwrap())
    }
}

pub fn iri(s: &str) -> Iri {
    Iri::parse(s).unwrap()
}

/// A REPL line as a request: the verb, the target, `k=v` arguments, and a bare value as the
/// `content` the REPL routes a sink's trailing value to.
pub fn repl(line: &str) -> Request {
    let mut words = line.split_whitespace();
    let verb = match words.next() {
        Some("source") => Verb::Source,
        Some("sink") => Verb::Sink,
        Some("exists") => Verb::Exists,
        other => panic!("not a REPL verb: {other:?}"),
    };
    let mut request = Request::new(verb, iri(words.next().expect("a target")));
    for word in words {
        match word.split_once('=') {
            Some((k, v)) => request = request.with_arg(k, ArgRef::Inline(v.as_bytes().to_vec())),
            None => request = request.with_arg("content", ArgRef::Inline(word.as_bytes().to_vec())),
        }
    }
    request
}

/// Whether `answer` is the error variant `want` names.
pub fn is(answer: &Result<String>, want: fn(&Error) -> bool) -> bool {
    matches!(answer, Err(e) if want(e))
}

/// The `polish` verb a player writes: set the description of the thing it is run on.
pub const POLISH: &str = r#"; polish: make a thing shine.
(graph
  (prefix (rm "https://iriref.org/resmud/core#"))
  ((iri "urn:resmud:argument:name:target") rm:description "A brass lamp, polished until it shines."))
"#;

impl World {
    /// Alice's signature graph over `source`, made by `urn:sign:sign` with her own key.
    pub fn sign(&self, source: &str) -> String {
        self.sign_with(ALICE_PRIVATE_KEY, source)
    }

    /// A signature graph over `source` made with the private key at `key`.
    pub fn sign_with(&self, key: &str, source: &str) -> String {
        self.text(
            self.issue(
                Request::new(Verb::Source, iri("urn:sign:sign"))
                    .with_arg("in", ArgRef::Inline(source.as_bytes().to_vec()))
                    .with_arg("key", ArgRef::Inline(key.as_bytes().to_vec())),
                &self.alice(),
                resmud::corridor("alice"),
            ),
        )
    }

    /// Write one part (`source`, `signature`, `author`) of verb `name`, as alice.
    pub fn publish_part(&self, name: &str, part: &str, body: &str) {
        let write = Request::new(
            Verb::Sink,
            iri(&format!("urn:resmud:verb:id:{name}:{part}")),
        )
        .with_arg("content", ArgRef::Inline(body.as_bytes().to_vec()));
        self.text(self.issue(write, &self.alice(), resmud::corridor("alice")));
    }

    /// Publish verb `name` as alice: its source, the signature graph given, and her as its
    /// author, each written through its name.
    pub fn publish_with(&self, name: &str, source: &str, signature: &str) {
        for (part, body) in [
            ("source", source),
            ("signature", signature),
            ("author", "alice\n"),
        ] {
            self.publish_part(name, part, body);
        }
    }

    /// Publish verb `name` as alice, signed by her.
    pub fn publish(&self, name: &str, source: &str) {
        let signature = self.sign(source);
        self.publish_with(name, source, &signature);
    }

    /// A file of the realm, or of a character beside it ([`World::path`]), as text.
    pub fn file(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path(rel)).unwrap()
    }
}

impl World {
    /// The door for alice: the `ikigai` REPL over this world's kernel, in her corridor.
    pub fn door(&self) -> resmud::door::Door {
        resmud::door::Door::new(Arc::clone(&self.kernel), &self.realm, "alice")
    }

    /// A door that resolves under `cap` in `scope`.
    pub fn door_as(&self, cap: &Capability, scope: Scope) -> resmud::door::Door {
        resmud::door::Door::with(Arc::clone(&self.kernel), cap.clone(), scope)
    }
}

/// A world of several realms in a scratch directory, laid out as the repository is
/// (`realm/{realm}/` for each realm, and beside `realm/` the characters' atoms, `character/`
/// and `carries/`), the kernel hosting them all ([`resmud::kernel_of`]) and alice, its one
/// player ([`resmud::player_of`]).
pub struct Host {
    pub dir: tempfile::TempDir,
    pub realms: Vec<Realm>,
    pub kernel: Arc<Kernel>,
}

impl Host {
    /// The realms named `realms`, in that host order, each copied from the repository's
    /// `realm/{realm}`, with the repository's `character/`, `carries/` and `portal/` beside
    /// them.
    pub fn new(realms: &[&str]) -> Host {
        Host::prepared(realms, |_| {}).unwrap_or_else(|e| panic!("the host did not open: {e:?}"))
    }

    /// The realms named `realms`, copied as [`Host::new`] copies them, and then changed by `fill`,
    /// which is given the scratch directory (the base: `realm/`, `character/`, `carries/`),
    /// before the host opens. The host's refusal to open, if it refuses.
    pub fn prepared(names: &[&str], fill: impl FnOnce(&Path)) -> Result<Host> {
        let dir = tempfile::tempdir().unwrap();
        let base: PathBuf = dir.path().to_path_buf();
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut realms = Vec::new();
        for name in names {
            let realm = Realm::new(name, &base).unwrap();
            copy_dir(&repository.join("realm").join(name), realm.root());
            realms.push(realm);
        }
        for made in ["character", "carries", "portal"] {
            copy_dir(&repository.join(made), &base.join(made));
        }
        fill(&base);
        let kernel = Arc::new(resmud::kernel_of(&realms, vec![keys()])?);
        Ok(Host {
            dir,
            realms,
            kernel,
        })
    }

    /// The scratch directory the realms were opened at.
    pub fn base(&self) -> &Path {
        self.dir.path()
    }

    /// Where the file `rel` is, relative to the base: `realm/forge/thing/blaster.ttl`,
    /// `character/alice.ttl`.
    pub fn path(&self, rel: &str) -> PathBuf {
        self.base().join(rel)
    }

    /// A file of the world, by its path relative to the base, as text.
    pub fn file(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path(rel)).unwrap()
    }

    /// Alice's capability: a player playing the character `alice` in every hosted realm.
    pub fn alice(&self) -> Capability {
        resmud::player_of(&self.realms, "alice")
    }

    /// Issue `request` under `cap` in `scope`.
    pub fn issue(
        &self,
        request: Request,
        cap: &Capability,
        scope: Scope,
    ) -> Result<Representation> {
        block_on(self.kernel.issue_in(request, cap, scope))
    }

    /// One REPL line, as alice, in her personal corridor (see [`World::play`]).
    pub fn play(&self, line: &str) -> Result<String> {
        self.play_as(line, &self.alice(), resmud::corridor("alice"))
    }

    /// One REPL line under `cap` in `scope`.
    pub fn play_as(&self, line: &str, cap: &Capability, scope: Scope) -> Result<String> {
        let request = repl(line);
        self.issue(request, cap, scope)
            .map(|rep| String::from_utf8(rep.bytes).unwrap())
    }
}

/// Alice's character atom as the repository writes it, with her place `room`: her label and
/// description unchanged.
pub fn alice_in(room: &str) -> String {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let atom = std::fs::read_to_string(repository.join("character/alice.ttl")).unwrap();
    let at = "<urn:resmud:room:id:kitchen> rms:contains <urn:resmud:character:id:alice> .";
    assert!(
        atom.contains(at),
        "character/alice.ttl no longer places her in the kitchen"
    );
    atom.replace(
        at,
        &format!("<urn:resmud:room:id:{room}> rms:contains <urn:resmud:character:id:alice> ."),
    )
}

/// What alice carries, as a carries atom listing `things`.
pub fn alice_carrying(things: &[&str]) -> String {
    let mut atom = String::from("@prefix rm:   <https://iriref.org/resmud/core#> .\n\n");
    for thing in things {
        atom.push_str(&format!(
            "<urn:resmud:character:id:alice> rm:carries <urn:resmud:thing:id:{thing}> .\n"
        ));
    }
    atom
}

impl Host {
    /// The walk (docs/design/travel.md, "The play in one walk"): the three realms, `first`,
    /// `forge` and `grove`, with the portals beside them, and alice in the forge's smithy
    /// carrying the lamp and the blaster.
    pub fn travel() -> Host {
        Host::traveling("smithy", &["lamp", "blaster"], |_| {})
    }

    /// The three realms and the portals, with alice in `room` carrying `things`, and then
    /// `fill` given the base, before the host opens. The copy of the kitchen's contents is
    /// emptied, so a thing she carries is held once; the repository's own `character/`,
    /// `carries/` and `realm/first/content/kitchen.ttl` are never touched.
    pub fn traveling(room: &str, things: &[&str], fill: impl FnOnce(&Path)) -> Host {
        Host::prepared(&["first", "forge", "grove"], |base| {
            std::fs::write(base.join("character/alice.ttl"), alice_in(room)).unwrap();
            std::fs::write(base.join("carries/alice.ttl"), alice_carrying(things)).unwrap();
            std::fs::write(
                base.join("realm/first/content/kitchen.ttl"),
                "@prefix rms:  <https://iriref.org/resmud/space#> .\n",
            )
            .unwrap();
            fill(base);
        })
        .unwrap_or_else(|e| panic!("the host did not open: {e:?}"))
    }

    /// Every file under `realm/`, `portal/` and `carries/`, and alice's character atom, by
    /// its path relative to the base, with its bytes: what a crossing may not change, and
    /// the one atom it may.
    pub fn snapshot(&self) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        fn walk(dir: &Path, base: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, base, out);
                } else {
                    let rel = path.strip_prefix(base).unwrap().to_path_buf();
                    out.insert(rel, std::fs::read(&path).unwrap());
                }
            }
        }
        let mut out = std::collections::BTreeMap::new();
        for dir in ["realm", "portal", "carries"] {
            walk(&self.base().join(dir), self.base(), &mut out);
        }
        let alice = PathBuf::from("character/alice.ttl");
        out.insert(
            alice.clone(),
            std::fs::read(self.base().join(&alice)).unwrap(),
        );
        out
    }
}

/// The war golem (docs/design/travel.md, "A war golem tries the garden"; Q8): a character
/// whose own atom says it is a character that does damage 6, and nothing about weapons, in
/// the glade. A traveler must be a character to `go`, and the realm's untyped floor refuses a
/// character atom that says it is no kind at all, so it says `a rm:Character`; that it is a
/// weapon is left to entailment (rm:damage's domain is rm:Weapon, rdfs2). With `damage` false
/// it is the same golem with no `rm:damage` line.
pub fn golem(damage: bool) -> String {
    let mut atom = String::from(
        "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
         @prefix rms:  <https://iriref.org/resmud/space#> .\n\
         @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n\
         <urn:resmud:character:id:golem> a rm:Character ;\n    \
         rdfs:label \"war golem\" ;\n",
    );
    if damage {
        atom.push_str("    rm:damage 6 ;\n");
    }
    atom.push_str(
        "    rm:description \"A war golem of riveted iron, taller than the door it came through.\" .\n\n\
         <urn:resmud:room:id:glade> rms:contains <urn:resmud:character:id:golem> .\n",
    );
    atom
}

impl Host {
    /// The three realms and the portals, with alice in the glade carrying nothing, and the war
    /// golem ([`golem`]) beside her with an empty carries atom of its own.
    pub fn with_golem(damage: bool) -> Host {
        Host::traveling("glade", &[], |base| {
            std::fs::write(base.join("character/golem.ttl"), golem(damage)).unwrap();
            std::fs::write(
                base.join("carries/golem.ttl"),
                "@prefix rm:   <https://iriref.org/resmud/core#> .\n",
            )
            .unwrap();
        })
    }

    /// The golem's player's capability ([`resmud::player_of`]).
    pub fn golem_player(&self) -> Capability {
        resmud::player_of(&self.realms, "golem")
    }

    /// One REPL line, as the golem's player, in its personal corridor.
    pub fn play_golem(&self, line: &str) -> Result<String> {
        self.play_as(line, &self.golem_player(), resmud::corridor("golem"))
    }

    /// Every file under the base, by its path relative to it, with its bytes.
    pub fn everything(&self) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        fn walk(dir: &Path, base: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, base, out);
                } else {
                    let rel = path.strip_prefix(base).unwrap().to_path_buf();
                    out.insert(rel, std::fs::read(&path).unwrap());
                }
            }
        }
        let mut out = std::collections::BTreeMap::new();
        walk(self.base(), self.base(), &mut out);
        out
    }
}
