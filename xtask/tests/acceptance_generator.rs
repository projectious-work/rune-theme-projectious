//! Acceptance tests of `xtask brand-tokens` (`theme-foundation@v8`, TFN-021 to TFN-025, TFN-028).
//!
//! Every test runs the program in its own temporary copy of the files it needs, never in the
//! repository itself.

#![expect(
    clippy::expect_used,
    reason = "a test helper that cannot do its work must stop the test"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::Value as Json;
use sha2::{Digest, Sha256};
use toml::{Table, Value};
use yaml_rust2::{Yaml, YamlEmitter, YamlLoader};

const SOURCE: &str = "brand/source.toml";
const YAML: &str = "brand/brand.yaml";
const JSON: &str = "brand/tokens.json";
const SUPPLEMENT: &str = "brand/supplement.toml";
const OUTPUT: &str = "src/brand.rs";
const SUPPLEMENT_NAMES: [&str; 3] = [
    "control-height.regular",
    "control-height.large",
    "control-height.extra-large",
];
const MARKER: &str = "// marker: the generator must not touch this file\n";
const MAX_BYTES: usize = 1_048_576;
const RUN: &[&str] = &["brand-tokens"];
const CHECK: &[&str] = &["brand-tokens", "--check"];

// ---------------------------------------------------------------------------------------------
// Workspace
// ---------------------------------------------------------------------------------------------

/// The repository this test belongs to. It is only read.
fn repository() -> PathBuf {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask
        .parent()
        .expect("xtask is a folder of the repository")
        .to_path_buf()
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").expect("writing to a string works");
            text
        })
}

fn copy_tree(from: &Path, to: &Path) {
    if from.is_file() {
        fs::create_dir_all(to.parent().expect("a file has a folder")).expect("create folder");
        fs::copy(from, to).expect("copy file");
        return;
    }
    fs::create_dir_all(to).expect("create folder");
    let entries = fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    for entry in entries {
        let entry = entry.expect("read folder entry");
        copy_tree(&entry.path(), &to.join(entry.file_name()));
    }
}

/// What one run of the program did.
#[derive(Debug)]
struct Outcome {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

/// A temporary copy of the repository's inputs, deleted when the test ends.
struct Workspace {
    root: PathBuf,
}

impl Drop for Workspace {
    fn drop(&mut self) {
        // Nothing depends on the clean-up, and a failing test must keep its own message.
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Workspace {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "rune-theme-projectious-acceptance-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let repository = repository();
        for path in [
            "Cargo.toml",
            "brand",
            "src",
            "docs/specs/theme-foundation/v8",
        ] {
            copy_tree(&repository.join(path), &root.join(path));
        }
        Self { root }
    }

    fn path(&self, file: &str) -> PathBuf {
        self.root.join(file)
    }

    fn read(&self, file: &str) -> Vec<u8> {
        fs::read(self.path(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    }

    fn write(&self, file: &str, content: impl AsRef<[u8]>) {
        fs::write(self.path(file), content).unwrap_or_else(|e| panic!("{file}: {e}"));
    }

    fn remove(&self, file: &str) {
        fs::remove_file(self.path(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    }

    fn run_in(&self, folder: &str, args: &[&str]) -> Outcome {
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .current_dir(self.path(folder))
            .output()
            .expect("start xtask");
        Outcome {
            status: output.status.code(),
            stdout: String::from_utf8(output.stdout).expect("standard output is UTF-8"),
            stderr: String::from_utf8(output.stderr).expect("standard error is UTF-8"),
        }
    }

    fn run(&self, args: &[&str]) -> Outcome {
        self.run_in("", args)
    }

    /// Every path below the root, with the content of each file.
    fn snapshot(&self) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        fn visit(folder: &Path, all: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
            for entry in fs::read_dir(folder).expect("read folder") {
                let path = entry.expect("read folder entry").path();
                if path.is_dir() {
                    all.insert(path.clone(), None);
                    visit(&path, all);
                } else {
                    let content = fs::read(&path).expect("read file");
                    all.insert(path, Some(content));
                }
            }
        }
        let mut all = BTreeMap::new();
        visit(&self.root, &mut all);
        all
    }

    fn table(&self, file: &str) -> Table {
        let text = String::from_utf8(self.read(file)).expect("TOML is UTF-8");
        toml::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"))
    }

    fn edit_table(&self, file: &str, edit: impl FnOnce(&mut Table)) {
        let mut table = self.table(file);
        edit(&mut table);
        self.write(file, toml::to_string(&table).expect("write TOML"));
    }

    fn recorded_hash(&self, name: &str) -> String {
        entries(&self.table(SOURCE), "file")
            .iter()
            .find(|file| file["name"].as_str() == Some(name))
            .and_then(|file| file["sha256"].as_str())
            .unwrap_or_else(|| panic!("{SOURCE} records {name}"))
            .to_owned()
    }

    /// Writes a snapshot file and records its new SHA-256.
    fn write_snapshot(&self, file: &str, content: impl AsRef<[u8]>) {
        let name = file.strip_prefix("brand/").expect("a snapshot file");
        let recorded = self.recorded_hash(name);
        let actual = sha256(content.as_ref());
        self.write(file, content);
        let source = String::from_utf8(self.read(SOURCE)).expect("TOML is UTF-8");
        self.write(SOURCE, source.replace(&recorded, &actual));
    }

    fn edit_yaml(&self, edit: impl FnOnce(&mut Yaml)) {
        let text = String::from_utf8(self.read(YAML)).expect("YAML is UTF-8");
        let mut document = parse_yaml(&text);
        edit(&mut document);
        let mut text = String::new();
        YamlEmitter::new(&mut text)
            .dump(&document)
            .expect("write YAML");
        assert_eq!(
            parse_yaml(&text),
            document,
            "the test writes the YAML it means"
        );
        self.write_snapshot(YAML, text);
    }

    fn edit_json(&self, edit: impl FnOnce(&mut Json)) {
        let mut document: Json = serde_json::from_slice(&self.read(JSON)).expect("tokens.json");
        edit(&mut document);
        self.write_snapshot(
            JSON,
            serde_json::to_vec_pretty(&document).expect("write JSON"),
        );
    }

    /// Asserts that the program refuses to work with exactly this message and touches nothing.
    /// A message that ends in `<reason>` allows any text there.
    #[track_caller]
    fn assert_error(&self, args: &[&str], status: i32, message: &str) {
        let before = self.snapshot();
        let outcome = self.run(args);
        assert_message(&outcome.stderr, message);
        assert_eq!(outcome.status, Some(status), "{args:?}: {outcome:?}");
        assert!(
            before == self.snapshot(),
            "{args:?}: a file changed although the run failed"
        );
    }

    /// `assert_error` for a cause that both forms of the command report, over a `brand.rs` that
    /// differs from what the generator would write.
    #[track_caller]
    fn assert_input_error(&self, message: &str) {
        self.write(OUTPUT, MARKER);
        self.assert_error(RUN, 1, message);
        self.assert_error(CHECK, 1, message);
    }

    #[track_caller]
    fn assert_success(&self, args: &[&str]) {
        let outcome = self.run(args);
        assert_eq!(outcome.status, Some(0), "{args:?}: {outcome:?}");
        assert_eq!(
            outcome.stdout.trim_end(),
            "brand values: ok",
            "{args:?}: {outcome:?}"
        );
    }
}

#[track_caller]
fn assert_message(stderr: &str, expected: &str) {
    let line = stderr.strip_suffix('\n').unwrap_or(stderr);
    let line = line.strip_suffix('\r').unwrap_or(line);
    assert_eq!(line.lines().count(), 1, "one message on one line: {stderr}");
    match expected.strip_suffix("<reason>") {
        Some(start) => {
            let reason = line.strip_prefix(start);
            assert!(
                reason.is_some_and(|reason| !reason.trim().is_empty()),
                "expected `{expected}`, got `{line}`"
            );
        }
        None => assert_eq!(line, expected),
    }
}

// ---------------------------------------------------------------------------------------------
// TOML, YAML and JSON access
// ---------------------------------------------------------------------------------------------

fn entries<'a>(table: &'a Table, key: &str) -> &'a Vec<Value> {
    table[key].as_array().expect("an array of tables")
}

fn entries_mut<'a>(table: &'a mut Table, key: &str) -> &'a mut Vec<Value> {
    table[key].as_array_mut().expect("an array of tables")
}

fn entry_mut<'a>(table: &'a mut Table, key: &str, index: usize) -> &'a mut Table {
    entries_mut(table, key)[index]
        .as_table_mut()
        .expect("a table")
}

