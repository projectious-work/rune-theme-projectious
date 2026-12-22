//! Brand values in the built `Kit`, and the contrast of its pairs (TFN-011 to TFN-015, TFN-019).

mod common;

use common::{APPEARANCES, colour, contrast, feature, kit, list, string, strings};
use rune::Color;
use rune_kit::{FieldMetrics, FocusRingMetrics, KitEnv};
use rune_theme_projectious::{AppearanceChoice, BRAND_RELEASE, ThemeOptions};

/// Environments with and without sRGB blending, which must not change a brand value.
fn environments(dark: bool) -> [KitEnv; 2] {
    [true, false].map(|srgb| KitEnv::new(dark).srgb_blend(srgb))
}

#[test]
fn the_brand_release_is_the_one_of_the_source_record() {
    let record = common::toml("brand/source.toml");
    assert_eq!(BRAND_RELEASE, string(list(&record, "source")[0], "tag"));
    assert_eq!(BRAND_RELEASE, "v3.0.2");
}

#[test]
fn every_field_of_the_fixture_has_its_brand_value() {
    let fixture = feature("fixtures/brand-values.toml");
    for (name, choice) in APPEARANCES {
        for env in environments(false) {
            let kit = ThemeOptions::new().with_appearance(choice).kit(&env);
            for entry in list(&fixture, "brand") {
                for field in strings(entry, "fields") {
                    if let Some(all) = entry.get("all") {
                        let radius = match field {
                            "radius.xs" => kit.radius.xs,
                            "radius.sm" => kit.radius.sm,
                            "radius.md" => kit.radius.md,
                            "radius.lg" => kit.radius.lg,
                            "radius.xl" => kit.radius.xl,
                            _ => panic!("unknown radius {field}"),
                        };
                        assert_eq!(Some(f64::from(radius)), all["value"].as_float(), "{field}");
                    } else {
                        let expected = format!("{}ff", entry[name]["value"].as_str().unwrap());
                        assert_eq!(colour(&kit, field).hex(), expected, "{name} {field}");
                    }
                }
            }
        }
    }
}

#[test]
fn every_pair_meets_its_minimum_with_the_recorded_ratio() {
    let fixture = feature("fixtures/contrast.toml");
    for (name, choice) in APPEARANCES {
        let kit = kit(choice);
        for pair in list(&fixture, "pair") {
            let (foreground, background) = (string(pair, "foreground"), string(pair, "background"));
            let ratio = contrast(colour(&kit, foreground), colour(&kit, background));
            let place = format!("{name}: {foreground} on {background}");
            assert!(
                ratio >= pair["minimum"].as_float().unwrap(),
                "{place}: {ratio}"
            );
            assert_eq!(Some(ratio), pair["ratio"][name].as_float(), "{place}");
        }
    }
}

#[test]
fn the_focus_ring_is_two_units_wide_and_two_units_outside() {
    for (_, choice) in APPEARANCES {
        let kit = kit(choice);
        let ring = FocusRingMetrics {
            width: 2.0,
            offset: 2.0,
        };
        assert_eq!(kit.metrics.focus_ring, Some(ring));
        let field = FieldMetrics {
            focus_width: 2.0,
            focus_offset: 2.0,
            ..FieldMetrics::kit(&kit)
        };
        assert_eq!(kit.metrics.field, Some(field));
    }
}

#[test]
fn increased_contrast_is_runes_own_rule_on_the_same_kit() {
    for &choice in AppearanceChoice::all() {
        let options = ThemeOptions::new().with_appearance(choice);
        for env in environments(true) {
            let plain = options.kit(&env);
            let increased = options.kit(&env.increased_contrast(true));
            assert!(!plain.is_increased_contrast());
            // Debug shows every field.
            assert_eq!(
                format!("{increased:?}"),
                format!("{:?}", plain.increased_contrast())
            );
            assert_ne!(increased.c.text_muted, plain.c.text_muted);
        }
    }
}

#[test]
fn the_systems_accent_colour_and_text_size_change_nothing() {
    for &choice in AppearanceChoice::all() {
        let options = ThemeOptions::new().with_appearance(choice);
        let env = KitEnv::new(true);
        let other = env.accent(Color::WHITE).text_scale(2.0);
        assert_eq!(
            format!("{:?}", options.kit(&other)),
            format!("{:?}", options.kit(&env))
        );
    }
}

#[test]
fn a_kit_does_not_depend_on_the_appearance_built_before_it() {
    let options = |choice| ThemeOptions::new().with_appearance(choice);
    let env = KitEnv::new(false);
    for (_, choice) in APPEARANCES {
        let alone = format!("{:?}", options(choice).kit(&env));
        for (_, before) in APPEARANCES {
            drop(options(before).kit(&env));
            assert_eq!(format!("{:?}", options(choice).kit(&env)), alone);
        }
    }
}
