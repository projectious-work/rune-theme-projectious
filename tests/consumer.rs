//! Compiles the application in `tests/consumer/`, which is no member of this workspace, and checks
//! that its dependency tree has one `rune` and one `rune-kit` (TFN-003). The application does not turn
//! on Rune's feature `woff2`, so it also shows the report of missing fonts (FRG-006, FRG-008).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The target directory of this workspace: the consumer reuses the Rune compiled for the checks.
fn target() -> PathBuf {
    let own = Path::new(env!("CARGO_TARGET_TMPDIR"));
    own.parent().expect("tmp lies in target/").to_owned()
}

fn cargo(arguments: &[&str]) -> String {
    let output = Command::new(env!("CARGO"))
        .args(arguments)
        .arg("--offline")
        .current_dir(root().join("tests/consumer"))
        .env("CARGO_TARGET_DIR", target())
        .output()
        .expect("start cargo");
    assert!(
        output.status.success(),
        "cargo {arguments:?} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("cargo prints UTF-8")
}

#[test]
fn an_application_with_the_same_revision_compiles_and_has_one_rune() {
    // Cargo removes the packages that the consumer does not need, and keeps all versions.
    std::fs::copy(
        root().join("Cargo.lock"),
        root().join("tests/consumer/Cargo.lock"),
    )
    .expect("copy the lock file");

    let shown = cargo(&["run", "--quiet"]);
    let spec = common::toml("docs/specs/font-registration/v1/interfaces.toml");
    let fonts = common::list(&spec, "font");
    let names: Vec<&str> = fonts.iter().map(|f| common::string(f, "name")).collect();
    let message = spec["message"].as_table().expect("a table");
    let message = common::string(message, "text").replace("{fonts}", &names.join(", "));
    let shown: Vec<&str> = shown.lines().skip(1).collect();
    assert_eq!(shown, [names.join("|"), message]);

    let tree = cargo(&["tree", "--prefix", "none", "--format", "{p}"]);
    for name in ["rune", "rune-kit"] {
        let mut packages: Vec<&str> = tree
            .lines()
            .map(|line| line.trim_end_matches(" (*)"))
            .filter(|line| line.split(' ').next() == Some(name))
            .collect();
        packages.sort_unstable();
        packages.dedup();
        assert_eq!(packages.len(), 1, "{packages:?}");
    }
}