fn parse_yaml(text: &str) -> Yaml {
    YamlLoader::load_from_str(text)
        .expect("valid YAML")
        .remove(0)
}

fn yaml_member<'a>(node: &'a mut Yaml, key: &str) -> &'a mut Yaml {
    let Yaml::Hash(map) = node else {
        panic!("{key}: the parent is not a map")
    };
    map.get_mut(&Yaml::String(key.to_owned()))
        .unwrap_or_else(|| panic!("no key {key}"))
}

/// The parent of a source path's last step, and that step.
fn yaml_parent<'a, 'p>(document: &'a mut Yaml, path: &'p str) -> (&'a mut Yaml, &'p str) {
    let (parents, last) = path.rsplit_once('.').expect("a path of several steps");
    let mut node = document;
    for step in parents.split('.') {
        let Some((key, select)) = step.split_once('[') else {
            node = match node {
                // Entries of a list count from 1.
                Yaml::Array(list) => &mut list[step.parse::<usize>().expect("a list index") - 1],
                map => yaml_member(map, step),
            };
            continue;
        };
        let (name, value) = select
            .strip_suffix(']')
            .and_then(|select| select.split_once('='))
            .expect("[key=value]");
        let Yaml::Array(list) = yaml_member(node, key) else {
            panic!("{key} is not a list")
        };
        node = list
            .iter_mut()
            .find(|entry| entry[name].as_str() == Some(value))
            .unwrap_or_else(|| panic!("{path}: no such entry"));
    }
    (node, last)
}

fn set_yaml(document: &mut Yaml, path: &str, value: Yaml) {
    match yaml_parent(document, path) {
        (Yaml::Array(list), index) => {
            list[index.parse::<usize>().expect("a list index") - 1] = value;
        }
        (parent, key) => *yaml_member(parent, key) = value,
    }
}

fn remove_yaml(document: &mut Yaml, path: &str) {
    match yaml_parent(document, path) {
        (Yaml::Array(list), index) => {
            list.truncate(index.parse::<usize>().expect("a list index") - 1);
        }
        (Yaml::Hash(map), key) => {
            map.remove(&Yaml::String(key.to_owned())).expect("a member");
        }
        _ => panic!("{path}: the parent is neither a list nor a map"),
    }
}

fn json_member<'a>(document: &'a mut Json, path: &str) -> &'a mut Json {
    path.split('.').fold(document, |node, key| {
        node.get_mut(key)
            .unwrap_or_else(|| panic!("{path}: no {key}"))
    })
}

fn set_json(document: &mut Json, path: &str, value: Json) {
    json_member(document, path)["value"] = value;
}

fn remove_json(document: &mut Json, path: &str) {
    json_member(document, path)
        .as_object_mut()
        .expect("a token")
        .remove("value")
        .expect("a token's value");
}

/// One value the generator reads: `fixtures/brand-values.toml`, in its order, light before navy
/// before deep.
#[derive(Clone, Debug)]
struct Token {
    kind: &'static str,
    source: String,
    export: String,
}

impl Token {
    /// A valid value that no brand token has.
    fn other_value(&self) -> &'static str {
        match self.kind {
            "colour" => "#010203",
            "radius" => "4321px",
            "shadow" => "0 7px 9px rgba(0,0,0,0.55)",
            "duration" => "4321ms",
            "curve" => "cubic-bezier(0.11, 0.22, 0.44, 0.88)",
            "length" => "4321px",
            other => panic!("unknown kind {other}"),
        }
    }

    fn invalid(&self, file: &str) -> String {
        let path = if file == YAML {
            &self.source
        } else {
            &self.export
        };
        format!(
            "error: {file}: {path} is missing or not a valid {}",
            self.kind
        )
    }

    fn mismatch(&self, value: &str, export_value: &str) -> String {
        format!(
            "error: {YAML}: {} is {value}, but {JSON} has {export_value} at {}",
            self.source, self.export
        )
    }
}

