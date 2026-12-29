//! The words of the command line start the gallery in the state that they name (`theme-gallery`, GAL-008).

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const PAGE: &str = "page=page-dialogs";

/// Starts the gallery with these arguments; it makes a picture without a window and ends.
fn start(name: &str, arguments: &[&str]) -> (PathBuf, Child) {
    let picture = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    let _ = std::fs::remove_file(&picture);
    let run = Command::new(env!("CARGO_BIN_EXE_kitchen-sink"))
        .args(["--size", "1000x700", "--scale", "1", "--at", "1", "--settle", "--snap"])
        .arg(&picture)
        .args(arguments)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the gallery starts");
    (picture, run)
}

#[test]
fn each_argument_changes_the_picture() {
    let runs = [
        start("start", &[]),
        start("page", &[PAGE]),
        start("open", &[PAGE, "open=dialog-fit"]),
        start("compare", &[PAGE, "compare"]),
        start("contrast", &[PAGE, "contrast"]),
        start("neutral", &[PAGE, "neutral"]),
    ];
    let pictures: Vec<(PathBuf, Vec<u8>)> = runs
        .into_iter()
        .map(|(picture, mut run)| {
            assert!(run.wait().expect("the gallery ends").success(), "{}", picture.display());
            let bytes = std::fs::read(&picture).expect("a picture");
            (picture, bytes)
        })
        .collect();
    for (n, (name, bytes)) in pictures.iter().enumerate() {
        for (other, others) in &pictures[..n] {
            assert!(bytes != others, "{} and {} show the same", name.display(), other.display());
        }
    }
}
