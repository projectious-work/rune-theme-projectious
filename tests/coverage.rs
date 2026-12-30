//! The coverage list against the `Kit` and the specification (TFN-018, TFN-020).

#![expect(clippy::unwrap_used, reason = "a helper that fails is a failed test")]

mod common;

use std::collections::BTreeSet;

use common::{APPEARANCES, colour, contrast, feature, kit, list, string, strings};
use rune_kit::Kit;
use rune_theme_projectious::AppearanceChoice;
use toml::{Table, Value};

/// Fields of `Kit` whose own fields are listed.
const GROUPS: [&str; 8] = [
    "c",
    "elevation",
    "ty",
    "radius",
    "motion",
    "glyph",
    "metrics",
    "roles",
];
/// Fields of `c` whose own fields are listed.
const STATES: [&str; 4] = ["success", "warning", "danger", "info"];

/// The list without the entries about the module `values`, which `tests/values.rs` checks.
fn coverage() -> Table {
    let mut coverage = common::toml("docs/token-coverage.toml");
    for (list, keys) in [
        ("value", &["path"][..]),
        ("deviation", &["target", "against"]),
    ] {
        let entries = coverage[list].as_array_mut().unwrap();
        // `tests/panels.rs` checks the colours of panels.
        entries.retain(|entry| {
            let path = entry.get("path").and_then(Value::as_str);
            !path.is_some_and(|path| path.starts_with("code."))
        });
        entries.retain(|entry| !keys.iter().any(|key| is_public_value(entry.get(key))));
    }
    coverage
}

fn is_public_value(name: Option<&Value>) -> bool {
    name.and_then(Value::as_str)
        .is_some_and(|name| name.starts_with("values."))
}

/// The field paths in the indented `Debug` output, which has four spaces for each level.
fn field_paths(kit: &Kit) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    let (mut group, mut state) = ("", "");
    let output = format!("{kit:#?}");
    for line in output.lines() {
        let field = line.trim_start();
        let Some((name, _)) = field.split_once(':') else {
            continue;
        };
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            continue;
        }
        match line.len() - field.len() {
            4 => {
                (group, state) = (name, "");
                if !GROUPS.contains(&name) {
                    paths.insert(name.to_owned());
                }
            }
            8 if GROUPS.contains(&group) => {
                state = name;
                if group != "c" || !STATES.contains(&name) {
                    paths.insert(format!("{group}.{name}"));
                }
            }
            12 if group == "c" && STATES.contains(&state) => {
                paths.insert(format!("c.{state}.{name}"));
            }
            _ => {}
        }
    }
    paths
}

/// What the two lists do not have in common, as the message of a failed check.
fn difference(listed: &BTreeSet<String>, actual: &BTreeSet<String>) -> Vec<String> {
    let missing = actual.difference(listed).map(|p| format!("missing: {p}"));
    let unknown = listed.difference(actual).map(|p| format!("unknown: {p}"));
    missing.chain(unknown).collect()
}

fn listed_paths(coverage: &Table) -> Vec<&str> {
    let values = list(coverage, "value");
    values.iter().map(|value| string(value, "path")).collect()
}

#[test]
fn the_list_names_every_field_of_the_kit_once_in_order() {
    let coverage = coverage();
    let listed = listed_paths(&coverage);
    let set: BTreeSet<_> = listed.iter().map(|&path| path.to_owned()).collect();
    let difference = difference(&set, &field_paths(&kit(AppearanceChoice::Light)));
    assert!(
        difference.is_empty(),
        "docs/token-coverage.toml:\n{}",
        difference.join("\n")
    );
    assert!(listed.is_sorted() && listed.len() == set.len());
}

#[test]
fn missing_and_unknown_paths_are_named() {
    let actual = field_paths(&kit(AppearanceChoice::Light));
    // Also a field that other crates cannot access.
    for path in [
        "dark",
        "c.page",
        "c.info.border",
        "elevation.input",
        "metrics.touch_controls",
    ] {
        assert!(actual.contains(path), "{path}");
    }
    let mut listed = actual.clone();
    listed.remove("elevation.input");
    listed.insert("c.new".to_owned());
    assert_eq!(
        difference(&listed, &actual),
        ["missing: elevation.input", "unknown: c.new"]
    );
}

/// The Tabler name of the icon that `icons@v1` gives the field at `path`, in place of Rune's.
fn icon(path: &str) -> Option<String> {
    let field = path.strip_prefix("glyph.")?;
    let icons = common::toml("docs/specs/icons/v1/interfaces.toml");
    let constant = icons["glyph"][field].as_str().unwrap();
    Some(constant.to_ascii_lowercase().replace('_', "-"))
}

fn spacing() -> Table {
    common::toml("docs/specs/component-spacing/v2/interfaces.toml")
}

/// The rule that `component-spacing@v2` gives the group at `path`, if it has distances (SPA-005).
fn spacing_rule(path: &str) -> Option<String> {
    let spacing = spacing();
    let mut groups = list(&spacing, "distance").into_iter();
    groups.find(|field| string(field, "group") == path)?;
    let coverage = spacing["coverage"].as_table().unwrap();
    let is_field = string(coverage, "field_rule_for") == path;
    Some(string(coverage, if is_field { "field_rule" } else { "rule" }).to_owned())
}