/// The values of `theme-foundation`, which the generator reads before the supplement.
fn foundation_tokens() -> Vec<Token> {
    let path = repository().join("docs/specs/theme-foundation/v8/fixtures/brand-values.toml");
    let fixture: Table =
        toml::from_str(&fs::read_to_string(path).expect("read fixture")).expect("fixture");
    let mut tokens = Vec::new();
    for entry in entries(&fixture, "brand") {
        let field = entry["fields"][0].as_str().expect("a field path");
        let kind = if field.starts_with("radius.") {
            "radius"
        } else {
            "colour"
        };
        for appearance in ["light", "navy", "deep", "all"] {
            if let Some(token) = entry.get(appearance) {
                let text = |key: &str| token[key].as_str().expect("a path").to_owned();
                tokens.push(Token {
                    kind,
                    source: text("source"),
                    export: text("export"),
                });
            }
        }
    }
    for measure in entries(&fixture, "measure") {
        let kind = ["shadow", "duration", "curve", "length"]
            .into_iter()
            .find(|kind| measure["kind"].as_str() == Some(kind))
            .expect("a kind of measure");
        // A shadow has a place for each appearance, every other measure one for all.
        let places = match measure.get("light") {
            Some(light) => vec![light, &measure["navy"], &measure["deep"]],
            None => vec![measure],
        };
        for place in places {
            let text = |key: &str| place[key].as_str().expect("a path").to_owned();
            tokens.push(Token {
                kind,
                source: text("source"),
                export: text("export"),
            });
        }
    }
    assert!(tokens.len() > 50, "the fixture names the brand values");
    tokens
}

/// The values of `theme-foundation` and those that `base-components@v1` reads after them (TFN-034,
/// BCO-010).
fn tokens() -> Vec<Token> {
    let mut tokens = foundation_tokens();
    let path = repository().join("docs/specs/base-components/v1/fixtures/brand-values.toml");
    let fixture: Table =
        toml::from_str(&fs::read_to_string(path).expect("read fixture")).expect("fixture");
    let mut add = |place: &Value| {
        let text = |key: &str| place[key].as_str().expect("a path").to_owned();
        tokens.push(Token {
            kind: "colour",
            source: text("source"),
            export: text("export"),
        });
    };
    for entry in entries(&fixture, "brand") {
        for appearance in ["light", "navy", "deep"] {
            add(&entry[appearance]);
        }
    }
    for entry in entries(&fixture, "tones") {
        for tone in ["dark", "light"] {
            entry[tone]
                .as_array()
                .expect("a list")
                .iter()
                .for_each(&mut add);
        }
    }
    assert!(tokens.len() > 100, "the fixtures name the brand values");
    tokens
}

/// The first token for each different path: the one that an error in that path is reported for.
fn first_by(key: impl Fn(&Token) -> &String) -> Vec<Token> {
    let mut first: Vec<Token> = Vec::new();
    for token in tokens() {
        if first.iter().all(|seen| key(seen) != key(&token)) {
            first.push(token);
        }
    }
    first
}

