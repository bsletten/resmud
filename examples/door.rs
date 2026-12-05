//! Play the sample realm at a prompt, through the first door: `cargo run --example door`.
//!
//! ```text
//! cargo run --example door                    # alice, in a scratch copy of the sample
//! cargo run --example door -- <dir> <name>    # the character <name>, in the realm `first` at <dir>
//! ```
//!
//! A directory here is the one that holds `realm/first/` and, beside `realm/`, the
//! characters' atoms in `character/` and `carries/`, which belong to no realm (travel decision
//! 1): the repository's own root is one. With no directory, those three are copied into a
//! scratch directory first, so playing never changes the repository; give a directory to play
//! in place (every move writes its files). Type `look`, `help`, `go east`, `take lamp`, and
//! `quit` to leave.
//! Running a verb a player wrote needs one published and signed by its author, which this
//! example does not do: it holds no author's key.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use resmud::door::{serve, Door};
use resmud::Realm;

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let given = args.next().map(PathBuf::from);
    let character = args.next().unwrap_or_else(|| "alice".to_string());
    let scratch;
    let base = match given {
        Some(dir) => dir,
        None => {
            scratch = match tempfile::tempdir() {
                Ok(dir) => dir,
                Err(e) => {
                    eprintln!("Could not make a scratch directory: {e}.");
                    return ExitCode::FAILURE;
                }
            };
            let base = scratch.path().to_path_buf();
            let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
            for dir in ["realm/first", "character", "carries"] {
                if let Err(e) = copy_dir(&repository.join(dir), &base.join(dir)) {
                    eprintln!("Could not copy the sample realm: {e}.");
                    return ExitCode::FAILURE;
                }
            }
            base
        }
    };
    let realm = match Realm::new("first", &base) {
        Ok(realm) => realm,
        Err(e) => {
            eprintln!("{}", resmud::refusal(&e));
            return ExitCode::FAILURE;
        }
    };
    let kernel = match resmud::kernel(&realm, Vec::new()) {
        Ok(kernel) => Arc::new(kernel),
        Err(e) => {
            eprintln!("The realm could not be opened: {e}.");
            return ExitCode::FAILURE;
        }
    };
    let door = Door::new(kernel, &realm, &character);
    println!("Type look to look around, help to see what you can do here, and quit to leave.");
    match serve(&door, std::io::stdin().lock(), std::io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("The door closed: {e}.");
            ExitCode::FAILURE
        }
    }
}
