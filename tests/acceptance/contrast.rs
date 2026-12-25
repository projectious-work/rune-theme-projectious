//! TFN-019 and TFN-020: contrast pairs and deviations, computed from the built `Kit`.

use rune_kit::{Kit, KitEnv};
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};
use toml::Value;

use crate::kit::{APPEARANCES, colour};
use crate::spec::{self, list, text};

/// The Kits of Light, Navy Dark and Deep Dark, in the order of `APPEARANCES`.
pub fn kits() -> [Kit; 3] {
    [
        AppearanceChoice::Light,
        AppearanceChoice::NavyDark,
        AppearanceChoice::DeepDark,
    ]
    .map(|choice| {
        ThemeOptions::new()
            .with_appearance(choice)
            .kit(&KitEnv::new(choice != AppearanceChoice::Light))
    })
}

pub fn fixture() -> toml::Table {
    spec::table("docs/specs/theme-foundation/v4/fixtures/contrast.toml")
}

/// WCAG 2.2 relative luminance of an opaque colour.
fn luminance(kit: &Kit, path: &str) -> f64 {
    let hex = colour(kit, path).hex();
    let channel = |start: usize| {
        let value = u8::from_str_radix(&hex[start..start + 2], 16).expect("two hex digits");
        let value = f64::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    assert_eq!(&hex[7..], "ff", "{path} is opaque");
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

/// WCAG 2.2 contrast ratio.
fn contrast(kit: &Kit, foreground: &str, background: &str) -> f64 {
    let (a, b) = (luminance(kit, foreground), luminance(kit, background));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Hundredths of a ratio, rounded down.
fn hundredths(ratio: f64) -> f64 {
    (ratio * 100.0).floor()
}

/// Asserts that `ratio` records what the Kits show, for all three appearances.
#[track_caller]
pub fn assert_ratios(kits: &[Kit; 3], foreground: &str, background: &str, ratio: &Value) {
    for (kit, name) in kits.iter().zip(APPEARANCES) {
        let actual = hundredths(contrast(kit, foreground, background));
        let recorded = ratio[name].as_float().expect("a ratio");
        assert!(
            (actual - recorded * 100.0).abs() < 1e-6,
            "{foreground} on {background}, {name}: {recorded} recorded, {} computed",
            actual / 100.0
        );
    }
}

#[test]
fn tfn_019_f3_1_every_pair_meets_its_minimum_and_has_its_ratio() {
    let kits = kits();
    let fixture = fixture();
    for pair in list(&fixture["pair"]) {
        let (foreground, background) = (text(&pair["foreground"]), text(&pair["background"]));
        let minimum = pair["minimum"].as_float().expect("a minimum");
        for (kit, name) in kits.iter().zip(APPEARANCES) {
            let ratio = contrast(kit, foreground, background);
            assert!(
                ratio >= minimum,
                "{foreground} on {background}, {name}: {ratio}"
            );
        }
        assert_ratios(&kits, foreground, background, &pair["ratio"]);
    }
}

#[test]
fn tfn_020_known_deviations_are_below_the_minimum_only_where_listed() {
    let kits = kits();
    let fixture = fixture();
    for deviation in list(&fixture["deviation"]) {
        let (target, against) = (text(&deviation["target"]), text(&deviation["against"]));
        let minimum = deviation["minimum"].as_float().expect("a minimum");
        let listed = spec::texts(&deviation["appearances"]);
        assert_ratios(&kits, target, against, &deviation["ratio"]);
        for (kit, name) in kits.iter().zip(APPEARANCES) {
            let below = contrast(kit, target, against) < minimum;
            let is_listed = listed.iter().any(|other| other == name);
            assert_eq!(below, is_listed, "{target} on {against}, {name}");
        }
    }
}
