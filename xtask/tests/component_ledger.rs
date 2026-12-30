//! The component ledger `docs/component-ledger.toml` (BCO-012 to BCO-015): compared with the source of the
//! pinned Rune revision, the coverage list and the examples of the kitchen sink.

#![expect(
    clippy::expect_used,
    reason = "a test helper that cannot do its work must stop the test"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use toml::{Table, Value};

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is in the repository")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn table(path: &str) -> Table {
    read(&repository().join(path))
        .parse()
        .unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn families() -> Vec<Table> {
    let ledger = table("docs/component-ledger.toml");
    let families = ledger["family"].as_array().expect("a list of families");
    families
        .iter()
        .map(|family| family.as_table().expect("a table").clone())
        .collect()
}

fn name(family: &Table) -> &str {
    family["family"].as_str().expect("a name")
}

fn texts<'a>(family: &'a Table, key: &str) -> Vec<&'a str> {
    let list = family[key].as_array().expect("a list");
    list.iter()
        .map(|text| text.as_str().expect("a text"))
        .collect()
}

/// The platform that this computer builds for, for example `aarch64-apple-darwin`.
fn host() -> String {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(rustc)
        .arg("-vV")
        .output()
        .expect("start rustc");
    let text = String::from_utf8(output.stdout).expect("rustc prints text");
    let host = text.lines().find_map(|line| line.strip_prefix("host: "));
    host.expect("rustc names its host").to_owned()
}

/// The folder of the crate that defines Rune's components, at the pinned revision.
fn rune_source() -> PathBuf {
    // Without the filter Cargo also wants the packages of other platforms, which a build does not download.
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--offline", "--locked", "--format-version=1"])
        .args(["--filter-platform", &host()])
        .current_dir(repository())
        .output()
        .expect("start cargo");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("cargo metadata prints JSON");
    let packages = metadata["packages"].as_array().expect("packages");
    let package = packages.iter().find(|p| p["name"] == "rune-kit-core");
    let manifest = package.expect("Rune's components")["manifest_path"]
        .as_str()
        .expect("a path");
    Path::new(manifest)
        .parent()
        .expect("the package has a folder")
        .join("src")
}

fn rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("list a folder of Rune") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs")
            && !path.to_string_lossy().contains("test")
        {
            files.push(path);
        }
    }
}

/// The type that an `impl` line of a module is about.
fn implemented(line: &str) -> Option<String> {
    let mut rest = line.strip_prefix("impl")?;
    if rest.starts_with('<') {
        let mut depth = 0_u32;
        let end = rest.char_indices().find(|(index, c)| {
            match c {
                '<' => depth += 1,
                // The arrow of a function type closes nothing.
                '>' if !rest[..*index].ends_with('-') => depth -= 1,
                _ => {}
            }
            depth == 0
        })?;
        rest = &rest[end.0 + 1..];
    }
    let name = rest.trim_start().chars();
    let name: String = name
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    (!name.is_empty()).then_some(name)
}

/// The types of a module that have a public method `build` taking a `Kit`.
fn built(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut current = None;
    let lines: Vec<&str> = source.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if line.starts_with("impl") {
            current = implemented(line);
        }
        let Some(rest) = line.trim_start().strip_prefix("pub fn build") else {
            continue;
        };
        if rest.starts_with(['(', '<']) {
            // A long list of parameters stands on lines of its own.
            let end = lines[index..].iter().position(|line| line.contains('{'));
            let head = lines[index..=index + end.unwrap_or(0)].concat();
            if head.contains("&Kit") {
                found.extend(current.clone());
            }
        }
    }
    found
}

fn components_of_rune() -> BTreeSet<String> {
    let mut files = Vec::new();
    rust_files(&rune_source(), &mut files);
    files.iter().flat_map(|file| built(&read(file))).collect()
}

#[test]
fn bco_012_each_component_of_rune_is_in_exactly_one_family() {
    let mut listed = BTreeSet::new();
    for family in families() {
        for component in texts(&family, "components") {
            assert!(
                listed.insert(component.to_owned()),
                "{component} is listed twice"
            );
        }
    }
    let ledger = table("docs/component-ledger.toml");
    let internal = ledger["internal"].as_array().expect("a list of names");
    for name in internal {
        let name = name.as_str().expect("a name").to_owned();
        assert!(listed.insert(name.clone()), "{name} is listed twice");
    }

    let actual = components_of_rune();
    assert!(actual.len() > 80, "only {} components found", actual.len());
    let missing: Vec<_> = actual.difference(&listed).collect();
    assert!(missing.is_empty(), "not in the ledger: {missing:?}");
    // A family may also name a type that Rune builds in another way.
    let source = read(&rune_source().join("lib.rs"));
    let words: BTreeSet<&str> = source
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    let unknown: Vec<_> = listed
        .iter()
        .filter(|name| !actual.contains(*name) && !words.contains(name.as_str()))
        .collect();
    assert!(unknown.is_empty(), "unknown to Rune: {unknown:?}");
}

#[test]
fn bco_013_each_family_has_a_state_with_its_evidence() {
    let stories = read(&repository().join("demo/kitchen-sink/src/stories.rs"));
    let families = families();
    assert!(
        families
            .windows(2)
            .all(|pair| name(&pair[0]) < name(&pair[1]))
    );
    for family in &families {
        let place = name(family);
        let evidence = texts(family, "evidence");
        let gap = family.get("gap").and_then(Value::as_str);
        match family["state"].as_str() {
            Some("native") => assert!(!evidence.is_empty(), "{place} has no evidence"),
            Some("pending") => assert!(evidence.is_empty() && gap.is_some(), "{place}"),
            state => panic!("{place}: state {state:?}"),
        }
        for story in evidence {
            assert!(
                stories.contains(&format!("\"{story}\" =>")),
                "{place}: no example {story}"
            );
        }
        assert_ne!(gap.map(str::trim), Some(""), "{place}");
        for key in family.keys() {
            let known = [
                "family",
                "components",
                "state",
                "kit_paths",
                "evidence",
                "gap",
            ];
            assert!(known.contains(&key.as_str()), "{place}: {key}");
        }
    }
}

#[test]
fn bco_014_each_kit_path_is_in_the_coverage_list() {
    let coverage = table("docs/token-coverage.toml");
    let values = coverage["value"].as_array().expect("a list of values");
    let known: BTreeSet<&str> = values.iter().filter_map(|v| v["path"].as_str()).collect();
    for family in families() {
        let paths = texts(&family, "kit_paths");
        assert!(
            !paths.is_empty() || family.contains_key("gap"),
            "{}",
            name(&family)
        );
        assert!(
            paths.windows(2).all(|pair| pair[0] < pair[1]),
            "{}",
            name(&family)
        );
        for path in paths {
            assert!(known.contains(path), "{}: {path}", name(&family));
        }
    }
}

#[test]
fn the_search_finds_what_it_looks_for() {
    let source = "impl<S: 'static, F: Fn(&S) -> u32> View<S, F> {
    pub fn build(self, k: &Kit) -> El {
}
impl Snapshot {
    pub fn build(source: &str) -> Self {
}
impl Long {
    pub fn build<S>(
        self,
        k: &Kit,
    ) -> El {
}
impl Trigger {
    pub fn build_trigger(self, k: &Kit) -> El {
}";
    let found = built(source);
    assert_eq!(found.iter().collect::<Vec<_>>(), ["Long", "View"]);
}