fn code_lines(source: &[u8]) -> Vec<String> {
    String::from_utf8(source.to_vec())
        .expect("Rust source is UTF-8")
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(str::to_owned)
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Success, output and --check
// ---------------------------------------------------------------------------------------------

#[test]
fn tfn_023_f4_1_check_accepts_the_committed_file_and_writes_nothing() {
    let workspace = Workspace::new();
    let before = workspace.snapshot();
    workspace.assert_success(CHECK);
    assert!(
        before == workspace.snapshot(),
        "--check changed the workspace"
    );
}

#[test]
fn tfn_022_two_runs_write_identical_bytes_and_only_brand_rs() {
    let workspace = Workspace::new();
    let committed = workspace.snapshot();
    workspace.remove(OUTPUT);
    workspace.assert_success(RUN);
    assert!(
        committed == workspace.snapshot(),
        "a run restores src/brand.rs byte for byte and writes nothing else"
    );
    workspace.assert_success(RUN);
    assert!(committed == workspace.snapshot(), "a second run differs");
}

#[test]
fn tfn_022_brand_rs_starts_with_notice_release_commit_and_sha256() {
    let workspace = Workspace::new();
    let (tag, commit) = ("v98.76.54", "0123456789abcdef0123456789abcdef01234567");
    workspace.edit_table(SOURCE, |table| {
        let source = entry_mut(table, "source", 0);
        source.insert("tag".into(), tag.into());
        source.insert("commit".into(), commit.into());
    });
    let mut yaml = workspace.read(YAML);
    yaml.extend_from_slice(b"\n# a harmless comment\n");
    workspace.write_snapshot(YAML, &yaml);
    workspace.assert_success(RUN);

    let output = String::from_utf8(workspace.read(OUTPUT)).expect("Rust source is UTF-8");
    let notice = output
        .lines()
        .take_while(|line| line.starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(notice.to_lowercase().contains("generated"), "{notice}");
    let hashes = [sha256(&yaml), sha256(&workspace.read(JSON))];
    assert!(notice.contains(tag), "release {tag}: {notice}");
    assert!(notice.contains(commit), "commit {commit}: {notice}");
    assert!(
        hashes.iter().any(|hash| notice.contains(hash)),
        "SHA-256 of the snapshot: {notice}"
    );
}

#[test]
fn tfn_023_f4_2_check_reports_a_changed_or_deleted_brand_rs_as_stale() {
    let stale = "error: src/brand.rs: not up to date; fix: run cargo run -p xtask -- brand-tokens";
    let workspace = Workspace::new();
    let committed = workspace.read(OUTPUT);

    let mut changed = committed.clone();
    let digit = changed
        .iter()
        .rposition(u8::is_ascii_digit)
        .expect("brand.rs has a value");
    changed[digit] = if changed[digit] == b'1' { b'2' } else { b'1' };
    let mut longer = committed.clone();
    longer.push(b'\n');
    for content in [changed, longer, Vec::new()] {
        workspace.write(OUTPUT, content);
        workspace.assert_error(CHECK, 1, stale);
        workspace.assert_success(RUN);
        assert!(
            committed == workspace.read(OUTPUT),
            "restored byte for byte"
        );
    }

    workspace.remove(OUTPUT);
    workspace.assert_error(CHECK, 1, stale);
    workspace.assert_success(RUN);
    assert!(
        committed == workspace.read(OUTPUT),
        "restored byte for byte"
    );
    workspace.assert_success(CHECK);
}

#[test]
fn tfn_025_a_new_brand_value_in_both_files_reaches_brand_rs() {
    let all = tokens();
    for kind in ["colour", "radius"] {
        let token = all
            .iter()
            // The scales of brand-values read the same export from a second source (BVA-012).
            .rfind(|token| token.kind == kind && !token.source.starts_with("scales."))
            .expect("a token of each kind");
        let workspace = Workspace::new();
        let before = code_lines(&workspace.read(OUTPUT));
        workspace.edit_yaml(|yaml| {
            set_yaml(
                yaml,
                &token.source,
                Yaml::String(token.other_value().into()),
            );
        });
        // One source can be exported at several paths; all of them must agree.
        workspace.edit_json(|json| {
            for same in all.iter().filter(|other| other.source == token.source) {
                set_json(json, &same.export, token.other_value().into());
            }
        });
        workspace.assert_success(RUN);
        assert_ne!(before, code_lines(&workspace.read(OUTPUT)), "{token:?}");
        workspace.assert_success(CHECK);
    }
}

#[test]
fn tfn_025_every_supplement_value_reaches_brand_rs() {
    for name in SUPPLEMENT_NAMES {
        let workspace = Workspace::new();
        let before = code_lines(&workspace.read(OUTPUT));
        workspace.edit_table(SUPPLEMENT, |table| {
            supplement_entry(table, name).insert("value".into(), 7.into());
        });
        workspace.assert_success(RUN);
        assert_ne!(before, code_lines(&workspace.read(OUTPUT)), "{name}");
    }
}

#[test]
fn tfn_025_letter_case_makes_no_difference() {
    let workspace = Workspace::new();
    workspace.edit_json(|json| {
        for token in tokens().iter().filter(|token| token.kind == "colour") {
            let value = &mut json_member(json, &token.export)["value"];
            *value = value.as_str().expect("a colour").to_uppercase().into();
        }
    });
    workspace.assert_success(RUN);
    workspace.edit_yaml(|yaml| {
        for token in tokens().iter().filter(|token| token.kind == "colour") {
            let (parent, last) = yaml_parent(yaml, &token.source);
            let node = match parent {
                Yaml::Array(list) => &mut list[last.parse::<usize>().expect("an index") - 1],
                parent => yaml_member(parent, last),
            };
            *node = Yaml::String(node.as_str().expect("a colour").to_uppercase());
        }
    });
    workspace.assert_success(RUN);
}

#[test]
fn tfn_025_f4_4_a_removed_token_that_the_fixture_does_not_name_is_ignored() {
    let workspace = Workspace::new();
    let before = code_lines(&workspace.read(OUTPUT));
    workspace.edit_yaml(|yaml| {
        let Yaml::Hash(map) = yaml else {
            panic!("brand.yaml is a map")
        };
        // brand-values reads "breakpoints" and "spacing" (BVA-006), base-components the colours of
        // code and terminals (BCO-010).
        for key in ["tags", "terminology"] {
            map.remove(&Yaml::String(key.into())).expect("a section");
        }
        remove_yaml(yaml, "core[name=Primary].hex");
        remove_yaml(yaml, "radius[name=full].value");
    });
    workspace.edit_json(|json| {
        remove_json(json, "color.primary");
        remove_json(json, "radius.full");
        json["unknown"] = Json::Null;
    });
    workspace.assert_success(RUN);
    assert_eq!(before, code_lines(&workspace.read(OUTPUT)));
}

// ---------------------------------------------------------------------------------------------
// Usage and the workspace root
// ---------------------------------------------------------------------------------------------

#[test]
fn tfn_024_tfn_028_any_other_argument_is_a_usage_error() {
    let workspace = Workspace::new();
    // Usage comes first, whatever the state of the files.
    workspace.remove(SOURCE);
    workspace.write(OUTPUT, MARKER);
    let root = workspace.root.to_str().expect("a UTF-8 path").to_owned();
    for args in [
        &["other"][..],
        &["--check"],
        &["brand-tokens", "--fix"],
        &["brand-tokens", "brand/brand.yaml"],
        &["brand-tokens", &root],
        &["brand-tokens", "--check", "extra"],
        &["brand-tokens", "extra", "--check"],
        &["brand-tokens", "--check=yes"],
    ] {
        workspace.assert_error(args, 2, "error: usage: xtask brand-tokens [--check]");
    }
}

#[test]
fn tfn_024_no_argument_fails_and_writes_nothing() {
    let workspace = Workspace::new();
    workspace.write(OUTPUT, MARKER);
    let before = workspace.snapshot();
    let outcome = workspace.run(&[]);
    assert_ne!(outcome.status, Some(0), "{outcome:?}");
    assert!(before == workspace.snapshot());
}

#[test]
fn tfn_028_the_current_directory_is_the_workspace_root() {
    let workspace = Workspace::new();
    workspace.write(OUTPUT, MARKER);
    let before = workspace.snapshot();
    let outcome = workspace.run_in("brand", RUN);
    assert_message(
        &outcome.stderr,
        "error: brand/source.toml: cannot be read: <reason>",
    );
    assert_eq!(outcome.status, Some(1));
    assert!(before == workspace.snapshot());
}

// ---------------------------------------------------------------------------------------------
// brand/source.toml
// ---------------------------------------------------------------------------------------------

#[test]
fn tfn_024_unreadable_source_record() {
    let message = "error: brand/source.toml: cannot be read: <reason>";
    let workspace = Workspace::new();
    workspace.remove(SOURCE);
    workspace.assert_input_error(message);
    fs::create_dir(workspace.path(SOURCE)).expect("create folder");
    workspace.assert_input_error(message);
}

#[test]
fn tfn_024_source_record_that_is_not_toml() {
    let workspace = Workspace::new();
    workspace.write(
        SOURCE,
        "[[source]\nid = \"brand\"\n\nthis is = = not TOML\n",
    );
    workspace.assert_input_error("error: brand/source.toml: not valid TOML: <reason>");
}

#[test]
fn tfn_024_every_key_of_the_source_record_is_checked() {
    let long = "a".repeat(41);
    let short = "a".repeat(63);
    let upper = "A".repeat(64);
    let cases: &[(&str, &str, &[&str])] = &[
        ("source", "id", &["", "other", "Brand"]),
        (
            "source",
            "repository",
            &[
                "",
                "http://github.com/projectious-work/brand",
                "git@github.com:a/b",
            ],
        ),
        (
            "source",
            "tag",
            &[
                "",
                "3.0.2",
                "v3.0",
                "v4.3.0.1",
                "v3.0.x",
                "v4.3.0-rc1",
                "main",
            ],
        ),
        (
            "source",
            "commit",
            &[
                "",
                "31e63c7",
                &long,
                "B8B6B4EB4F91DF25B9C2D5231F4EDCE4CEA1DDD6",
            ],
        ),
        ("file", "source", &["", "other"]),
        ("file", "name", &["", "other.yaml", "Brand.yaml"]),
        (
            "file",
            "path",
            &["../brand.yaml", "src/../brand.yaml", "/src/data/brand.yaml"],
        ),
        ("file", "sha256", &["", &short, &upper]),
    ];
    let original = Workspace::new().read(SOURCE);
    let workspace = Workspace::new();
    for &(table, key, invalid) in cases {
        let message = format!("error: brand/source.toml: {table}.{key} is missing or invalid");
        for index in 0..if table == "file" { 8 } else { 1 } {
            workspace.write(SOURCE, &original);
            workspace.edit_table(SOURCE, |record| {
                entry_mut(record, table, index).remove(key).expect("a key");
            });
            workspace.assert_input_error(&message);
            let wrong_type = Value::Integer(3);
            let texts = invalid.iter().map(|&text| Value::from(text));
            for value in texts.chain([wrong_type]) {
                workspace.write(SOURCE, &original);
                workspace.edit_table(SOURCE, |record| {
                    entry_mut(record, table, index).insert(key.into(), value);
                });
                workspace.assert_input_error(&message);
            }
        }
    }
}

#[test]
fn tfn_024_the_source_record_has_one_source_and_the_files_in_order() {
    let original = Workspace::new().read(SOURCE);
    let workspace = Workspace::new();
    let check = |key: &str, edit: &dyn Fn(&mut Table)| {
        workspace.write(SOURCE, &original);
        workspace.edit_table(SOURCE, edit);
        workspace.assert_input_error(&format!(
            "error: brand/source.toml: {key} is missing or invalid"
        ));
    };
    check("source.id", &|record| {
        record.remove("source");
    });
    check("source.id", &|record| {
        let copy = entries(record, "source")[0].clone();
        entries_mut(record, "source").push(copy);
    });
    check("file.name", &|record| {
        entries_mut(record, "file").reverse();
    });
    check("file.name", &|record| {
        // The last file of the brand; those of Tabler follow (icons@v1, TFN-034).
        entries_mut(record, "file").remove(7);
    });
    check("file.name", &|record| {
        let copy = entries(record, "file")[1].clone();
        entries_mut(record, "file").push(copy);
    });
}

#[test]
fn tfn_024_the_first_invalid_key_of_the_source_record_is_reported() {
    let keys = [
        ("source", "id"),
        ("source", "repository"),
        ("source", "tag"),
        ("source", "commit"),
        ("file", "source"),
        ("file", "name"),
        ("file", "path"),
        ("file", "sha256"),
    ];
    let original = Workspace::new().read(SOURCE);
    let workspace = Workspace::new();
    for first in 0..keys.len() {
        workspace.write(SOURCE, &original);
        workspace.edit_table(SOURCE, |record| {
            for (table, key) in &keys[first..] {
                entry_mut(record, table, 0).insert((*key).into(), Value::Boolean(true));
            }
        });
        let (table, key) = keys[first];
        workspace.assert_input_error(&format!(
            "error: brand/source.toml: {table}.{key} is missing or invalid"
        ));
    }
}

// ---------------------------------------------------------------------------------------------
// Size, hash and syntax of the snapshot
// ---------------------------------------------------------------------------------------------

#[test]
fn tfn_024_unreadable_snapshot_files() {
    for file in [YAML, JSON] {
        let message = format!("error: {file}: cannot be read: <reason>");
        let workspace = Workspace::new();
        workspace.remove(file);
        workspace.assert_input_error(&message);
        fs::create_dir(workspace.path(file)).expect("create folder");
        workspace.assert_input_error(&message);
    }
}

/// The fonts and their licences are only checked for their origin: size, then hash.
#[test]
fn tfn_024_each_font_file_is_checked_against_its_hash() {
    let workspace = Workspace::new();
    let record = workspace.table(SOURCE);
    let names: Vec<String> = entries(&record, "file")[2..]
        .iter()
        // brand-icons checks the files of Tabler (icons@v1, TFN-034).
        .filter(|file| file["source"].as_str() == Some("brand"))
        .map(|file| file["name"].as_str().expect("a name").to_owned())
        .collect();
    assert_eq!(names.len(), 6, "three fonts and their licences");
    for name in names {
        let file = format!("brand/{name}");
        let original = workspace.read(&file);
        let recorded = sha256(&original);
        let mut changed = original.clone();
        changed.push(b' ');
        workspace.write(&file, &changed);
        let actual = sha256(&changed);
        workspace.assert_input_error(&format!(
            "error: {file}: SHA-256 is {actual}, but brand/source.toml has {recorded}"
        ));
        workspace.write(&file, vec![0; MAX_BYTES + 1]);
        workspace.assert_input_error(&format!("error: {file}: larger than 1048576 bytes"));
        workspace.remove(&file);
        workspace.assert_input_error(&format!("error: {file}: cannot be read: <reason>"));
        workspace.write(&file, &original);
    }
    workspace.assert_success(RUN);
}

/// Fills a file up to `size` bytes without changing its meaning.
fn padded(content: &[u8], filler: &str, size: usize) -> Vec<u8> {
    let mut content = content.to_vec();
    content.push(b'\n');
    content.extend_from_slice(filler.as_bytes());
    content.resize(size - 1, b' ');
    content.push(b'\n');
    content
}

#[test]
fn tfn_028_a_file_of_the_largest_size_is_accepted_and_one_byte_more_is_not() {
    for (file, filler) in [(YAML, "#"), (JSON, "")] {
        let workspace = Workspace::new();
        let content = workspace.read(file);
        workspace.write_snapshot(file, padded(&content, filler, MAX_BYTES));
        workspace.assert_success(RUN);
        workspace.write_snapshot(file, padded(&content, filler, MAX_BYTES + 1));
        workspace.assert_input_error(&format!("error: {file}: larger than 1048576 bytes"));
    }
    let workspace = Workspace::new();
    let content = workspace.read(SUPPLEMENT);
    workspace.write(SUPPLEMENT, padded(&content, "#", MAX_BYTES));
    workspace.assert_success(RUN);
    workspace.write(SUPPLEMENT, padded(&content, "#", MAX_BYTES + 1));
    workspace.assert_input_error("error: brand/supplement.toml: larger than 1048576 bytes");
}

/// TFN-028 refuses every large input file, but the order of work lists no `too-large` for
/// `brand/source.toml`. Both readings are accepted: refuse it, or read it.
#[test]
fn tfn_028_a_large_source_record_is_refused_or_read() {
    let workspace = Workspace::new();
    let content = workspace.read(SOURCE);
    workspace.write(SOURCE, padded(&content, "#", MAX_BYTES + 1));
    if workspace.run(CHECK).status == Some(0) {
        workspace.assert_success(RUN);
    } else {
        workspace.assert_input_error("error: brand/source.toml: larger than 1048576 bytes");
    }
}

#[test]
fn tfn_028_size_is_checked_before_hash_and_content() {
    for file in [YAML, JSON] {
        let workspace = Workspace::new();
        workspace.write(file, "{ [ ".repeat(MAX_BYTES / 4 + 1));
        workspace.assert_input_error(&format!("error: {file}: larger than 1048576 bytes"));
    }
    let workspace = Workspace::new();
    workspace.write(SUPPLEMENT, "= [ ".repeat(MAX_BYTES / 4 + 1));
    workspace.assert_input_error("error: brand/supplement.toml: larger than 1048576 bytes");
}

#[test]
fn tfn_024_a_snapshot_file_with_another_sha256() {
    for file in [YAML, JSON] {
        let workspace = Workspace::new();
        let recorded = workspace.recorded_hash(file.strip_prefix("brand/").expect("a snapshot"));
        let mut content = workspace.read(file);
        content.push(b'\n');
        workspace.write(file, &content);
        workspace.assert_input_error(&format!(
            "error: {file}: SHA-256 is {}, but brand/source.toml has {recorded}",
            sha256(&content)
        ));
        // The hash is checked before the content.
        workspace.write(file, "{ [ not valid");
        workspace.assert_input_error(&format!(
            "error: {file}: SHA-256 is {}, but brand/source.toml has {recorded}",
            sha256(b"{ [ not valid")
        ));
    }
}

#[test]
fn tfn_024_snapshot_files_with_invalid_syntax() {
    let workspace = Workspace::new();
    workspace.write_snapshot(YAML, "surfaces: [\n  - {token: \"x\"\n");
    workspace.assert_input_error("error: brand/brand.yaml: not valid YAML: <reason>");
    let workspace = Workspace::new();
    workspace.write_snapshot(JSON, "{ \"color\": { ");
    workspace.assert_input_error("error: brand/tokens.json: not valid JSON: <reason>");
}

// ---------------------------------------------------------------------------------------------
// Token values
// ---------------------------------------------------------------------------------------------

#[test]
fn tfn_025_f4_4_each_source_path_is_read_from_brand_yaml() {
    let workspace = Workspace::new();
    let (yaml, source) = (workspace.read(YAML), workspace.read(SOURCE));
    for token in first_by(|token| &token.source) {
        let original: Json = serde_json::from_slice(&workspace.read(JSON)).expect("tokens.json");
        let mut original = original;
        let export_value = json_member(&mut original, &token.export)["value"]
            .as_str()
            .expect("a value")
            .to_owned();

        workspace.edit_yaml(|yaml| {
            set_yaml(
                yaml,
                &token.source,
                Yaml::String(token.other_value().into()),
            );
        });
        workspace.assert_input_error(&token.mismatch(token.other_value(), &export_value));
        workspace.write(YAML, &yaml);
        workspace.write(SOURCE, &source);

        workspace.edit_yaml(|yaml| remove_yaml(yaml, &token.source));
        // Shortening a list also removes its later entries, so an earlier token can be missing.
        let missing = if token.source.starts_with("scales.") {
            let (list, index) = token.source.rsplit_once('.').expect("a list entry");
            let index: usize = index.parse().expect("an index");
            tokens()
                .into_iter()
                .find(|other| {
                    other.source.rsplit_once('.').is_some_and(|(l, i)| {
                        l == list && i.parse::<usize>().is_ok_and(|i| i >= index)
                    })
                })
                .expect("the token itself")
        } else {
            token
        };
        workspace.assert_input_error(&missing.invalid(YAML));
        workspace.write(YAML, &yaml);
        workspace.write(SOURCE, &source);
    }
}

#[test]
fn tfn_025_each_export_path_is_compared_with_tokens_json() {
    let workspace = Workspace::new();
    let (json, source) = (workspace.read(JSON), workspace.read(SOURCE));
    let restore = || {
        workspace.write(JSON, &json);
        workspace.write(SOURCE, &source);
    };
    for token in first_by(|token| &token.export) {
        let mut document: Json = serde_json::from_slice(&json).expect("tokens.json");
        let value = json_member(&mut document, &token.export)["value"]
            .as_str()
            .expect("a value")
            .to_owned();
        workspace.edit_json(|json| set_json(json, &token.export, token.other_value().into()));
        workspace.assert_input_error(&token.mismatch(&value, token.other_value()));
        restore();
        workspace.edit_json(|json| remove_json(json, &token.export));
        workspace.assert_input_error(&token.invalid(JSON));
        restore();
    }
}

#[test]
fn tfn_024_values_without_the_required_format() {
    let all = tokens();
    let colours = [
        "",
        "red",
        "#fff",
        "123456",
        "#12345",
        "#1234567",
        "#11223344",
        "#12345g",
        " #123456",
    ];
    let radii = [
        "", "3", "px", "3em", "3 px", "-1px", "9999.5px", "10000px", "threepx", "3px 3px",
    ];
    let shadows = [
        "",
        "none",
        "1px 1px 3px rgba(0,0,0,0.06)",
        "0 1px 3px rgba(9,0,0,0.06)",
        "0 1px 3px rgba(0,0,0,1.5)",
        "0 -1px 3px rgba(0,0,0,0.06)",
        "0 1px 3px 1px rgba(0,0,0,0.06)",
    ];
    let durations = ["", "100", "0.1s", "-1ms", "10000ms", "100 ms"];
    let lengths = ["", "2", "2em", "-1px", "10000px", "2 px"];
    let curves = [
        "",
        "ease-out",
        "cubic-bezier(0.33, 1, 0.68)",
        "cubic-bezier(0.33, 1.5, 0.68, 1)",
        "cubic-bezier(0.33, 1, 0.68, 1, 1)",
    ];
    let workspace = Workspace::new();
    let originals = [YAML, JSON, SOURCE].map(|file| (file, workspace.read(file)));
    for (kind, invalid) in [
        ("colour", &colours[..]),
        ("radius", &radii[..]),
        ("shadow", &shadows[..]),
        ("duration", &durations[..]),
        ("curve", &curves[..]),
        ("length", &lengths[..]),
    ] {
        let token = all
            .iter()
            .find(|token| token.kind == kind)
            .expect("a token");
        for &value in invalid {
            for file in [YAML, JSON] {
                if file == YAML {
                    workspace.edit_yaml(|yaml| {
                        set_yaml(yaml, &token.source, Yaml::String(value.into()));
                    });
                } else {
                    workspace.edit_json(|json| set_json(json, &token.export, value.into()));
                }
                workspace.assert_input_error(&token.invalid(file));
                for (file, content) in &originals {
                    workspace.write(file, content);
                }
            }
        }
    }
}

#[test]
fn tfn_024_radii_with_decimals_and_at_the_limits_are_valid() {
    let all = tokens();
    let token = all
        .iter()
        .rfind(|token| token.kind == "radius")
        .expect("a radius");
    let workspace = Workspace::new();
    for value in ["0px", "9999px", "4.5px"] {
        workspace.edit_yaml(|yaml| set_yaml(yaml, &token.source, Yaml::String(value.into())));
        workspace.edit_json(|json| set_json(json, &token.export, value.into()));
        workspace.assert_success(RUN);
    }
}

#[test]
fn tfn_024_tokens_are_checked_in_the_order_of_the_fixture() {
    let all = tokens();
    let (light, navy) = (&all[0], &all[1]);
    let second_entry = &all[3];
    let bad = || Yaml::String("bad".into());

    // Light before navy, whatever the cause.
    let workspace = Workspace::new();
    workspace.edit_yaml(|yaml| {
        set_yaml(yaml, &light.source, Yaml::String("#010203".into()));
        set_yaml(yaml, &navy.source, bad());
    });
    let mut document: Json = serde_json::from_slice(&workspace.read(JSON)).expect("tokens.json");
    let export_value = json_member(&mut document, &light.export)["value"].clone();
    workspace
        .assert_input_error(&light.mismatch("#010203", export_value.as_str().expect("a colour")));

    // An earlier entry's export before a later entry's source.
    let workspace = Workspace::new();
    workspace.edit_yaml(|yaml| set_yaml(yaml, &second_entry.source, bad()));
    workspace.edit_json(|json| set_json(json, &navy.export, "bad".into()));
    workspace.assert_input_error(&navy.invalid(JSON));

    // For one value, brand.yaml before tokens.json.
    let workspace = Workspace::new();
    workspace.edit_yaml(|yaml| set_yaml(yaml, &light.source, bad()));
    workspace.edit_json(|json| set_json(json, &light.export, "bad".into()));
    workspace.assert_input_error(&light.invalid(YAML));
}

// ---------------------------------------------------------------------------------------------
// brand/supplement.toml
// ---------------------------------------------------------------------------------------------

fn supplement_entry<'a>(table: &'a mut Table, name: &str) -> &'a mut Table {
    entries_mut(table, "value")
        .iter_mut()
        .filter_map(Value::as_table_mut)
        .find(|entry| entry["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no supplement value {name}"))
}

