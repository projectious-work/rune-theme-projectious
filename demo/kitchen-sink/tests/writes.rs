//! The gallery writes no file unless the person asks for one (`theme-gallery`, GAL-011).
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};

/// Lets one test at a time copy and start a program. A process that another test starts during the copy holds the
/// new file open for writing, and Linux then refuses to start it ("text file busy").
static ONE_START: Mutex<()> = Mutex::new(());

fn files(folder: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(folder).expect("reads") {
        let path = entry.expect("an entry").path();
        // Folders count too: an empty one is also a trace.
        if path.is_dir() {
            all.extend(files(&path));
        }
        all.push(path);
    }
    all.sort();
    all
}

/// Starts the gallery as the app bundle in which "Measure" is offered. Gives what is in its folder before and after.
fn traces(name: &str, arguments: &[&str]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let _guard = ONE_START.lock().unwrap_or_else(PoisonError::into_inner);
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&home);
    let inside = home.join("gallery.app/Contents/MacOS");
    std::fs::create_dir_all(&inside).expect("makes the bundle");
    let program = inside.join("kitchen-sink");
    std::fs::copy(env!("CARGO_BIN_EXE_kitchen-sink"), &program).expect("copies");
    let before = files(&home);
    let status = Command::new(&program)
        .args(arguments)
        .current_dir(&home)
        .env_clear()
        // Rune finds no screen here, so a start without arguments ends when it would open the window.
        .envs([("HOME", &home), ("TMPDIR", &home), ("XDG_RUNTIME_DIR", &home)])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("starts");
    assert!(arguments.is_empty() || status.success(), "{name}: {status}");
    (before, files(&home))
}

#[test]
fn a_plain_start_writes_nothing() {
    let (before, after) = traces("plain-start", &[]);
    assert_eq!(before, after);
}

#[test]
fn a_picture_is_the_only_file() {
    let picture = ["--size", "1000x700", "--scale", "1", "--at", "1", "--settle", "--snap", "picture.png"];
    let (before, after) = traces("one-picture", &picture);
    let new: Vec<_> = after.iter().filter(|path| !before.contains(path)).collect();
    assert_eq!(new.len(), 1, "{new:?}");
    assert!(new[0].ends_with("picture.png"), "{new:?}");
}
