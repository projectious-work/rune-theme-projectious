//! Runs `xtask brand-icons` on copies of the workspace files (`icons@v1`: ICO-005 to ICO-007).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest as _, Sha256};
use toml::{Table, Value};

const OUTPUT: &str = "src/icons.rs";
const BELL: &str = "brand/icons/outline/bell.svg";
const STALE: &str = "error: src/icons.rs: does not match brand/icons; \
                     fix: cargo run -p xtask -- brand-icons";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn table(file: &str) -> Table {
    let text = fs::read_to_string(repository().join(file)).expect("read a file");
    text.parse().expect("valid TOML")
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A copy of the files that the command reads and writes, removed when the test ends.
struct Workspace(PathBuf);

impl Workspace {
    fn new(test: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("icons-{test}"));
        fs::remove_dir_all(&root).ok();
        for folder in ["brand/icons/outline", "brand/icons/filled", "src"] {
            fs::create_dir_all(root.join(folder)).expect("create the copy");
            for entry in fs::read_dir(repository().join(folder)).expect("list a folder") {
                let from = entry.expect("read an entry").path();
                if from.is_file() {
                    let name = from.file_name().expect("a name");
                    fs::copy(&from, root.join(folder).join(name)).expect("copy a file");
                }
            }
        }
        for file in ["brand/source.toml", "brand/icons/LICENSE"] {
            fs::copy(repository().join(file), root.join(file)).expect("copy a file");
        }
        Self(root)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).expect("read a file")
    }

    fn write(&self, file: &str, content: impl AsRef<[u8]>) {
        fs::write(self.0.join(file), content).expect("write a file");
    }

    /// Changes a copied icon and records its new SHA-256, as another Tabler release would.
    fn adopt(&self, file: &str, content: &str) {
        let old = sha256(self.read(file).as_bytes());
        self.write(file, content);
        let record = self.read("brand/source.toml");
        assert!(record.contains(&old), "{file} is recorded");
        let record = record.replace(&old, &sha256(content.as_bytes()));
        self.write("brand/source.toml", record);
    }

    fn run(&self, options: &[&str]) -> (Option<i32>, String, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("brand-icons")
            .args(options)
            .current_dir(&self.0)
            .output()
            .expect("run the generator");
        let text = |bytes| String::from_utf8(bytes).expect("UTF-8");
        (
            output.status.code(),
            text(output.stdout),
            text(output.stderr),
        )
    }

    #[track_caller]
    fn succeeds(&self, options: &[&str]) {
        let expected = (Some(0), "brand icons: ok\n".to_owned(), String::new());
        assert_eq!(self.run(options), expected);
    }

    /// Requires the message with and without `--check`, and an unchanged `icons.rs`.
    #[track_caller]
    fn fails(&self, message: &str) {
        let before = self.read(OUTPUT);
        for options in [&["--check"][..], &[]] {
            let expected = (Some(1), String::new(), format!("error: {message}\n"));
            assert_eq!(self.run(options), expected);
            assert_eq!(self.read(OUTPUT), before);
        }
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn the_record_has_the_release_and_exactly_the_files_of_the_specification() {
    let (record, spec) = (
        table("brand/source.toml"),
        table("docs/specs/icons/v1/interfaces.toml"),
    );
    let sources = record["source"].as_array().expect("a list");
    let source = &spec["snapshot"]["source"];
    let mut source = source.as_table().expect("a table").clone();
    source.remove("requirements");
    assert_eq!(sources[1..], [Value::Table(source)]);

    let mut expected = vec![("icons/LICENSE".to_owned(), "LICENSE".to_owned())];
    for style in ["outline", "filled"] {
        let names = spec[style]["names"].as_array().expect("a list");
        assert_eq!(
            spec[style]["count"].as_integer(),
            i64::try_from(names.len()).ok()
        );
        for name in names {
            let path = format!("icons/{style}/{}.svg", name.as_str().expect("a name"));
            expected.push((path.clone(), path));
        }
    }
    let files = record["file"].as_array().expect("a list");
    let (brand, tabler) = files.split_at(files.len() - expected.len());
    assert!(brand.iter().all(|f| f["source"].as_str() == Some("brand")));
    let member = |file: &Value, key: &str| file[key].as_str().expect("a text").to_owned();
    let actual = tabler
        .iter()
        .map(|f| (member(f, "name"), member(f, "path")));
    assert_eq!(actual.collect::<Vec<_>>(), expected);
    assert!(
        tabler
            .iter()
            .all(|f| f["source"].as_str() == Some("tabler"))
    );
}

#[test]
fn the_licence_is_beside_the_icons_and_named_in_the_readme() {
    let read = |file: &str| fs::read_to_string(repository().join(file)).expect("read a file");
    let licence = read("brand/icons/LICENSE");
    assert!(licence.starts_with("MIT License") && licence.contains("Paweł Kuna"));
    assert!(read("README.md").contains("(brand/icons/LICENSE)"));
}

#[test]
fn the_committed_file_is_up_to_date_and_two_runs_are_identical() {
    let workspace = Workspace::new("current");
    workspace.succeeds(&["--check"]);
    let committed = workspace.read(OUTPUT);
    workspace.succeeds(&[]);
    assert_eq!(workspace.read(OUTPUT), committed);
}

#[test]
fn a_changed_or_missing_output_is_stale() {
    let workspace = Workspace::new("stale");
    let stale = (Some(1), String::new(), format!("{STALE}\n"));
    let committed = workspace.read(OUTPUT);
    workspace.write(OUTPUT, format!("{committed}\n"));
    assert_eq!(workspace.run(&["--check"]), stale);
    fs::remove_file(workspace.0.join(OUTPUT)).expect("delete the file");
    assert_eq!(workspace.run(&["--check"]), stale);
    workspace.succeeds(&[]);
    assert_eq!(workspace.read(OUTPUT), committed);
}

#[test]
fn a_changed_file_does_not_match_its_hash() {
    let workspace = Workspace::new("hash");
    for file in [BELL, "brand/icons/LICENSE"] {
        let content = workspace.read(file);
        let changed = format!("{content} ");
        workspace.write(file, &changed);
        workspace.fails(&format!(
            "{file}: SHA-256 is {}, but brand/source.toml has {}",
            sha256(changed.as_bytes()),
            sha256(content.as_bytes())
        ));
        workspace.write(file, content);
    }
}

#[test]
fn a_file_with_more_than_paths_is_refused_even_if_it_is_recorded() {
    let workspace = Workspace::new("script");
    let bell = workspace.read(BELL);
    let script = bell.replace("</svg>", "<script>alert(1)</script></svg>");
    workspace.adopt(BELL, &script);
    workspace.fails(&format!("{BELL}: has other content than paths"));
}

#[test]
fn a_file_over_the_limit_is_refused_and_one_of_the_limit_is_read() {
    let workspace = Workspace::new("limit");
    let bell = workspace.read(BELL);
    let fill = |size: usize| format!("{bell}{}", " ".repeat(size - bell.len()));
    workspace.adopt(BELL, &fill(16_384));
    workspace.succeeds(&["--check"]);
    workspace.adopt(BELL, &fill(16_385));
    workspace.fails(&format!("{BELL}: larger than 16384 bytes"));
}

#[test]
fn a_new_drawing_reaches_the_source() {
    let workspace = Workspace::new("adopt");
    let minus = "brand/icons/outline/minus.svg";
    let changed = workspace.read(minus).replace("M5 12", "M4 12");
    workspace.adopt(minus, &changed);
    workspace.succeeds(&[]);
    assert!(workspace.read(OUTPUT).contains("<path d=\"M4 12l14 0\"/>"));
}

#[test]
fn an_unwritable_output_and_a_wrong_option_are_reported() {
    let workspace = Workspace::new("output");
    fs::remove_file(workspace.0.join(OUTPUT)).expect("delete the file");
    fs::create_dir(workspace.0.join(OUTPUT)).expect("a folder in its place");
    for options in [&["--check"][..], &[]] {
        let (status, _, message) = workspace.run(options);
        assert_eq!(status, Some(1));
        assert!(message.starts_with("error: src/icons.rs: "), "{message}");
    }
    let usage = "error: usage: xtask brand-icons [--check]\n".to_owned();
    assert_eq!(workspace.run(&["--all"]), (Some(2), String::new(), usage));
}