fn invalid_supplement(name: &str) -> String {
    format!("error: brand/supplement.toml: {name} is missing or invalid")
}

#[test]
fn tfn_024_unreadable_or_invalid_supplement_file() {
    let workspace = Workspace::new();
    workspace.write(SUPPLEMENT, "[[value]\nname = = 1\n");
    workspace.assert_input_error("error: brand/supplement.toml: not valid TOML: <reason>");
    workspace.remove(SUPPLEMENT);
    workspace.assert_input_error("error: brand/supplement.toml: cannot be read: <reason>");
    fs::create_dir(workspace.path(SUPPLEMENT)).expect("create folder");
    workspace.assert_input_error("error: brand/supplement.toml: cannot be read: <reason>");
}

#[test]
fn tfn_024_every_key_of_a_supplement_value_is_checked() {
    let invalid: [(&str, Vec<Value>); 3] = [
        (
            "value",
            vec![
                (-1).into(),
                (-0.5).into(),
                10_000.into(),
                "2".into(),
                true.into(),
            ],
        ),
        (
            "path",
            vec![
                "../a.md".into(),
                "src/../a.md".into(),
                "/src/a.md".into(),
                1.into(),
            ],
        ),
        ("line", vec![0.into(), (-1).into(), 1.5.into(), "27".into()]),
    ];
    let workspace = Workspace::new();
    let original = workspace.read(SUPPLEMENT);
    for name in SUPPLEMENT_NAMES {
        for (key, values) in &invalid {
            workspace.write(SUPPLEMENT, &original);
            workspace.edit_table(SUPPLEMENT, |table| {
                supplement_entry(table, name).remove(*key).expect("a key");
            });
            workspace.assert_input_error(&invalid_supplement(name));
            for value in values {
                workspace.write(SUPPLEMENT, &original);
                workspace.edit_table(SUPPLEMENT, |table| {
                    supplement_entry(table, name).insert((*key).into(), value.clone());
                });
                workspace.assert_input_error(&invalid_supplement(name));
            }
        }
    }
}

