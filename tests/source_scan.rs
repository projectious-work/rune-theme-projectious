//! Rules for the source of the theme crate that the compiler does not check: module dependencies,
//! brand colours only in `brand`, `Kit` fields assigned only in `mapping`, and no access to
//! network, files or processes (RTA-011, RTA-012, RTA-013, RTA-030).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The modules in `src/`, by name, without comments and without their unit tests.
fn modules() -> BTreeMap<String, String> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let entries = fs::read_dir(source).expect("list src/");
    entries
        .map(|entry| {
            let path = entry.expect("read an entry of src/").path();
            // A folder or another kind of file would escape the checks below.
            assert_eq!(
                path.extension().and_then(|e| e.to_str()),
                Some("rs"),
                "{path:?}"
            );
            let name = path.file_stem().expect("a name").to_string_lossy();
            let text = fs::read_to_string(&path).expect("read a module");
            (name.into_owned(), code(&text))
        })
        .collect()
}

/// The code before the unit tests, without comments.
fn code(text: &str) -> String {
    let text = text.split("#[cfg(test)]").next().unwrap_or_default();
    let lines = text
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default());
    lines.collect::<Vec<_>>().join("\n")
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The names that directly follow `root` in paths, also inside `root::{a, b::c}`.
fn members(code: &str, root: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (start, _) in code.match_indices(root) {
        if code[..start].ends_with(is_word) {
            continue;
        }
        let rest = &code[start + root.len()..];
        let first_word = |text: &str| -> String {
            text.trim_start()
                .chars()
                .take_while(|c| is_word(*c))
                .collect()
        };
        let Some(group) = rest.strip_prefix('{') else {
            found.insert(first_word(rest));
            continue;
        };
        let (mut depth, mut item) = (0_u32, 0);
        for (index, c) in group.char_indices() {
            match c {
                '{' => depth += 1,
                '}' if depth > 0 => depth -= 1,
                ',' | '}' if depth == 0 => {
                    found.insert(first_word(&group[item..index]));
                    item = index + 1;
                    if c == '}' {
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    found.remove("");
    found
}

/// Whether the line builds the type `name` from its fields, as opposed to a function that returns it.
fn builds(line: &str, name: &str) -> bool {
    line.match_indices(&format!("{name} {{")).any(|(start, _)| {
        let before = line[..start].trim_end();
        !before.ends_with("->") && !line[..start].ends_with(is_word)
    })
}

/// Whether the code contains a colour as a literal: six or more hexadecimal digits after `0x` or
/// `#`, or a constructor or constant of `Color` that states one.
fn has_colour_literal(code: &str) -> bool {
    let digits = |rest: &str| {
        let literal = rest.chars().take_while(|c| is_word(*c));
        literal.filter(char::is_ascii_hexdigit).count() >= 6
    };
    let hexadecimal = ["0x", "#"]
        .iter()
        .any(|prefix| code.split(prefix).skip(1).any(digits));
    // Only `Color::srgb` with a brand constant is needed.
    let colour_items = members(code, "Color::");
    let constructors = [
        "oklch", "oklcha", "hex", "srgba", "srgb_u8", "srgba_u8", "p3", "p3a",
    ];
    let words: BTreeSet<&str> = code.split(|c| !is_word(c)).collect();
    hexadecimal
        || code.lines().any(|line| builds(line, "Color"))
        || code
            .split("srgb(")
            .skip(1)
            .any(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        || colour_items.iter().any(|item| item != "srgb")
        || constructors.iter().any(|name| words.contains(name))
}

/// The lines that assign to a field, or build a `Kit` or one of its groups from its fields.
fn field_assignments(code: &str) -> Vec<&str> {
    let assigns = |line: &str| {
        let sign = line.char_indices().find(|(_, c)| *c == '=').map(|(i, _)| i);
        let Some((left, right)) = sign.map(|i| (&line[..i], &line[i + 1..])) else {
            return false;
        };
        let comparison = right.starts_with(['=', '>']) || left.ends_with(['=', '!', '<', '>']);
        let place = left.trim_end_matches(['+', '-', '*', '/']).trim();
        !comparison && !place.contains(' ') && place.contains('.')
    };
    let types = ["Kit", "Palette", "Radius", "Metrics", "StateColors"];
    let lines = code.lines();
    lines
        .filter(|line| assigns(line) || types.iter().any(|name| builds(line, name)))
        .collect()
}

#[test]
fn modules_and_their_dependencies_match_the_architecture() {
    let architecture = common::toml("docs/specs/rune-theme-architecture/v4/interfaces.toml");
    let mut sources = modules();
    sources.remove("lib").expect("src/lib.rs");

    let catalog = common::list(&architecture, "module");
    let known: BTreeSet<&str> = catalog
        .iter()
        .map(|module| common::string(module, "id"))
        .collect();
    for module in &catalog {
        let id = common::string(module, "id");
        let mut allowed: BTreeSet<&str> =
            common::strings(module, "depends_on").into_iter().collect();
        for user in &catalog {
            if user.contains_key("used_by") && common::strings(user, "used_by").contains(&id) {
                allowed.insert(common::string(user, "id"));
            }
        }
        let Some(code) = sources.remove(id) else {
            assert!(module.contains_key("added_by"), "module {id} is missing");
            continue;
        };
        let mut used = members(&code, "crate::");
        used.extend(members(&code, "super::"));
        for name in &used {
            assert!(
                known.contains(name.as_str()),
                "{id} uses {name}, which is no module"
            );
            assert!(allowed.contains(name.as_str()), "{id} must not use {name}");
        }
    }
    assert!(
        sources.is_empty(),
        "not in the architecture: {:?}",
        sources.keys()
    );
}

#[test]
fn colour_literals_are_only_in_brand() {
    let modules = modules();
    assert!(has_colour_literal(&modules["brand"]));
    for (name, code) in modules.iter().filter(|(name, _)| *name != "brand") {
        assert!(!has_colour_literal(code), "src/{name}.rs contains a colour");
    }
}

#[test]
fn kit_fields_are_assigned_only_in_mapping() {
    let modules = modules();
    assert!(!field_assignments(&modules["mapping"]).is_empty());
    for (name, code) in modules.iter().filter(|(name, _)| *name != "mapping") {
        assert_eq!(field_assignments(code), [""; 0], "src/{name}.rs");
    }
}

#[test]
fn the_crate_uses_no_network_files_or_processes() {
    for (name, code) in modules() {
        let used = members(&code, "std::");
        for forbidden in ["net", "fs", "process"] {
            assert!(
                !used.contains(forbidden),
                "src/{name}.rs uses std::{forbidden}"
            );
        }
    }
}

/// The theme reports missing fonts as a value and leaves the output to the application (FRG-009).
#[test]
fn the_crate_prints_nothing() {
    for (name, code) in modules() {
        for output in ["print!", "println!", "dbg!", "std::io"] {
            assert!(!code.contains(output), "src/{name}.rs uses {output}");
        }
    }
}

#[test]
fn the_scan_finds_what_it_looks_for() {
    let names = |code, root| members(code, root).into_iter().collect::<Vec<_>>();
    assert_eq!(
        names("use crate::brand::{self, Shades};", "crate::"),
        ["brand"]
    );
    assert_eq!(
        names(
            "use std::{\n    fs::{self, File},\n    net,\n};\nstd::process::exit(1)",
            "std::"
        ),
        ["fs", "net", "process"]
    );
    assert_eq!(names("not_std::fs", "std::"), [""; 0]);

    for code in [
        "Color::srgb(0xe05232)",
        "Color::srgb(0xe0_52_32)",
        "Color::srgb(14_702_130)",
        "hex(\"#fff\")",
        "\"#e05232\"",
        "Color::WHITE",
        "Color { r: 1.0 }",
        "oklch(0.5, 0.1, 20.0)",
    ] {
        assert!(has_colour_literal(code), "{code}");
    }
    assert!(!has_colour_literal(
        "Color::srgb(shades.light); #[derive(Clone)]"
    ));

    for code in [
        "kit.c.page = page;",
        "    c.page=page;",
        "Kit { dark, ..kit }",
        "x.y += 1.0;",
    ] {
        assert_eq!(field_assignments(code).len(), 1, "{code}");
    }
    for code in [
        "let a = b.c;",
        "a.b == c",
        "fn kit() -> Kit {",
        "a.b => c",
        "KitTheme {",
    ] {
        assert_eq!(field_assignments(code), [""; 0], "{code}");
    }
}
