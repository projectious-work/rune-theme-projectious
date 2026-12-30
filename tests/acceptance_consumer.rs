//! Acceptance tests of the crate as other projects see it (`theme-foundation@v9`): a consumer
//! application (TFN-002, TFN-003, journey F1), the examples (TFN-026, TFN-030, journey F6) and
//! facts that the documentation must state (TFN-027).
//!
//! The tests start `cargo` without a network and reuse the build folder of this repository.

#![expect(
    clippy::expect_used,
    reason = "a test helper that cannot do its work must stop the test"
)]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rune::rune_json::{Value as JsonValue, parse_owned};
use toml::{Table, Value};

#[path = "acceptance/spec.rs"]
mod spec;

use spec::{interfaces, list, repository, text};

/// The build folder of this repository. Cargo puts `target/tmp` in it for integration tests.
fn build_folder() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .parent()
        .expect("the build folder holds tmp")
}

/// `cargo` in the repository, so that its `.cargo/config.toml` applies.
fn cargo(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO"));
    command
        .args(args)
        .current_dir(repository())
        .env("CARGO_TARGET_DIR", build_folder())
        .env("CARGO_TERM_COLOR", "never");
    command
}

#[track_caller]
fn succeed(command: &mut Command) -> Output {
    let output = command.output().expect("start the program");
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn stdout(output: Output) -> String {
    String::from_utf8(output.stdout).expect("standard output is UTF-8")
}

// ---------------------------------------------------------------------------------------------
// A consumer application
// ---------------------------------------------------------------------------------------------

const CONSUMER_MAIN: &str = r#"
use rune::{Cx, El, Env, Runtime, col, el, row};
use rune_kit::{KitCx, KitTheme};
use rune_theme_projectious::ThemeOptions;

struct App {
    theme: KitTheme,
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let window = cx.with_kit(&app.theme, |cx| {
        let kit = cx.kit();
        el().key("window").size(40.0, 40.0).fill(kit.c.page).radius(kit.radius.md)
    });
    let outside = el().key("outside").size(40.0, 40.0).fill(cx.kit().c.page);
    let panel = cx.with_kit(&app.theme, |cx| {
        el().key("panel").size(40.0, 40.0).fill(cx.kit().c.page)
    });
    col().child(window).child(row().child(outside).child(panel))
}

fn main() {
    for dark in [false, true] {
        let app = App { theme: ThemeOptions::new().kit_theme() };
        let mut runtime = Runtime::new(app, view, (100.0, 100.0), Env::new(dark, 1.0));
        runtime.frame(0.0);
        for key in ["window", "outside", "panel"] {
            let element = runtime.elements().into_iter().find(|e| e.key.as_deref() == Some(key));
            println!("{dark} {key} {}", element.expect(key).fill.hex());
        }
    }
}
"#;

/// A consumer project below `target/tmp`, deleted when the test ends.
struct Consumer {
    root: PathBuf,
}

impl Drop for Consumer {
    fn drop(&mut self) {
        // Nothing depends on the clean-up, and a failing test must keep its own message.
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Consumer {
    /// `theme` is the dependency on the theme crate.
    fn new(name: &str, theme: Table) -> Self {
        let root =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
        fs::create_dir_all(root.join("src")).expect("create folder");
        fs::write(root.join("src/main.rs"), CONSUMER_MAIN).expect("write main.rs");
        fs::write(root.join("Cargo.toml"), manifest(name, theme)).expect("write manifest");
        fs::copy(repository().join("Cargo.lock"), root.join("Cargo.lock"))
            .expect("the repository has a Cargo.lock");
        Self { root }
    }

    fn cargo(&self, args: &[&str]) -> Command {
        let mut command = cargo(args);
        command
            .arg("--manifest-path")
            .arg(self.root.join("Cargo.toml"));
        command
    }

    /// Asserts that the application compiles, has one Rune, and shows the brand's values.
    #[track_caller]
    fn assert_works(&self, offline: &[&str]) {
        let shown = stdout(succeed(self.cargo(&["run", "--quiet"]).args(offline)));
        let mut shown = shown.lines();
        for (dark, page) in [(false, "#f8f9fbff"), (true, "#132440ff")] {
            assert_eq!(shown.next(), Some(&*format!("{dark} window {page}")));
            let outside = shown.next().expect("three lines for each environment");
            assert!(!outside.ends_with(page), "outside is neutral: {outside}");
            assert_eq!(shown.next(), Some(&*format!("{dark} panel {page}")));
        }

        let args = ["tree", "--edges=normal", "--prefix=none", "--format={p}"];
        let tree = stdout(succeed(self.cargo(&args).args(offline)));
        let revision = rune_revision();
        for name in ["rune", "rune-kit"] {
            let packages: BTreeSet<&str> = tree
                .lines()
                .filter(|line| line.starts_with(&format!("{name} v")))
                .map(|line| line.trim_end_matches(" (*)"))
                .collect();
            assert_eq!(packages.len(), 1, "one {name}: {packages:?}");
            assert!(
                packages
                    .iter()
                    .all(|package| package.contains(&revision[..7])),
                "{packages:?} is not at {revision}"
            );
        }
    }
}

fn rune_revision() -> String {
    text(&interfaces()["packages"]["rune_revision"]).to_owned()
}

fn manifest(name: &str, theme: Table) -> String {
    let root = spec::table("Cargo.toml");
    let mut package = Table::new();
    package.insert("name".into(), name.into());
    package.insert("version".into(), "0.0.0".into());
    package.insert("edition".into(), "2024".into());

    let mut dependencies = Table::new();
    for name in ["rune", "rune-kit"] {
        let mut dependency = Table::new();
        dependency.insert("git".into(), "https://github.com/anomalyco/rune".into());
        dependency.insert("rev".into(), rune_revision().into());
        // The features of this repository's tests, so that their build is reused.
        if let Some(Value::Table(own)) = root
            .get("dev-dependencies")
            .and_then(|dependencies| dependencies.get(name))
        {
            for key in ["features", "default-features"] {
                if let Some(value) = own.get(key) {
                    dependency.insert(key.into(), value.clone());
                }
            }
        }
        dependencies.insert(name.into(), dependency.into());
    }
    dependencies.insert("rune-theme-projectious".into(), theme.into());

    let mut manifest = Table::new();
    manifest.insert("package".into(), package.into());
    manifest.insert("dependencies".into(), dependencies.into());
    // An own workspace, although the project lies inside this repository's folder.
    manifest.insert("workspace".into(), Table::new().into());
    if let Some(profile) = root.get("profile") {
        manifest.insert("profile".into(), profile.clone());
    }
    toml::to_string(&manifest).expect("write a manifest")
}

#[test]
fn tfn_003_f1_a_consumer_by_path_compiles_with_one_rune() {
    let mut theme = Table::new();
    let path = repository().to_str().expect("a UTF-8 path");
    theme.insert("path".into(), path.into());
    let consumer = Consumer::new("rtp-consumer-path", theme);
    consumer.assert_works(&["--offline"]);
}

/// Deletes the temporary Git repository and the copies that Cargo made of it.
struct CargoCopies {
    name: &'static str,
}

impl Drop for CargoCopies {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(Path::new(env!("CARGO_TARGET_TMPDIR")).join(self.name));
        let Some(home) = cargo_home() else { return };
        for folder in ["git/db", "git/checkouts"] {
            let Ok(entries) = fs::read_dir(home.join(folder)) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let hash = name
                    .to_str()
                    .and_then(|name| name.strip_prefix(self.name))
                    .and_then(|rest| rest.strip_prefix('-'));
                if hash.is_some_and(|hash| hash.bytes().all(|byte| byte.is_ascii_hexdigit())) {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
    }
}

fn cargo_home() -> Option<PathBuf> {
    std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|home| Path::new(&home).join(".cargo"))
        })
}

fn copy_tree(from: &Path, to: &Path) {
    if from.is_file() {
        fs::create_dir_all(to.parent().expect("a file has a folder")).expect("create folder");
        fs::copy(from, to).expect("copy file");
        return;
    }
    fs::create_dir_all(to).expect("create folder");
    for entry in fs::read_dir(from).expect("read folder") {
        let entry = entry.expect("read folder entry");
        copy_tree(&entry.path(), &to.join(entry.file_name()));
    }
}

/// The current files of the crate, committed to a temporary Git repository.
fn commit_crate(repository_copy: &Path) -> String {
    let git = |args: &[&str]| {
        let mut command = Command::new("git");
        command
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .current_dir(repository_copy)
            // The same files then give the same commit, so Cargo can reuse its build.
            .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE");
        stdout(succeed(&mut command))
    };
    let _ = fs::remove_dir_all(repository_copy);
    for path in [
        "Cargo.toml",
        "Cargo.lock",
        "brand/fonts",
        "README.md",
        "src",
        "xtask",
        "examples",
    ] {
        copy_tree(&repository().join(path), &repository_copy.join(path));
    }
    git(&["init", "--quiet", "--initial-branch=main"]);
    git(&["add", "--force", "--all"]);
    git(&["commit", "--quiet", "--message=crate"]);
    git(&["rev-parse", "HEAD"]).trim().to_owned()
}

#[test]
fn tfn_003_f1_1_a_consumer_by_git_commit_compiles_with_one_rune() {
    const NAME: &str = "rtp-acceptance-origin";
    let origin = Path::new(env!("CARGO_TARGET_TMPDIR")).join(NAME);
    let _copies = CargoCopies { name: NAME };
    let revision = commit_crate(&origin);
    let path = origin.to_str().expect("a UTF-8 path").replace('\\', "/");
    let mut theme = Table::new();
    let url = format!("file:///{}", path.trim_start_matches('/'));
    theme.insert("git".into(), url.into());
    theme.insert("rev".into(), revision.into());
    let consumer = Consumer::new("rtp-consumer-git", theme);
    // `--offline` would also forbid the local repository. After this, everything is local.
    succeed(
        consumer
            .cargo(&["generate-lockfile"])
            .env("CARGO_NET_RETRY", "0")
            .args(["--quiet"]),
    );
    consumer.assert_works(&["--offline"]);
}

// ---------------------------------------------------------------------------------------------
// The public interface, as rustdoc sees it
// ---------------------------------------------------------------------------------------------

/// The libraries that Cargo built for the crate, from its JSON messages.
fn library<'a>(messages: &'a str, target: &str) -> &'a str {
    messages
        .lines()
        .filter(|line| line.contains(r#""reason":"compiler-artifact""#))
        .filter(|line| line.contains(&format!(r#""name":"{target}""#)))
        .flat_map(|line| line.split('"'))
        .find(|part| Path::new(part).extension() == Some(OsStr::new("rlib")))
        .unwrap_or_else(|| panic!("no library {target}"))
}

/// The folders of all libraries that Cargo built.
fn library_folders(messages: &str) -> BTreeSet<&Path> {
    messages
        .split('"')
        .map(Path::new)
        .filter(|path| {
            path.extension().is_some_and(|extension| {
                ["rlib", "rmeta", "so", "dylib", "dll"]
                    .iter()
                    .any(|other| extension == *other)
            })
        })
        .filter_map(Path::parent)
        .collect()
}

/// The parts of `page` between `id="<prefix>` and the next quotation mark.
fn ids(page: &str, prefix: &str) -> Vec<String> {
    page.split(&format!("id=\"{prefix}"))
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
}

fn section<'a>(page: &'a str, from: &str, to: &str) -> &'a str {
    let Some(start) = page.find(&format!("id=\"{from}\"")) else {
        return "";
    };
    let rest = &page[start..];
    rest.find(&format!("id=\"{to}\""))
        .map_or(rest, |end| &rest[..end])
}

#[test]
fn tfn_002_the_public_interface_is_exactly_the_contract() {
    let messages = stdout(succeed(&mut cargo(&[
        "build",
        "--offline",
        "--package=rune-theme-projectious",
        "--example=consumer-minimal",
        "--message-format=json",
        "--quiet",
    ])));
    let output = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("rtp-interface-{}", std::process::id()));
    let mut rustdoc = Command::new("rustdoc");
    rustdoc
        .current_dir(repository())
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--crate-name=rune_theme_projectious",
        ])
        .args(["src/lib.rs", "--out-dir"])
        .arg(&output)
        .env("CARGO_MANIFEST_DIR", repository())
        .env("CARGO_PKG_NAME", "rune-theme-projectious")
        .env("CARGO_PKG_VERSION", "1.0.0");
    for (name, target) in [("rune", "rune"), ("rune_kit", "rune_kit")] {
        rustdoc.arg(format!("--extern={name}={}", library(&messages, target)));
    }
    for folder in library_folders(&messages) {
        rustdoc.arg(format!("-Ldependency={}", folder.display()));
    }
    succeed(&mut rustdoc);

    let pages = output.join("rune_theme_projectious");
    let page = |name: &str| fs::read_to_string(pages.join(name)).expect("a page");
    assert_no_other_items(&pages, &page("index.html"));
    assert_icons(&pages.join("icons"));
    assert_values(&pages.join("values"));
    assert_unregistered_fonts(&page("struct.UnregisteredFonts.html"));
    assert_preferences(&pages);
    for name in [
        "Appearance",
        "AppearanceChoice",
        "Panel",
        "PanelTone",
        "ThemeOptions",
    ] {
        let kind = if name == "ThemeOptions" {
            "struct"
        } else {
            "enum"
        };
        assert_type(name, &page(&format!("{kind}.{name}.html")));
    }
    let _ = fs::remove_dir_all(&output);
}