#[test]
fn tfn_024_supplement_values_at_the_limits_are_valid() {
    let workspace = Workspace::new();
    for value in [Value::Integer(0), Value::Integer(9999), Value::Float(2.5)] {
        workspace.edit_table(SUPPLEMENT, |table| {
            supplement_entry(table, "control-height.regular").insert("value".into(), value);
        });
        workspace.assert_success(RUN);
    }
}

#[test]
fn tfn_024_missing_repeated_and_unknown_supplement_names() {
    let workspace = Workspace::new();
    let original = workspace.read(SUPPLEMENT);
    for name in SUPPLEMENT_NAMES {
        workspace.write(SUPPLEMENT, &original);
        workspace.edit_table(SUPPLEMENT, |table| {
            entries_mut(table, "value").retain(|entry| entry["name"].as_str() != Some(name));
        });
        workspace.assert_input_error(&invalid_supplement(name));

        workspace.write(SUPPLEMENT, &original);
        workspace.edit_table(SUPPLEMENT, |table| {
            let copy = supplement_entry(table, name).clone();
            entries_mut(table, "value").push(copy.into());
        });
        workspace.assert_input_error(&invalid_supplement(name));
    }

    workspace.write(SUPPLEMENT, &original);
    workspace.edit_table(SUPPLEMENT, |table| {
        let mut unknown = supplement_entry(table, "control-height.regular").clone();
        unknown.insert("name".into(), "control-height.other".into());
        entries_mut(table, "value").insert(0, unknown.into());
    });
    workspace.assert_input_error(&invalid_supplement("control-height.other"));
    // Known names come before unknown ones.
    workspace.edit_table(SUPPLEMENT, |table| {
        supplement_entry(table, "control-height.large").remove("line");
    });
    workspace.assert_input_error(&invalid_supplement("control-height.large"));
}

