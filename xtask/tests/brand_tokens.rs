//! Runs the generator on copies of the workspace files and checks every cause of failure.

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sha2::{Digest as _, Sha256};

const FILES: [&str; 6] = [
    "brand/source.toml",
    "brand/brand.yaml",
    "brand/tokens.json",
    "brand/supplement.toml",
    "brand/charts.toml",
    "src/brand.rs",
];

/// Files whose hash alone is checked.
const FONTS: [&str; 6] = [
    "brand/fonts/plus-jakarta-sans-latin-variable.woff2",
    "brand/fonts/source-sans-3-latin-variable.woff2",
    "brand/fonts/ibm-plex-mono-latin-400.woff2",
    "brand/fonts/licenses/plus-jakarta-sans-OFL.txt",
    "brand/fonts/licenses/source-sans-3-OFL.txt",
    "brand/fonts/licenses/ibm-plex-mono-OFL.txt",
];

/// A copy of the files that the generator reads and writes, removed when the test ends.
struct Workspace(PathBuf);

impl Workspace {
    fn new(test: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
        fs::remove_dir_all(&root).ok();
        for directory in ["brand/fonts/licenses", "src"] {
            fs::create_dir_all(root.join(directory)).expect("create the copy");
        }
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for file in FILES.into_iter().chain(FONTS) {
            fs::copy(repository.join(file), root.join(file)).expect("copy a file");
        }
        Self(root)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).expect("read a file")
    }

    fn write(&self, file: &str, content: impl AsRef<[u8]>) {
        fs::write(self.0.join(file), content).expect("write a file");
    }

    /// Replaces the first occurrence of `old`.
    fn edit(&self, file: &str, old: &str, new: &str) {
        let text = self.read(file);
        assert!(text.contains(old), "{file} contains {old}");
        self.write(file, text.replacen(old, new, 1));
    }

    /// Records the present SHA-256 of a snapshot file, as a new brand release would.
    fn correct_hash(&self, file: &str) {
        let name = file.trim_start_matches("brand/");
        let hash = self.hash(file);
        let record = self.read("brand/source.toml");
        let (before, entry) = record
            .split_once(&format!("name = \"{name}\""))
            .expect("the file has an entry");
        let (path, old) = entry.split_once("sha256 = \"").expect("a hash");
        let rest = &old[64..];
        self.write(
            "brand/source.toml",
            format!("{before}name = \"{name}\"{path}sha256 = \"{hash}{rest}"),
        );
    }

    fn hash(&self, file: &str) -> String {
        Sha256::digest(self.read(file))
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(arguments)
            .current_dir(&self.0)
            .output()
            .expect("run the generator")
    }

    #[track_caller]
    fn succeeds(&self, arguments: &[&str]) {
        let output = self.run(arguments);
        assert_eq!(String::from_utf8_lossy(&output.stderr), "");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "brand values: ok\n"
        );
        assert_eq!(output.status.code(), Some(0));
    }

    /// Requires `message` with and without `--check`, and an unchanged `brand.rs`.
    #[track_caller]
    fn fails(&self, message: &str) {
        self.fails_with(&["brand-tokens", "--check"], 1, message);
        self.fails_with(&["brand-tokens"], 1, message);
    }

    #[track_caller]
    fn fails_with(&self, arguments: &[&str], status: i32, message: &str) {
        let before = fs::read(self.0.join("src/brand.rs")).ok();
        let output = self.run(arguments);
        let error = String::from_utf8_lossy(&output.stderr);
        // A message that ends with a colon is followed by a reason in free text.
        if message.ends_with(':') {
            assert!(error.starts_with(message), "{error}");
            assert!(error.len() > message.len() + 2, "{error}");
            assert_eq!(error.lines().count(), 1, "{error}");
        } else {
            assert_eq!(error, format!("{message}\n"));
        }
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        assert_eq!(output.status.code(), Some(status));
        assert_eq!(fs::read(self.0.join("src/brand.rs")).ok(), before);
        let files = fs::read_dir(self.0.join("src")).expect("list src").count();
        assert!(files <= 1, "no other file is left in src/");
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

const STALE: &str =
    "error: src/brand.rs: not up to date; fix: run cargo run -p xtask -- brand-tokens";

#[test]
fn the_committed_file_is_up_to_date_and_two_runs_write_the_same_bytes() {
    let workspace = Workspace::new("up-to-date");
    let committed = workspace.read("src/brand.rs");
    workspace.succeeds(&["brand-tokens", "--check"]);
    for _ in 0..2 {
        workspace.succeeds(&["brand-tokens"]);
        assert_eq!(workspace.read("src/brand.rs"), committed);
    }
}

#[test]
fn the_file_starts_with_a_notice_and_the_identity_of_the_release() {
    let workspace = Workspace::new("notice");
    let text = workspace.read("src/brand.rs");
    let notice: String = text.lines().take_while(|l| l.starts_with("//!")).collect();
    let positions = [
        "Generated".to_owned(),
        "v4.3.0".to_owned(),
        "31e63c7acd4a9b66c8ae8b24de3642efcd7bae46".to_owned(),
        workspace.hash("brand/brand.yaml"),
        workspace.hash("brand/tokens.json"),
    ]
    .map(|part| notice.find(&part).expect("the notice has the part"));
    assert!(positions.is_sorted());
}

#[test]
fn a_changed_or_missing_file_is_stale_and_a_run_restores_it() {
    let workspace = Workspace::new("stale");
    let committed = workspace.read("src/brand.rs");
    workspace.edit("src/brand.rs", "f8f9fb", "f8f9fc");
    workspace.fails_with(&["brand-tokens", "--check"], 1, STALE);
    workspace.succeeds(&["brand-tokens"]);
    assert_eq!(workspace.read("src/brand.rs"), committed);

    fs::remove_file(workspace.0.join("src/brand.rs")).expect("delete the file");
    workspace.fails_with(&["brand-tokens", "--check"], 1, STALE);
    workspace.succeeds(&["brand-tokens"]);
    assert_eq!(workspace.read("src/brand.rs"), committed);
}

#[test]
fn any_other_argument_is_wrong_usage() {
    let workspace = Workspace::new("usage");
    // Usage is reported before anything is read.
    workspace.write("brand/source.toml", "=");
    for arguments in [
        &[][..],
        &["--check"],
        &["brand-tokens", "brand"],
        &["brand-tokens", "--check", "--check"],
        &["brand-tokens", "--help"],
        &["other"],
    ] {
        workspace.fails_with(arguments, 2, "error: usage: xtask brand-tokens [--check]");
    }
}

#[test]
fn an_unreadable_file_is_named() {
    for (index, file) in FILES[..5].iter().enumerate() {
        let workspace = Workspace::new(&format!("unreadable-{index}"));
        fs::remove_file(workspace.0.join(file)).expect("delete a file");
        workspace.fails(&format!("error: {file}: cannot be read:"));
    }
}

#[test]
fn an_output_that_is_no_file_is_unreadable_or_unwritable() {
    let workspace = Workspace::new("output");
    let output = workspace.0.join("src/brand.rs");
    fs::remove_file(&output).expect("delete the file");
    fs::create_dir(&output).expect("create a directory in its place");
    workspace.fails_with(
        &["brand-tokens", "--check"],
        1,
        "error: src/brand.rs: cannot be read:",
    );
    workspace.fails_with(
        &["brand-tokens"],
        1,
        "error: src/brand.rs: cannot be written:",
    );
}

#[test]
fn a_write_protected_output_is_unwritable_and_unchanged() {
    let workspace = Workspace::new("write-protected");
    workspace.edit("src/brand.rs", "f8f9fb", "f8f9fc");
    let output = workspace.0.join("src/brand.rs");
    let mut permissions = fs::metadata(&output).expect("metadata").permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&output, permissions).expect("protect the file");
    if fs::OpenOptions::new().write(true).open(&output).is_ok() {
        eprintln!("not tested: this user may write protected files");
        return;
    }
    workspace.fails_with(
        &["brand-tokens"],
        1,
        "error: src/brand.rs: cannot be written:",
    );
}