/// `rustdoc` also makes a folder for a private module whose items are re-exported, but only with
/// pages that redirect. The folder of a public module has an index page.
fn is_public_module(folder: &Path) -> bool {
    folder.join("index.html").exists()
}

/// The items with a page in the folder of a module, and its public modules.
fn items(pages: &Path) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut items, mut modules) = (BTreeSet::new(), BTreeSet::new());
    for entry in fs::read_dir(pages).expect("read the pages") {
        let entry = entry.expect("read folder entry");
        let name = entry.file_name().to_str().expect("a UTF-8 name").to_owned();
        if is_public_module(&entry.path()) {
            modules.insert(name);
        } else if let Some(item) = name.strip_suffix(".html")
            && !["index", "all"].contains(&item)
        {
            items.insert(item.to_owned());
        }
    }
    (items, modules)
}

/// The items of this contract and those that `icons@v1`, `brand-values@v4`, `font-registration@v1` and
/// `accessibility-preferences@v2` and `base-components@v1` add (TFN-034). This build is without the
/// feature `terminal`, so it has no `ansi_palette`.
fn assert_no_other_items(pages: &Path, index: &str) {
    let (items, modules) = items(pages);
    assert_eq!(
        modules,
        BTreeSet::from(["icons", "values"].map(str::to_owned))
    );
    let expected = [
        "constant.BRAND_RELEASE",
        "constant.FAMILIES",
        "constant.FONTS",
        "constant.TABLER_RELEASE",
        "enum.Appearance",
        "enum.AppearanceChoice",
        "enum.Panel",
        "enum.PanelTone",
        "fn.register_fonts",
        "fn.syntax_theme",
        // accessibility-preferences@v2
        "enum.TextSize",
        "struct.Preferences",
        "struct.WindowTheme",
        "struct.ThemeOptions",
        "struct.UnregisteredFonts",
    ];
    assert_eq!(items, BTreeSet::from(expected.map(str::to_owned)));
    assert!(
        !index.contains("id=\"reexports\""),
        "the crate has public reexports"
    );
}