#[test]
fn tfn_024_a_supplement_value_without_a_name_is_reported_as_value() {
    let workspace = Workspace::new();
    workspace.edit_table(SUPPLEMENT, |table| {
        let mut nameless = supplement_entry(table, "control-height.regular").clone();
        nameless.remove("name");
        entries_mut(table, "value").push(nameless.into());
    });
    workspace.assert_input_error(&invalid_supplement("value"));
}

#[test]
fn tfn_024_the_supplement_names_are_checked_in_their_order() {
    let workspace = Workspace::new();
    workspace.edit_table(SUPPLEMENT, |table| {
        entries_mut(table, "value").reverse();
        for name in SUPPLEMENT_NAMES {
            supplement_entry(table, name).remove("value");
        }
    });
    workspace.assert_input_error(&invalid_supplement("control-height.regular"));
}

// ---------------------------------------------------------------------------------------------
// Writing, and the order of the steps
// ---------------------------------------------------------------------------------------------

#[test]
fn tfn_024_brand_rs_that_cannot_be_read_or_written() {
    let workspace = Workspace::new();
    workspace.remove(OUTPUT);
    fs::create_dir(workspace.path(OUTPUT)).expect("create folder");
    workspace.write("src/brand.rs/keep", "a folder that is not empty");
    workspace.assert_error(CHECK, 1, "error: src/brand.rs: cannot be read: <reason>");
    workspace.assert_error(RUN, 1, "error: src/brand.rs: cannot be written: <reason>");
}