/// Origin and token or rule of a path, as the specification decides them.
fn expected_origin(path: &str, brand: &[&Table]) -> Table {
    let mut entry = Table::new();
    let mut set = |key: &str, value: Value| {
        entry.insert(key.to_owned(), value);
    };
    set("path", path.into());
    let in_fixture = brand.iter().find(|e| strings(e, "fields").contains(&path));
    if let Some(fixture) = in_fixture {
        set("origin", "brand".into());
        let token = if let Some(all) = fixture.get("all") {
            all["source"].clone()
        } else {
            let source = |(name, _)| (String::from(name), fixture[name]["source"].clone());
            Value::Table(APPEARANCES.map(source).into_iter().collect())
        };
        set("token", token);
        return entry;
    }
    if path == "metrics.focus_ring" {
        set("origin", "brand".into());
        set("token", "focusRing".into());
        return entry;
    }
    if let Some(name) = icon(path) {
        set("origin", "brand".into());
        set("token", format!("tabler:{name}").into());
        return entry;
    }
    set("origin", "derived".into());
    let preferences = common::toml("docs/specs/accessibility-preferences/v2/interfaces.toml");
    let calm = common::toml(&common::calm_look::path("interfaces.toml"));
    let changed = [&preferences, &calm].map(|table| list(table, "coverage"));
    if let Some(changed) = changed
        .into_iter()
        .flatten()
        .find(|entry| string(entry, "path") == path)
    {
        set("rule", changed["rule"].clone());
        return entry;
    }
    if let Some(rule) = spacing_rule(path) {
        set("rule", rule.into());
        return entry;
    }
    let rule = match path {
        "metrics.hour_cycle" | "metrics.touch_controls" => "KitEnv",
        "metrics.button" | "metrics.icon_button" => {
            "the brand's control heights, with two smaller steps"
        }
        "metrics.checkbox" => "checked in c.bg_accent with a mark in c.submit_icon",
        "ring" => "none, because each shadow list has its own edge",
        _ if path.starts_with("elevation.") => {
            "the brand's shadows and edges as [elevation] of theme-foundation gives them; some lists have only one of the two or are empty"
        }
        _ if path.starts_with("motion.") => "the brand's durations and ease-out curve",
        _ if path.starts_with("ty.") => "the brand's families in sizes for controls",
        _ => "Kit::from_palette_focus",
    };
    set("rule", rule.into());
    entry
}

#[test]
fn each_value_has_the_origin_that_the_specification_gives_it() {
    let coverage = coverage();
    let fixture = feature("fixtures/brand-values.toml");
    let brand = list(&fixture, "brand");
    for value in list(&coverage, "value") {
        assert_eq!(*value, expected_origin(string(value, "path"), &brand));
    }
}

/// A deviation without its `effect`, which the specification leaves to the list.
fn without_effect(deviation: &Table) -> Table {
    let mut deviation = deviation.clone();
    let effect = deviation.remove("effect");
    let text = effect.as_ref().and_then(Value::as_str).unwrap_or_default();
    assert!(!text.trim().is_empty(), "no effect: {deviation:?}");
    deviation
}

fn expected_deviations() -> Vec<Table> {
    let interfaces = feature("interfaces.toml");
    let coverage = interfaces["coverage"].as_table().unwrap();
    let all = || Value::from(APPEARANCES.map(|(name, _)| name).to_vec());

    let mut deviations: Vec<Table> = list(coverage, "deviations").into_iter().cloned().collect();
    // icons@v1 resolves this one.
    deviations.retain(|deviation| string(deviation, "target") != "glyph.*");
    for deviation in &mut deviations {
        deviation.entry("appearances").or_insert_with(all);
    }

    let (spacing, preferences) = (
        spacing(),
        common::toml("docs/specs/accessibility-preferences/v2/interfaces.toml"),
    );
    let added = [&spacing, &preferences].map(|table| list(table, "deviation"));
    for deviation in added.into_iter().flatten() {
        let mut deviation = without_effect(deviation);
        deviation.remove("requirements");
        deviations.push(deviation);
    }

    let reasons = coverage["contrast_reasons"].as_table().unwrap();
    for deviation in list(&feature("fixtures/contrast.toml"), "deviation") {
        let mut deviation = deviation.clone();
        deviation.remove("minimum");
        let target = string(&deviation, "target").to_owned();
        let covers = |targets: &str| targets.split(", ").any(|t| t == target);
        let (_, reason) = reasons.iter().find(|(targets, _)| covers(targets)).unwrap();
        deviation.insert("reason".to_owned(), reason.clone());
        deviations.push(deviation);
    }
    deviations.sort_by_key(|d| {
        let against = d.get("against").and_then(Value::as_str).unwrap_or_default();
        (string(d, "target").to_owned(), against.to_owned())
    });
    deviations
}

#[test]
fn the_list_has_exactly_the_known_deviations_in_order() {
    let coverage = coverage();
    let actual: Vec<Table> = list(&coverage, "deviation")
        .into_iter()
        .map(without_effect)
        .collect();
    assert_eq!(actual, expected_deviations());
}

#[test]
fn each_contrast_deviation_has_the_ratio_of_the_kit_and_is_below_its_minimum() {
    let coverage = coverage();
    let fixture = feature("fixtures/contrast.toml");
    let minimums = list(&fixture, "deviation");
    let deviations = list(&coverage, "deviation");
    for (name, choice) in APPEARANCES {
        let kit = kit(choice);
        for deviation in deviations.iter().filter(|d| d.contains_key("against")) {
            let (target, against) = (string(deviation, "target"), string(deviation, "against"));
            let place = format!("{name}: {target} on {against}");
            let ratio = contrast(colour(&kit, target), colour(&kit, against));
            assert_eq!(Some(ratio), deviation["ratio"][name].as_float(), "{place}");

            let known =
                |d: &&&Table| string(d, "target") == target && string(d, "against") == against;
            let minimum = minimums.iter().find(known).unwrap()["minimum"].as_float();
            let below = strings(deviation, "appearances").contains(&name);
            assert_eq!(Some(ratio) < minimum, below, "{place}");
        }
    }
}
