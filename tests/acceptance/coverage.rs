//! TFN-018 and TFN-020: the coverage list `docs/token-coverage.toml`.

use std::collections::{BTreeMap, BTreeSet};

use toml::{Table, Value};

use crate::contrast;
use crate::kit::{APPEARANCES, brand_values, fields};
use crate::spec::{self, list, text};

fn whole_list() -> Table {
    spec::table("docs/token-coverage.toml")
}

/// The entries of this specification: all but those of `brand-values`, `chart-colours` and
/// `base-components`, which TFN-034 allows.
fn coverage() -> Table {
    let mut coverage = whole_list();
    for name in ["value", "deviation"] {
        let entries = coverage[name].as_array_mut().expect("a list");
        entries.retain(|entry| {
            // The colours of panels (BCO-015).
            let path = entry.get("path").map_or("", text);
            !path.starts_with("code.")
                && !["path", "target", "against"]
                    .iter()
                    .filter_map(|key| entry.get(key))
                    .any(|name| text(name).starts_with("values."))
        });
    }
    coverage
}

fn preferences() -> Table {
    spec::table("docs/specs/accessibility-preferences/v2/interfaces.toml")
}

fn spacing() -> Table {
    spec::table("docs/specs/component-spacing/v2/interfaces.toml")
}

/// The rule text of the origin with this `match` in `[[coverage.origins]]`.
fn rule(interfaces: &Table, matches: &str) -> String {
    let origins = list(&interfaces["coverage"]["origins"]);
    let origin = origins
        .iter()
        .find(|origin| text(&origin["match"]) == matches);
    text(&origin.expect("the contract has this origin")["rule"]).to_owned()
}