#[test]
fn tfn_024_only_the_first_cause_in_the_order_of_work_is_reported() {
    // Each step is broken in turn, from the last to the first; the newest one is always earlier.
    let workspace = Workspace::new();
    workspace.write(OUTPUT, MARKER);
    workspace.assert_error(
        CHECK,
        1,
        "error: src/brand.rs: not up to date; fix: run cargo run -p xtask -- brand-tokens",
    );
    workspace.edit_table(SUPPLEMENT, |table| {
        supplement_entry(table, "control-height.regular").remove("value");
    });
    workspace.assert_input_error(&invalid_supplement("control-height.regular"));
    let last = foundation_tokens().pop().expect("a token");
    workspace.edit_json(|json| remove_json(json, &last.export));
    workspace.assert_input_error(&last.invalid(JSON));
    workspace.remove(JSON);
    workspace.assert_input_error("error: brand/tokens.json: cannot be read: <reason>");
    workspace.remove(YAML);
    workspace.assert_input_error("error: brand/brand.yaml: cannot be read: <reason>");
    workspace.edit_table(SOURCE, |record| {
        entry_mut(record, "file", 1).remove("sha256");
    });
    workspace.assert_input_error("error: brand/source.toml: file.sha256 is missing or invalid");
    workspace.remove(SOURCE);
    workspace.assert_input_error("error: brand/source.toml: cannot be read: <reason>");
    workspace.assert_error(
        &["brand-tokens", "--other"],
        2,
        "error: usage: xtask brand-tokens [--check]",
    );
}