/// The module `icons` has exactly the items of `icons@v1`.
fn assert_icons(pages: &Path) {
    let spec = spec::table("docs/specs/icons/v1/interfaces.toml");
    let mut expected = BTreeSet::from(["fn.all".to_owned(), "fn.by_name".to_owned()]);
    for (style, ending) in [("outline", ""), ("filled", "_FILLED")] {
        for name in list(&spec[style]["names"]) {
            let name = text(name).replace('-', "_").to_ascii_uppercase();
            expected.insert(format!("static.{name}{ending}"));
        }
    }
    assert_eq!(items(pages), (expected, BTreeSet::new()));
}

/// The module `values` has exactly the types and fields of `brand-values@v4`.
fn assert_values(pages: &Path) {
    let spec = spec::table("docs/specs/brand-values/v4/interfaces.toml");
    let types: Vec<(&str, Vec<String>)> = list(&spec["item"])
        .iter()
        .filter_map(|item| {
            let fields = spec::texts(item.get("fields")?);
            let names = fields.iter().filter_map(|field| field.split(':').next());
            let name = text(&item["path"]).strip_prefix("values::")?;
            Some((name, names.map(str::to_owned).collect()))
        })
        .collect();
    let expected = types.iter().map(|(name, _)| format!("struct.{name}"));
    assert_eq!(items(pages), (expected.collect(), BTreeSet::new()));

    for (name, fields) in &types {
        let page = fs::read_to_string(pages.join(format!("struct.{name}.html"))).expect("a page");
        assert_eq!(ids(&page, "structfield."), *fields, "{name}");
        assert!(page.contains("#[non_exhaustive]"), "{name}");
        let own = section(&page, "implementations", "trait-implementations");
        let functions = ids(own, "method.");
        let expected: &[&str] = if *name == "BrandValues" { &["of"] } else { &[] };
        assert_eq!(functions, expected, "functions of {name}");
        let traits = section(&page, "trait-implementations", "synthetic-implementations");
        let traits: BTreeSet<String> = ids(traits, "impl-")
            .iter()
            .filter_map(|id| id.strip_suffix(&format!("-for-{name}")))
            .filter(|name| *name != "StructuralPartialEq")
            .map(str::to_owned)
            .collect();
        let derives = spec::texts(&spec["derives"]["traits"]);
        assert_eq!(traits, derives.into_iter().collect(), "traits of {name}");
    }
}

