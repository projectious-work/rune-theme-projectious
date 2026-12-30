//! Acceptance tests of the packages and the recorded brand release (`theme-foundation@v9`,
//! TFN-001, TFN-003, TFN-021 and TFN-031). They only read the repository.

#![expect(
    clippy::expect_used,
    reason = "a test helper that cannot do its work must stop the test"
)]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value as Json;
use sha2::{Digest, Sha256};
use toml::{Table, Value};

fn repository() -> PathBuf {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    xtask
        .parent()
        .expect("xtask is a folder of the repository")
        .to_path_buf()
}

fn read(path: &str) -> Vec<u8> {
    fs::read(repository().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn table(path: &str) -> Table {
    let text = String::from_utf8(read(path)).expect("TOML is UTF-8");
    toml::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn interfaces() -> Table {
    table("docs/specs/theme-foundation/v9/interfaces.toml")
}

/// `2` and `2.0` are the same number in these files.
fn normalised(value: &Value) -> Value {
    match value {
        Value::Integer(number) => {
            let number = i32::try_from(*number).expect("the files have small numbers");
            Value::Float(f64::from(number))
        }
        Value::Array(list) => Value::Array(list.iter().map(normalised).collect()),
        Value::Table(table) => {
            let members = table
                .iter()
                .map(|(key, value)| (key.clone(), normalised(value)));
            Value::Table(members.collect())
        }
        other => other.clone(),
    }
}

fn metadata() -> Json {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
        .current_dir(repository())
        .output()
        .expect("start cargo");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON")
}

fn package<'a>(metadata: &'a Json, name: &str) -> &'a Json {
    metadata["packages"]
        .as_array()
        .expect("a list of packages")
        .iter()
        .find(|package| package["name"] == name)
        .unwrap_or_else(|| panic!("no package {name}"))
}

/// The version of the newest section of the changelog, without the number of a release candidate.
fn newest_version() -> String {
    let changelog = String::from_utf8(read("CHANGELOG.md")).expect("the changelog is UTF-8");
    let section = changelog
        .lines()
        .filter_map(|line| line.strip_prefix("## [")?.split_once(']'))
        .map(|(name, _)| name)
        .find(|name| *name != "Unreleased")
        .expect("a section for a version");
    let version = section
        .split_once('-')
        .map_or(section, |(version, _)| version);
    version.to_owned()
}

#[test]
fn tfn_001_the_workspace_is_the_theme_crate_and_xtask() {
    let metadata = metadata();
    let packages = metadata["packages"].as_array().expect("a list of packages");
    assert_eq!(packages.len(), 2, "the only other member is xtask");
    let version = newest_version();
    for name in ["rune-theme-projectious", "xtask"] {
        let package = package(&metadata, name);
        assert_eq!(package["version"], version.as_str(), "{name}");
        assert_eq!(package["license"], "MIT", "{name}");
        assert_eq!(
            package["publish"],
            serde_json::json!([]),
            "{name}: publish = false"
        );
    }

    let theme = package(&metadata, "rune-theme-projectious");
    let manifest = Path::new(theme["manifest_path"].as_str().expect("a path"));
    assert_eq!(
        fs::canonicalize(manifest).expect("the manifest exists"),
        fs::canonicalize(repository().join("Cargo.toml")).expect("the root manifest exists")
    );
    assert_eq!(
        theme["features"],
        // BCO-007.
        serde_json::json!({ "terminal": ["rune-kit/ansi-log"] }),
        "the theme has no Cargo feature (RTA-015)"
    );
    let targets = |package: &Json, kind: &str| -> Vec<String> {
        package["targets"]
            .as_array()
            .expect("a list of targets")
            .iter()
            .filter(|target| target["kind"] == serde_json::json!([kind]))
            .map(|target| target["name"].as_str().expect("a name").to_owned())
            .collect()
    };
    assert_eq!(targets(theme, "lib"), ["rune_theme_projectious"]);
    assert_eq!(targets(package(&metadata, "xtask"), "bin"), ["xtask"]);
}

#[test]
fn tfn_003_rune_and_rune_kit_have_the_pinned_revision() {
    let interfaces = interfaces();
    let revision = interfaces["packages"]["rune_revision"]
        .as_str()
        .expect("a revision");
    let metadata = metadata();
    let dependencies = package(&metadata, "rune-theme-projectious")["dependencies"]
        .as_array()
        .expect("a list of dependencies")
        .clone();
    for name in ["rune", "rune-kit"] {
        let sources: Vec<&Json> = dependencies
            .iter()
            .filter(|dependency| dependency["name"] == name)
            .map(|dependency| &dependency["source"])
            .collect();
        assert!(!sources.is_empty(), "no dependency on {name}");
        for source in sources {
            let source = source.as_str().expect("a Git source");
            assert!(source.contains("github.com/anomalyco/rune"), "{source}");
            assert!(source.contains(&format!("rev={revision}")), "{source}");
        }
    }
}

#[test]
fn tfn_021_source_record_has_exactly_the_specified_content() {
    let snapshot = &interfaces()["snapshot"];
    let mut expected = Table::new();
    for key in ["source", "file"] {
        expected.insert(key.into(), snapshot[key].clone());
    }
    // icons@v1 adds the entries of Tabler (TFN-034); xtask/tests/brand_icons.rs checks them.
    let mut actual = table("brand/source.toml");
    for (list, key) in [("source", "id"), ("file", "source")] {
        let entries = actual[list].as_array_mut().expect("a list");
        entries.retain(|entry| entry[key].as_str() != Some("tabler"));
    }
    assert_eq!(actual, expected);
}

#[test]
fn tfn_021_snapshot_files_are_the_files_of_the_brand_release() {
    let interfaces = interfaces();
    let files = interfaces["snapshot"]["file"].as_array().expect("files");
    assert_eq!(files.len(), 8);
    for file in files {
        let name = file["name"].as_str().expect("a name");
        let hash = Sha256::digest(read(&format!("brand/{name}"))).iter().fold(
            String::new(),
            |mut text, byte| {
                write!(text, "{byte:02x}").expect("writing to a string works");
                text
            },
        );
        assert_eq!(Some(hash.as_str()), file["sha256"].as_str(), "{name}");
    }
}

#[test]
fn tfn_021_supplement_has_exactly_the_specified_content() {
    let mut values = interfaces()["supplement"]["value"].clone();
    let added = table("docs/specs/accessibility-preferences/v1/fixtures/preferences.toml");
    let all = values.as_array_mut().expect("a list");
    all.extend(added["value"].as_array().expect("a list").iter().cloned());
    let mut expected = Table::new();
    expected.insert("value".into(), values);
    assert_eq!(
        normalised(&Value::Table(table("brand/supplement.toml"))),
        normalised(&Value::Table(expected))
    );
}

#[test]
fn tfn_031_f6_3_compatibility_record_has_exactly_the_specified_content() {
    let mut expected = interfaces()["compatibility"].clone();
    // The architecture removed this key (RTA-044).
    let combination = expected["combination"][0].as_table_mut();
    let combination = combination.expect("a table");
    combination.remove("extended");
    // BCO-016.
    let own = table("docs/specs/base-components/v1/interfaces.toml");
    let features = own["compatibility"]["features"].clone();
    combination.insert("features".to_owned(), features);
    assert_eq!(Value::Table(table("compatibility.toml")), expected);
}