fn table(members: &[(&str, Value)]) -> Table {
    members
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

/// The entry that `[[coverage.origins]]` gives a path: the first match decides.
fn expected_value(interfaces: &Table, path: &str) -> Table {
    let brand = |token: Value| {
        table(&[
            ("path", path.into()),
            ("origin", "brand".into()),
            ("token", token),
        ])
    };
    let derived = |matches: &str| {
        table(&[
            ("path", path.into()),
            ("origin", "derived".into()),
            ("rule", rule(interfaces, matches).into()),
        ])
    };
    if let Some(value) = brand_values().into_iter().find(|value| value.path == path) {
        let [light, navy, deep] = value.sources;
        return brand(if value.shared {
            light.into()
        } else {
            table(&[
                ("light", light.into()),
                ("navy", navy.into()),
                ("deep", deep.into()),
            ])
            .into()
        });
    }
    // Added by component-spacing@v2 (TFN-034, SPA-005).
    let spacing = spacing();
    let mut distances = list(&spacing["distance"]).iter();
    if distances.any(|field| text(&field["group"]) == path) {
        let is_field = text(&spacing["coverage"]["field_rule_for"]) == path;
        let rule = if is_field { "field_rule" } else { "rule" };
        return table(&[
            ("path", path.into()),
            ("origin", "derived".into()),
            ("rule", spacing["coverage"][rule].clone()),
        ]);
    }
    // Changed by accessibility-preferences@v2 (TFN-034, PRE-023).
    // And by calm-look@v1 (CLK-011).
    let calm = spec::table(&spec::calm_look::path("interfaces.toml"));
    let preferences = preferences();
    let changed = [&preferences, &calm].map(|table| list(&table["coverage"]));
    let mut changed = changed.into_iter().flatten();
    if let Some(entry) = changed.find(|entry| text(&entry["path"]) == path) {
        let entry = ["path", "origin", "rule"].map(|key| (key, entry[key].clone()));
        return table(&entry);
    }
    match path {
        "metrics.focus_ring" => brand("focusRing".into()),
        "metrics.hour_cycle" | "metrics.touch_controls" => {
            derived("metrics.hour_cycle, metrics.touch_controls")
        }
        "metrics.button" | "metrics.icon_button" => derived("metrics.button, metrics.icon_button"),
        "metrics.checkbox" => derived("metrics.checkbox"),
        "ring" => derived("ring"),
        // Added by icons@v1 (TFN-034, ICO-011).
        _ if path.starts_with("glyph.") => {
            let icons = spec::table("docs/specs/icons/v1/interfaces.toml");
            let constant = text(&icons["glyph"][&path["glyph.".len()..]]);
            let name = constant.to_ascii_lowercase().replace('_', "-");
            brand(format!("tabler:{name}").into())
        }
        _ if path.starts_with("elevation.") => derived("elevation.*"),
        _ if path.starts_with("motion.") => derived("motion.*"),
        _ if path.starts_with("ty.") => derived("ty.*"),
        _ => derived("every other path"),
    }
}

/// Names each path that only one side has; `Ok` if there is none.
fn compare_paths(listed: &[String], actual: &[String]) -> Result<(), String> {
    let (listed_set, actual_set): (BTreeSet<_>, BTreeSet<_>) =
        (listed.iter().collect(), actual.iter().collect());
    let missing: Vec<_> = actual_set.difference(&listed_set).collect();
    let unknown: Vec<_> = listed_set.difference(&actual_set).collect();
    if missing.is_empty() && unknown.is_empty() {
        Ok(())
    } else {
        Err(format!("missing: {missing:?}; unknown: {unknown:?}"))
    }
}

fn kit_paths() -> Vec<String> {
    let paths: Vec<String> = fields(&contrast::kits()[0])
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    // Fields that other crates cannot access are part of the Debug output.
    for path in [
        "dark",
        "c.success.border",
        "elevation.input",
        "metrics.touch_controls",
    ] {
        assert!(
            paths.iter().any(|other| other == path),
            "no {path}: {paths:?}"
        );
    }
    paths
}

fn listed_paths(coverage: &Table) -> Vec<String> {
    list(&coverage["value"])
        .iter()
        .map(|value| text(&value["path"]).to_owned())
        .collect()
}

#[test]
fn tfn_018_f5_1_the_coverage_list_has_every_field_of_the_kit() {
    if let Err(difference) = compare_paths(&listed_paths(&coverage()), &kit_paths()) {
        panic!("docs/token-coverage.toml: {difference}");
    }
}

#[test]
fn tfn_018_f5_1_a_deleted_or_unknown_entry_is_named() {
    let mut paths = kit_paths();
    let deleted = paths.remove(3);
    let message = compare_paths(&paths, &kit_paths()).expect_err("an entry is missing");
    assert!(message.contains(&format!("{deleted:?}")), "{message}");
    paths.push("c.unknown".to_owned());
    let message = compare_paths(&paths, &kit_paths()).expect_err("an entry is unknown");
    assert!(message.contains("c.unknown"), "{message}");
}

#[test]
fn tfn_018_every_entry_has_the_specified_origin_and_keys() {
    let interfaces = spec::interfaces();
    for value in list(&coverage()["value"]) {
        let actual = value.as_table().expect("a table");
        let expected = expected_value(&interfaces, text(&actual["path"]));
        assert_eq!(actual, &expected);
    }
}

#[test]
fn tfn_018_the_entries_are_sorted_and_each_occurs_once() {
    let coverage = whole_list();
    let mut keys: Vec<&str> = coverage.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["deviation", "value"]);

    let paths = listed_paths(&coverage);
    assert!(paths.windows(2).all(|pair| pair[0] < pair[1]), "{paths:?}");

    let deviations: Vec<(String, String)> = list(&coverage["deviation"])
        .iter()
        .map(|deviation| (target(deviation), against(deviation)))
        .collect();
    assert!(
        deviations.windows(2).all(|pair| pair[0] < pair[1]),
        "{deviations:?}"
    );

    let source = spec::read("docs/token-coverage.toml");
    if let Err(problem) = check_entry_order(&source, paths.len(), deviations.len()) {
        panic!("docs/token-coverage.toml: {problem}");
    }
}