/// `UnregisteredFonts` has the function and the traits of `font-registration@v1`, and no public field.
fn assert_unregistered_fonts(page: &str) {
    let spec = spec::table("docs/specs/font-registration/v1/interfaces.toml");
    let item = list(&spec["item"])
        .iter()
        .find(|item| text(&item["path"]) == "UnregisteredFonts");
    let expected = spec::texts(&item.expect("the type is in the catalog")["traits"]);
    assert_eq!(ids(page, "structfield."), Vec::<String>::new());
    let own = section(page, "implementations", "trait-implementations");
    assert_eq!(ids(own, "method."), ["fonts"]);
    let traits = section(page, "trait-implementations", "synthetic-implementations");
    let traits: BTreeSet<String> = ids(traits, "impl-")
        .iter()
        .filter_map(|id| id.strip_suffix("-for-UnregisteredFonts"))
        .filter(|name| *name != "StructuralPartialEq")
        .map(str::to_owned)
        .collect();
    assert_eq!(traits, expected.into_iter().collect());
}

fn preferences() -> toml::Table {
    spec::table("docs/specs/accessibility-preferences/v2/interfaces.toml")
}

/// The types of `accessibility-preferences@v2` have exactly its fields, variants, functions and traits.
fn assert_preferences(pages: &Path) {
    let spec = preferences();
    let items = list(&spec["item"]);
    let types = items.iter().filter(|item| item.get("traits").is_some());
    for item in types {
        let (name, kind) = (text(&item["path"]), text(&item["kind"]));
        let file = format!("{}.{name}.html", &kind[..kind.find(',').expect("a kind")]);
        let page = fs::read_to_string(pages.join(file)).expect("a page");
        assert_eq!(
            page.contains("#[non_exhaustive]"),
            kind.contains("non_exhaustive")
        );

        let members = |key| item.get(key).map(spec::texts).unwrap_or_default();
        let fields = members("fields");
        let fields = fields.iter().filter_map(|field| field.split(':').next());
        assert_eq!(ids(&page, "structfield."), fields.collect::<Vec<_>>());
        assert_eq!(ids(&page, "variant."), members("variants"), "{name}");

        let own = section(&page, "implementations", "trait-implementations");
        let functions: BTreeSet<String> = ids(own, "method.").into_iter().collect();
        let expected = items.iter().filter_map(|item| {
            let function = text(&item["path"]).strip_prefix(&format!("{name}::"))?;
            Some(function.to_owned())
        });
        assert_eq!(functions, expected.collect(), "functions of {name}");
        let traits = section(&page, "trait-implementations", "synthetic-implementations");
        let traits: BTreeSet<String> = ids(traits, "impl-")
            .iter()
            .filter_map(|id| id.strip_suffix(&format!("-for-{name}")))
            .filter(|name| *name != "StructuralPartialEq")
            .map(str::to_owned)
            .collect();
        assert_eq!(
            traits,
            members("traits").into_iter().collect(),
            "traits of {name}"
        );
    }
}