#[test]
fn a_file_over_the_limit_is_refused_before_its_content_is_read() {
    for (index, file) in FILES[..5].iter().enumerate() {
        let workspace = Workspace::new(&format!("too-large-{index}"));
        // Invalid in every format, so only a check of the size gives this cause.
        workspace.write(file, vec![b'\t'; 1_048_577]);
        workspace.fails(&format!("error: {file}: larger than 1048576 bytes"));
    }
}

#[test]
fn a_file_of_exactly_the_limit_is_accepted() {
    let workspace = Workspace::new("limit");
    let mut text = workspace.read("brand/supplement.toml");
    text.push_str(&"#".repeat(1_048_576 - text.len()));
    workspace.write("brand/supplement.toml", text);
    workspace.succeeds(&["brand-tokens", "--check"]);
}

#[test]
fn invalid_toml_is_reported_for_each_file() {
    let files = [
        "brand/source.toml",
        "brand/supplement.toml",
        "brand/charts.toml",
    ];
    for (index, file) in files.iter().enumerate() {
        for (case, content) in [&b"[[value"[..], b"a = 1\na = 2\n", b"a = \"\xff\"\n"]
            .iter()
            .enumerate()
        {
            let workspace = Workspace::new(&format!("invalid-toml-{index}-{case}"));
            workspace.write(file, content);
            workspace.fails(&format!("error: {file}: not valid TOML:"));
        }
    }
}

#[test]
fn an_invalid_source_record_names_the_key() {
    let workspace = Workspace::new("invalid-source");
    workspace.edit("brand/source.toml", "\"v4.3.0\"", "\"latest\"");
    workspace.fails("error: brand/source.toml: source.tag is missing or invalid");
}

