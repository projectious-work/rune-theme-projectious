//! The public brand values (`brand-values@v4`) against the brand's token export, and their entries in the
//! coverage list together with those of `chart-colours@v3`.

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use common::{APPEARANCES, contrast, kit, list, string, strings, toml};
use rune::{Color, Easing};
use rune_theme_projectious::values::{BrandValues, Levels, TextStyle};
use rune_theme_projectious::{Appearance, AppearanceChoice};
use serde_json::Value as Json;
use toml::{Table, Value};

fn spec(file: &str) -> Table {
    toml(&format!("docs/specs/brand-values/v4/{file}"))
}

fn values() -> [(&'static str, BrandValues); 3] {
    APPEARANCES.map(|(name, choice)| (name, BrandValues::of(choice.resolve(false))))
}

/// The text at a path of the brand's token export, for example `spacing.1`.
fn exported(path: &str) -> String {
    let export: Json = serde_json::from_str(&common::text("brand/tokens.json")).expect("JSON");
    let place = path.split('.').fold(&export, |place, part| &place[part]);
    let value = place["value"].as_str();
    value.unwrap_or_else(|| panic!("no {path}")).to_owned()
}

/// The entry with this name in a list of the fixture.
fn entry(kind: &str, name: &str) -> Table {
    let fixture = spec("fixtures/brand-values.toml");
    let entries = list(&fixture, kind);
    let entry = entries.iter().find(|entry| string(entry, "name") == name);
    Table::clone(entry.unwrap_or_else(|| panic!("no {name}")))
}

/// The numbers of a `[[list]]` of the fixture, in units or without one.
fn numbers(name: &str) -> Vec<f32> {
    let entry = entry("list", name);
    let number = |place: &&Table| {
        let text = exported(string(place, "export"));
        text.trim_end_matches("px").parse().expect("a number")
    };
    list(&entry, "places").iter().map(number).collect()
}

#[test]
fn spacing_breakpoints_and_text_are_the_brands() {
    for (_, values) in values() {
        assert_eq!(values.spacing[..], numbers("SPACING"));
        let b = values.breakpoints;
        let breakpoints = [b.small, b.medium, b.large, b.extra_large];
        assert_eq!(breakpoints[..], numbers("BREAKPOINTS"));

        let text = values.text;
        for (name, style) in [
            ("DISPLAY", text.display),
            ("H1", text.h1),
            ("H2", text.h2),
            ("H3", text.h3),
            ("H4", text.h4),
            ("H5", text.h5),
            ("BODY_LARGE", text.body_large),
            ("BODY", text.body),
            ("CAPTION", text.caption),
            ("OVERLINE", text.overline),
            ("CODE", text.code),
        ] {
            let TextStyle {
                size,
                weight,
                line_height,
                ..
            } = style;
            let expected = numbers(&format!("TYPE_{name}"));
            assert_eq!([size, weight, line_height][..], expected, "{name}");
        }
    }
}

#[test]
fn motion_is_the_brands() {
    let seconds = |name: &str| {
        let text = exported(&format!("motion.duration.{name}"));
        let number: f32 = text.trim_end_matches("ms").parse().expect("a number");
        number / 1000.0
    };
    let curve = |name: &str| {
        let text = exported(&format!("motion.easing.{name}"));
        let numbers = text
            .trim_start_matches("cubic-bezier(")
            .trim_end_matches(')');
        let numbers = numbers.split(", ").map(|n| n.parse().expect("a number"));
        let numbers: Vec<f32> = numbers.collect();
        Easing::cubic(numbers[0], numbers[1], numbers[2], numbers[3])
    };
    for (_, values) in values() {
        let m = values.motion;
        let durations = [m.micro, m.standard, m.expand, m.page];
        assert_eq!(
            durations,
            ["micro", "standard", "expand", "page"].map(seconds)
        );
        assert_eq!(m.ease_out, curve("easeOut"));
        assert_eq!(m.ease_in, curve("easeIn"));
    }
}

#[test]
fn each_level_has_the_surface_and_light_edge_of_its_appearance() {
    let surface = |constant: &str, name: &str| {
        let entry = entry("colour", constant);
        exported(entry[name]["export"].as_str().expect("a path")) + "ff"
    };
    for ((name, values), (_, choice)) in values().into_iter().zip(APPEARANCES) {
        let kit = kit(choice);
        let levels = values.levels;
        assert_eq!(levels.page.surface, kit.c.page, "{name}");
        assert_eq!(levels.card.surface, kit.c.layer_01, "{name}");
        assert_eq!(
            levels.floating.surface.hex(),
            surface("LEVEL_FLOATING", name)
        );
        assert_eq!(levels.dialog.surface.hex(), surface("LEVEL_DIALOG", name));

        assert_eq!(levels.page.light_edge, 0.0);
        for (level, place) in [(levels.card, 1), (levels.floating, 2), (levels.dialog, 3)] {
            let rim = exported(&format!("elevation.appearance.{name}.rim.{place}"));
            let expected = rim
                .strip_prefix("inset 0 1px 0 rgba(255,255,255,")
                .map_or(0.0, |rest| {
                    rest.trim_end_matches(')').parse().expect("an opacity")
                });
            assert_eq!(level.light_edge, expected, "{name}: {rim}");
        }
    }
}

#[test]
fn the_values_differ_between_appearances_only_in_colours() {
    let light = BrandValues::of(Appearance::Light);
    for appearance in Appearance::all() {
        let mut values = BrandValues::of(*appearance);
        assert_eq!(values, BrandValues::of(*appearance));
        values.levels = light.levels;
        values.charts = light.charts;
        values.scales = light.scales;
        values.accent_text = light.accent_text;
        assert_eq!(values, light);
    }
}

/// The scales by the names of their fields.
fn scale(values: &BrandValues, path: &str) -> [Color; 12] {
    match path {
        "values.scales.midnight" => values.scales.midnight,
        "values.scales.orange" => values.scales.orange,
        "values.scales.slate" => values.scales.slate,
        _ => panic!("unknown scale {path}"),
    }
}

#[test]
fn each_step_of_a_scale_is_the_brands_for_the_appearance() {
    for (appearance, values) in values() {
        for name in ["midnight", "orange", "slate"] {
            let steps = scale(&values, &format!("values.scales.{name}"));
            let ramp = entry("scale", &name.to_uppercase());
            let ramp = ramp[appearance]["export"].as_str().expect("a path");
            for (step, colour) in (1..).zip(steps) {
                let expected = exported(&format!("{ramp}.{step}")).to_lowercase() + "ff";
                assert_eq!(colour.hex(), expected, "{name} {step} in {appearance}");
            }
        }
    }
}

#[test]
fn the_steps_for_text_are_readable_on_the_page_and_on_cards() {
    let fixture = spec("fixtures/contrast.toml");
    let mut checked = 0;
    for pair in list(&fixture, "scale") {
        let minimum = pair["minimum"].as_float().expect("a number");
        for (appearance, values) in values() {
            for path in strings(pair, "fields") {
                for step in pair["steps"].as_array().expect("a list") {
                    let step = step.as_integer().expect("a number");
                    let text = scale(&values, path)[usize::try_from(step - 1).expect("a step")];
                    for on in strings(pair, "on") {
                        let ratio = contrast(text, level(&values.levels, on));
                        let what = format!("{path} {step} on {on} in {appearance}: {ratio}");
                        assert!(ratio >= minimum, "{what}");
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 36);
}

#[test]
fn accent_text_is_the_brands_and_readable_on_the_page_and_on_cards() {
    let fixture = spec("fixtures/contrast.toml");
    let accent = list(&fixture, "accent")[0];
    assert_eq!(string(accent, "field"), "values.accent_text");
    let minimum = accent["minimum"].as_float().expect("a number");
    for (appearance, values) in values() {
        let expected = exported(&format!("surface.textAccent.{appearance}")) + "ff";
        assert_eq!(values.accent_text.hex(), expected, "{appearance}");
        for on in strings(accent, "on") {
            let ratio = contrast(values.accent_text, level(&values.levels, on));
            assert!(ratio >= minimum, "{on} in {appearance}: {ratio}");
        }
    }
}

#[test]
fn the_theme_attaches_no_extension_to_a_kit() {
    for (_, choice) in APPEARANCES {
        assert!(format!("{:?}", kit(choice)).contains("KitExtensions { len: 0 }"));
    }
}

fn level(levels: &Levels, path: &str) -> Color {
    let level = match path {
        "values.levels.page" => levels.page,
        "values.levels.card" => levels.card,
        "values.levels.floating" => levels.floating,
        "values.levels.dialog" => levels.dialog,
        _ => panic!("unknown level {path}"),
    };
    level.surface
}

/// The deviations that the pairs of the fixture need, as they must stand in the coverage list.
fn contrast_deviations() -> Vec<Table> {
    let fixture = spec("fixtures/contrast.toml");
    let reason = spec("interfaces.toml")["deviation"]["reason"].clone();
    let mut deviations = Vec::new();
    for pair in list(&fixture, "pair") {
        let minimum = pair["minimum"].as_float().expect("a number");
        for target in strings(pair, "fields") {
            for against in strings(pair, "on") {
                let ratio = |choice| {
                    let levels = BrandValues::of(AppearanceChoice::resolve(choice, false)).levels;
                    contrast(
                        common::colour(&kit(choice), target),
                        level(&levels, against),
                    )
                };
                let ratios = APPEARANCES.map(|(name, choice)| (name, ratio(choice)));
                let low = ratios.iter().filter(|(_, ratio)| *ratio < minimum);
                let low: Vec<&str> = low.map(|(name, _)| *name).collect();
                if low.is_empty() {
                    continue;
                }
                let ratios = ratios.map(|(name, ratio)| (name.to_owned(), Value::from(ratio)));
                deviations.push(Table::from_iter([
                    ("target".to_owned(), Value::from(target)),
                    ("against".to_owned(), Value::from(against)),
                    ("appearances".to_owned(), Value::from(low)),
                    ("ratio".to_owned(), Value::Table(Table::from_iter(ratios))),
                    ("reason".to_owned(), reason.clone()),
                ]));
            }
        }
    }
    deviations
}

#[test]
fn the_coverage_list_has_exactly_the_entries_of_the_specifications() {
    let coverage = toml("docs/token-coverage.toml");
    let charts = toml("docs/specs/chart-colours/v3/interfaces.toml");
    let own = |name: &str| {
        let is_own = |entry: &&Table| {
            ["path", "target", "against"]
                .iter()
                .filter_map(|key| entry.get(*key)?.as_str())
                .any(|name| name.starts_with("values."))
        };
        let entries = list(&coverage, name).into_iter().filter(is_own);
        entries.cloned().collect::<Vec<Table>>()
    };
    let key = |entry: &Table| {
        ["path", "target", "against"].map(|key| {
            entry
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        })
    };

    let interfaces = spec("interfaces.toml");
    let mut expected = [list(&interfaces, "coverage"), list(&charts, "coverage")].concat();
    expected.sort_by_key(|entry| key(entry));
    assert_eq!(own("value").iter().collect::<Vec<_>>(), expected);

    let mut deviations = own("deviation");
    for deviation in &mut deviations {
        let effect = deviation.remove("effect");
        assert!(effect.is_some_and(|text| text.as_str().is_some_and(|text| !text.is_empty())));
    }
    let mut expected = contrast_deviations();
    expected.extend(list(&charts, "deviation").into_iter().cloned());
    expected.sort_by_key(key);
    assert_eq!(deviations, expected);
}