/// Compares variants, functions and traits of a type with the contract.
fn assert_type(name: &str, page: &str) {
    let interfaces = interfaces();
    let items = list(&interfaces["item"]);
    let item = items.iter().find(|item| text(&item["path"]) == name);
    let item = item.expect("the contract has the type");

    // Only the declaration: documentation text can also name the attribute.
    let declaration = page
        .split_once("item-decl")
        .and_then(|(_, rest)| rest.split_once("</pre>"))
        .expect("the page shows the declaration")
        .0;
    assert!(
        declaration.contains("#[non_exhaustive]"),
        "{name} is non_exhaustive"
    );
    assert_eq!(ids(page, "structfield."), Vec::<String>::new(), "{name}");
    let signature = text(&item["signature"]);
    let variants: Vec<String> = match signature.split_once("enum ") {
        Some((_, body)) => {
            let (_, variants) = body.split_once('{').expect("variants");
            let variants = variants.trim_end_matches([' ', '}']).split(',');
            variants.map(|variant| variant.trim().to_owned()).collect()
        }
        None => Vec::new(),
    };
    let mut documented = ids(page, "variant.");
    documented.retain(|id| !id.contains('.'));
    assert_eq!(documented, variants, "variants of {name}");

    let own = section(page, "implementations", "trait-implementations");
    let functions: BTreeSet<String> = ids(own, "method.").into_iter().collect();
    let preferences = preferences();
    let expected: BTreeSet<String> = items
        .iter()
        .chain(list(&preferences["item"]))
        .filter_map(|item| text(&item["path"]).strip_prefix(&format!("{name}::")))
        .map(str::to_owned)
        .collect();
    assert_eq!(functions, expected, "functions of {name}");

    let traits = section(page, "trait-implementations", "synthetic-implementations");
    let traits: BTreeSet<String> = ids(traits, "impl-")
        .iter()
        .filter_map(|id| id.strip_suffix(&format!("-for-{name}")))
        .filter(|name| *name != "StructuralPartialEq")
        .map(str::to_owned)
        .collect();
    let derives: BTreeSet<String> = spec::texts(&item["derives"]).into_iter().collect();
    assert_eq!(traits, derives, "traits of {name}");
}