#[test]
fn a_changed_snapshot_file_does_not_match_its_hash() {
    for (index, file) in ["brand/brand.yaml", "brand/tokens.json"].iter().enumerate() {
        let workspace = Workspace::new(&format!("hash-{index}"));
        let recorded = workspace.hash(file);
        // Not valid any more either: the hash is checked first.
        workspace.write(file, "{");
        let actual = workspace.hash(file);
        workspace.fails(&format!(
            "error: {file}: SHA-256 is {actual}, but brand/source.toml has {recorded}"
        ));
    }
}

#[test]
fn a_snapshot_file_with_a_wrong_syntax_is_invalid() {
    let workspace = Workspace::new("invalid-yaml");
    workspace.write("brand/brand.yaml", "a: [1\nb: 2");
    workspace.correct_hash("brand/brand.yaml");
    workspace.fails("error: brand/brand.yaml: not valid YAML:");

    let workspace = Workspace::new("invalid-json");
    workspace.write("brand/tokens.json", "{\"a\": }");
    workspace.correct_hash("brand/tokens.json");
    workspace.fails("error: brand/tokens.json: not valid JSON:");
}

#[test]
fn different_values_in_source_and_export_are_a_mismatch_that_names_both() {
    let workspace = Workspace::new("mismatch");
    workspace.edit(
        "brand/brand.yaml",
        "light: \"#f8f9fb\"",
        "light: \"#F8F9FC\"",
    );
    workspace.correct_hash("brand/brand.yaml");
    workspace.fails(
        "error: brand/brand.yaml: surfaces[token=--color-bg].light is #F8F9FC, \
         but brand/tokens.json has #f8f9fb at surface.bg.light",
    );
}

#[test]
fn letter_case_makes_no_difference() {
    let workspace = Workspace::new("letter-case");
    workspace.edit(
        "brand/brand.yaml",
        "light: \"#f8f9fb\"",
        "light: \"#F8F9FB\"",
    );
    workspace.correct_hash("brand/brand.yaml");
    workspace.succeeds(&["brand-tokens"]);
    assert!(workspace.read("src/brand.rs").contains("0xf8f9fb"));
}

#[test]
fn a_missing_or_malformed_token_is_named_with_its_file() {
    let workspace = Workspace::new("invalid-token-yaml");
    workspace.edit(
        "brand/brand.yaml",
        "darkTint: \"#3a2611\"",
        "tint: \"#3a2611\"",
    );
    workspace.correct_hash("brand/brand.yaml");
    workspace.fails(
        "error: brand/brand.yaml: semantic[role=Warning].darkTint is missing or not a valid colour",
    );

    let workspace = Workspace::new("invalid-token-radius");
    workspace.edit("brand/brand.yaml", "value: 6px", "value: 6em");
    workspace.correct_hash("brand/brand.yaml");
    workspace
        .fails("error: brand/brand.yaml: radius[name=md].value is missing or not a valid radius");

    let workspace = Workspace::new("invalid-token-json");
    workspace.edit("brand/tokens.json", "\"accentSolid\"", "\"accentFull\"");
    workspace.correct_hash("brand/tokens.json");
    workspace.fails("error: brand/tokens.json: color.accentSolid is missing or not a valid colour");
}

#[test]
fn other_content_of_the_snapshot_is_ignored() {
    let workspace = Workspace::new("other-content");
    workspace.edit("brand/brand.yaml", "value: 9999px", "value: none");
    workspace.edit("brand/brand.yaml", "terminology:", "removed:");
    workspace.correct_hash("brand/brand.yaml");
    workspace.succeeds(&["brand-tokens"]);
}

#[test]
fn a_supplement_value_is_written_and_a_wrong_one_is_named() {
    let workspace = Workspace::new("supplement");
    workspace.edit("brand/supplement.toml", "value = 32", "value = 33.5");
    workspace.succeeds(&["brand-tokens"]);
    let regular = "CONTROL_HEIGHT_REGULAR: f32 = 33.5;";
    assert!(workspace.read("src/brand.rs").contains(regular));

    workspace.edit(
        "brand/supplement.toml",
        "\"control-height.large\"",
        "\"height\"",
    );
    workspace.fails("error: brand/supplement.toml: control-height.large is missing or invalid");
}

#[test]
fn a_chart_colour_is_written_and_a_wrong_one_is_named() {
    let workspace = Workspace::new("charts");
    workspace.edit("brand/charts.toml", "#17734c", "#17734d");
    workspace.fails_with(&["brand-tokens", "--check"], 1, STALE);
    workspace.succeeds(&["brand-tokens"]);
    assert!(workspace.read("src/brand.rs").contains("light: 0x17734d,"));

    workspace.edit("brand/charts.toml", "gain = \"#17734d\"\n", "");
    workspace.fails("error: brand/charts.toml: light.gain is missing or invalid");
}