/// Checks that all `[[value]]` headers stand before all `[[deviation]]` headers. The counts from
/// the parsed file show that the search found the real headers and nothing else.
fn check_entry_order(source: &str, values: usize, deviations: usize) -> Result<(), String> {
    let headers: Vec<&str> = source
        .lines()
        .filter_map(|line| {
            let line = line.trim_start();
            ["[[value]]", "[[deviation]]"]
                .into_iter()
                .find(|header| line.starts_with(header))
        })
        .collect();
    let mut expected = vec!["[[value]]"; values];
    expected.resize(values + deviations, "[[deviation]]");
    match headers.iter().zip(&expected).position(|(a, b)| a != b) {
        Some(index) => Err(format!("values first, then deviations: header {index}")),
        None if headers.len() == expected.len() => Ok(()),
        None => Err(format!(
            "{} headers, but {} entries",
            headers.len(),
            expected.len()
        )),
    }
}

/// The target, without the quotes that the contract allows around a name.
fn target(deviation: &Value) -> String {
    text(&deviation["target"]).trim_matches('"').to_owned()
}

fn against(deviation: &Value) -> String {
    deviation
        .get("against")
        .map_or_else(String::new, |against| text(against).to_owned())
}

/// Every deviation that the contract requires, by target and background, with its reason and
/// appearances.
fn expected_deviations() -> BTreeMap<(String, String), (String, BTreeSet<String>)> {
    let interfaces = spec::interfaces();
    let coverage = &interfaces["coverage"];
    let reasons = coverage["contrast_reasons"].as_table().expect("a table");
    let contrast_reason = |target: &str| {
        let reason = reasons
            .iter()
            .find(|(targets, _)| targets.split(", ").any(|other| other == target));
        text(reason.expect("a reason for each contrast deviation").1).to_owned()
    };
    let appearances = |deviation: &Value| -> BTreeSet<String> {
        deviation.get("appearances").map_or_else(
            || APPEARANCES.map(str::to_owned).into(),
            |list| spec::texts(list).into_iter().collect(),
        )
    };
    let mut expected = BTreeMap::new();
    for deviation in list(&contrast::fixture()["deviation"]) {
        let target = target(deviation);
        let reason = contrast_reason(&target);
        let key = (target, against(deviation));
        expected.insert(key, (reason, appearances(deviation)));
    }
    let icons = spec::table("docs/specs/icons/v1/interfaces.toml");
    let resolved = text(&icons["coverage"]["removed_deviation"]);
    for deviation in list(&coverage["deviations"]) {
        if target(deviation) == resolved {
            continue;
        }
        let reason = text(&deviation["reason"]).to_owned();
        let key = (target(deviation), String::new());
        expected.insert(key, (reason, appearances(deviation)));
    }
    let (spacing, preferences) = (spacing(), preferences());
    let added = [&spacing, &preferences].map(|table| list(&table["deviation"]));
    for deviation in added.into_iter().flatten() {
        let reason = text(&deviation["reason"]).to_owned();
        let key = (target(deviation), String::new());
        expected.insert(key, (reason, appearances(deviation)));
    }
    expected
}

#[test]
fn tfn_020_f5_2_the_list_has_exactly_the_specified_deviations() {
    let mut expected = expected_deviations();
    let kits = contrast::kits();
    for deviation in list(&coverage()["deviation"]) {
        let members = deviation.as_table().expect("a table");
        let (target, against) = (target(deviation), against(deviation));
        let (reason, appearances) = expected
            .remove(&(target.clone(), against.clone()))
            .unwrap_or_else(|| panic!("unknown deviation {target} against `{against}`"));
        let listed = spec::texts(&deviation["appearances"]);
        assert_eq!(listed.len(), appearances.len(), "{target}");
        assert_eq!(
            listed.into_iter().collect::<BTreeSet<_>>(),
            appearances,
            "{target}"
        );
        assert_eq!(text(&deviation["reason"]), reason, "{target}");
        assert!(!text(&deviation["effect"]).trim().is_empty(), "{target}");

        let mut keys = BTreeSet::from(["target", "appearances", "reason", "effect"]);
        if !against.is_empty() {
            keys.extend(["against", "ratio"]);
            contrast::assert_ratios(&kits, &target, &against, &deviation["ratio"]);
        }
        let actual: BTreeSet<&str> = members.keys().map(String::as_str).collect();
        assert_eq!(actual, keys, "{target}");
    }
    assert!(expected.is_empty(), "missing: {:?}", expected.keys());
}