// ---------------------------------------------------------------------------------------------
// Examples
// ---------------------------------------------------------------------------------------------

/// A Rust file without its comments.
fn code(path: &str) -> String {
    let source = spec::read(path);
    let mut code = String::new();
    let mut in_block = false;
    for line in source.lines() {
        let line = line.split_once("//").map_or(line, |(code, _)| code);
        in_block |= line.contains("/*");
        if !in_block {
            code.push_str(line);
            code.push('\n');
        }
        in_block &= !line.contains("*/");
    }
    code
}

#[test]
fn tfn_026_consumer_minimal_compiles() {
    succeed(&mut cargo(&[
        "build",
        "--offline",
        "--quiet",
        "--package=rune-theme-projectious",
        "--example=consumer-minimal",
    ]));
}

#[test]
fn tfn_026_consumer_minimal_uses_the_theme_and_no_colour_value() {
    let code = code("examples/consumer-minimal.rs");
    for needed in [
        "ThemeOptions",
        "with_appearance",
        "color_scheme",
        "with_kit",
    ] {
        assert!(code.contains(needed), "the example does not use {needed}");
    }
    let named = ["System", "Light", "NavyDark", "DeepDark"]
        .iter()
        .all(|choice| code.contains(&format!("AppearanceChoice::{choice}")));
    assert!(
        named || code.contains("AppearanceChoice::all"),
        "the example does not offer each choice"
    );
    for colour in [
        "\"#", "Color::", "Color {", "hex(", "oklch", "oklab", "srgb", "rgb(", "rgba(", "hsl(",
        "0x",
    ] {
        assert!(!code.contains(colour), "the example contains `{colour}`");
    }
}

