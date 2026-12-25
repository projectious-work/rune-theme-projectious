//! The public brand values, compared with the values that the specifications fix
//! (`extended-values@v1` and `chart-colours@v2`).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use common::{APPEARANCES, list, string, strings, toml};
use rune::Easing;
use rune_theme_projectious::values::{BrandValues, TextStyle};
use rune_theme_projectious::{Appearance, BRAND_RELEASE};
use toml::{Table, Value};

fn fixture() -> Table {
    toml("docs/specs/extended-values/v1/fixtures/brand-values.toml")
}

fn values() -> [(&'static str, usize, BrandValues); 3] {
    let mut index = 0;
    APPEARANCES.map(|(name, choice)| {
        let entry = (name, index, BrandValues::of(choice.resolve(false)));
        index += 1;
        entry
    })
}

/// The numbers of a `[[list]]` of the fixture.
fn numbers(name: &str) -> Vec<f32> {
    let fixture = fixture();
    let lists = list(&fixture, "list");
    let entry = lists.iter().find(|entry| string(entry, "name") == name);
    let places = list(entry.unwrap_or_else(|| panic!("no {name}")), "places");
    let number = |place: &&Table| place["value"].as_float().expect("a number") as f32;
    places.iter().map(number).collect()
}

/// The colour of a `[[colour]]` of the fixture in an appearance.
fn colour(name: &str, appearance: &str) -> String {
    let fixture = fixture();
    let colours = list(&fixture, "colour");
    let entry = colours.iter().find(|entry| string(entry, "name") == name);
    let value = entry.expect("the colour")[appearance]["value"].as_str();
    format!("{}ff", value.expect("a text"))
}

#[test]
fn spacing_breakpoints_and_text_are_the_brands() {
    assert_eq!(BRAND_RELEASE, "v3.0.2");
    for (_, _, values) in values() {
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
    for (_, _, values) in values() {
        let m = values.motion;
        let durations = [m.micro, m.standard, m.expand, m.page];
        assert_eq!(durations, [0.1, 0.2, 0.3, 0.4]);
        assert_eq!(m.ease_out, Easing::cubic(0.33, 1.0, 0.68, 1.0));
        assert_eq!(m.ease_in, Easing::cubic(0.32, 0.0, 0.67, 0.0));
    }
}

#[test]
fn each_level_has_the_surface_and_light_edge_of_its_appearance() {
    for ((name, index, values), (_, choice)) in values().into_iter().zip(APPEARANCES) {
        let kit = common::kit(choice);
        let levels = values.levels;
        assert_eq!(levels.page.surface, kit.c.page, "{name}");
        assert_eq!(levels.card.surface, kit.c.layer_01, "{name}");
        assert_eq!(
            levels.floating.surface.hex(),
            colour("LEVEL_FLOATING", name)
        );
        assert_eq!(levels.dialog.surface.hex(), colour("LEVEL_DIALOG", name));

        assert_eq!(levels.page.light_edge, 0.0);
        for (level, rim) in [
            (levels.card, "CARD"),
            (levels.floating, "FLOATING"),
            (levels.dialog, "DIALOG"),
        ] {
            let expected = numbers(&format!("RIM_{rim}"))[index];
            assert_eq!(level.light_edge, expected, "{name} {rim}");
        }
    }
}

#[test]
fn chart_colours_are_those_of_the_palette() {
    let palette = toml("docs/specs/chart-colours/v2/fixtures/palette.toml");
    for (name, _, values) in values() {
        let expected = palette[name].as_table().expect("a table");
        let charts = values.charts;
        let series = charts.series.map(|colour| colour.hex());
        let text = |key: &str| expected.get(key).and_then(Value::as_str).expect("a colour");
        let wanted = strings(expected, "series").into_iter();
        assert_eq!(
            series[..],
            wanted.map(|c| format!("{c}ff")).collect::<Vec<_>>()
        );
        assert_eq!(charts.gain.hex(), format!("{}ff", text("gain")));
        assert_eq!(charts.loss.hex(), format!("{}ff", text("loss")));
    }
}

#[test]
fn every_appearance_has_values_of_its_own() {
    let all: Vec<_> = Appearance::all()
        .iter()
        .map(|appearance| BrandValues::of(*appearance))
        .collect();
    assert_ne!(all[0], all[1]);
    assert_ne!(all[1], all[2]);
    assert_eq!(all[1].charts, all[2].charts);
}