/// The tree of elements that `consumer-minimal` shows at each time, from Rune's headless tooling.
/// The example runs with the given system appearance and input script.
fn example_trees(folder: &Path, theme: &str, script: &str, times: &[f64]) -> Vec<JsonValue> {
    let (events, tree) = (folder.join("script.json"), folder.join("tree.json"));
    fs::write(&events, script).expect("write the script");
    let list: Vec<String> = times.iter().map(f64::to_string).collect();
    let mut command = cargo(&[
        "run",
        "--offline",
        "--quiet",
        "--package=rune-theme-projectious",
        "--example=consumer-minimal",
        "--",
        "--size=900x700",
    ]);
    command.args(["--theme", theme, "--tree-at", &list.join(",")]);
    command
        .arg("--script")
        .arg(&events)
        .arg("--tree")
        .arg(&tree);
    succeed(&mut command);
    (0..times.len())
        .map(|index| {
            let file = folder.join(format!("tree.{index}.json"));
            let text =
                fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            parse_owned(&text).expect("the tree is JSON")
        })
        .collect()
}

/// Roles of the parts of a grouped control, which need not take the focus one by one.
const CONTROL_ROLES: [&str; 7] = [
    "button", "option", "radio", "segment", "switch", "tab", "toggle",
];

fn elements(tree: &JsonValue) -> &[JsonValue] {
    tree["elements"].as_array().expect("a list of elements")
}

/// The index in `APPEARANCES` of the page colour that fills an element of the tree.
fn shown_appearance(tree: &JsonValue) -> usize {
    const PAGES: [&str; 3] = ["#f8f9fbff", "#132440ff", "#0e1720ff"];
    let shown: Vec<usize> = (0..PAGES.len())
        .filter(|index| elements(tree).iter().any(|e| e["fill"] == PAGES[*index]))
        .collect();
    assert_eq!(
        shown.len(),
        1,
        "the page colour of one appearance: {shown:?}"
    );
    shown[0]
}

/// The script that taps the middle of each rectangle, two seconds apart from second 1.
fn taps(rectangles: &[[f64; 4]]) -> String {
    let events: Vec<String> = (0_u32..)
        .zip(rectangles)
        .map(|(index, [x, y, width, height])| {
            let (time, x, y) = (
                1.0 + 2.0 * f64::from(index),
                x + width / 2.0,
                y + height / 2.0,
            );
            format!(r#"{{"t": {time}, "type": "tap", "x": {x}, "y": {y}}}"#)
        })
        .collect();
    format!("[{}]", events.join(","))
}

/// Taps every element that takes the focus or has the role of a control, and compares what each control does under a light and
/// a dark system with the table of TFN-007. It needs no knowledge of the example's labels.
#[test]
fn tfn_026_f6_1_consumer_minimal_has_a_control_for_each_choice() {
    let folder =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rtp-example-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("create folder");
    let start = example_trees(&folder, "light", "[]", &[0.5]);
    assert_eq!(shown_appearance(&start[0]), 0, "a light system shows Light");
    let is_field = |e: &&JsonValue| e["role"].as_str().is_some_and(|r| r.contains("text"));
    assert!(
        elements(&start[0])
            .iter()
            .any(|e| is_field(&e) && e["focusable"] == true),
        "a text field"
    );
    let controls: Vec<[f64; 4]> = elements(&start[0])
        .iter()
        .filter(|e| {
            let role = e["role"].as_str().unwrap_or_default();
            !is_field(e) && (e["focusable"] == true || CONTROL_ROLES.contains(&role))
        })
        .map(|e| {
            let rectangle = e["rect"].as_array().expect("a rectangle");
            std::array::from_fn(|index| rectangle[index].as_f64().expect("a number"))
        })
        .take(24)
        .collect();
    assert!(controls.len() >= 4, "four controls: {controls:?}");

    let script = taps(&controls);
    let times: Vec<f64> = (0_u32..)
        .zip(&controls)
        .map(|(index, _)| 2.8 + 2.0 * f64::from(index))
        .collect();
    let shown = |theme: &str| -> Vec<usize> {
        let trees = example_trees(&folder, theme, &script, &times);
        trees.iter().map(shown_appearance).collect()
    };
    let behaviour: Vec<(usize, usize)> = shown("light").into_iter().zip(shown("dark")).collect();
    for (choice, expected) in [
        ("System", (0, 1)),
        ("Light", (0, 0)),
        ("NavyDark", (1, 1)),
        ("DeepDark", (2, 2)),
    ] {
        assert!(
            behaviour.contains(&expected),
            "no control for {choice}: {behaviour:?}"
        );
    }
    let _ = fs::remove_dir_all(&folder);
}

/// `12.34` in `median: 12.34 ms`.
fn milliseconds(line: &str, name: &str) -> f64 {
    let number = line
        .strip_prefix(&format!("{name}: "))
        .and_then(|rest| rest.strip_suffix(" ms"))
        .unwrap_or_else(|| panic!("not `{name}: <ms> ms`: {line}"));
    let (whole, decimals) = number.split_once('.').expect("two decimals");
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    assert!(
        digits(whole) && digits(decimals) && decimals.len() == 2,
        "{line}"
    );
    number.parse().expect("a number")
}

#[test]
fn tfn_030_f6_2_switch_cost_prints_median_and_maximum() {
    let printed = stdout(succeed(&mut cargo(&[
        "run",
        "--offline",
        "--quiet",
        "--package=rune-theme-projectious",
        "--example=switch-cost",
    ])));
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines.len(), 2, "two lines: {printed}");
    let (median, max) = (
        milliseconds(lines[0], "median"),
        milliseconds(lines[1], "max"),
    );
    assert!(median <= max, "{printed}");
    assert!(max > 0.0, "{printed}");
}

// ---------------------------------------------------------------------------------------------
// Documentation
// ---------------------------------------------------------------------------------------------

/// Whether the text is good is for a person to judge; that these facts occur is checked here.
#[test]
fn tfn_027_f5_3_the_documentation_names_the_facts() {
    let interfaces = interfaces();
    let documentation = &list(&interfaces["documentation"])[0];
    let pages: String = spec::texts(&documentation["pages"])
        .iter()
        .map(|page| spec::read(page))
        .collect();
    let revision = rune_revision();
    for fact in [
        "rune-theme-projectious",
        "ThemeOptions",
        "AppearanceChoice",
        "with_kit",
        "color_scheme",
        "token-coverage.toml",
        "woff2",
        &revision[..7],
    ] {
        assert!(pages.contains(fact), "no page names {fact}");
    }
}
