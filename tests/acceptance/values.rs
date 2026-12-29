//! TFN-010 to TFN-015: the values of the built `Kit`.

use rune::{Color, HourCycle};
use rune_kit::{FieldMetrics, FocusRingMetrics, Kit, KitEnv, PaletteFocus, PaletteSeed};
use rune_theme_projectious::{Appearance, AppearanceChoice, ThemeOptions};

use crate::kit::{Brand, assert_brand_values, brand_values, fields};
use crate::spec::{self, list, text};

/// Every choice with both system settings, and the index of the appearance it resolves to.
fn cases() -> Vec<(ThemeOptions, bool, usize)> {
    let mut cases = Vec::new();
    for choice in AppearanceChoice::all() {
        for dark in [false, true] {
            let appearance = choice.resolve(dark);
            let index = Appearance::all()
                .iter()
                .position(|other| *other == appearance)
                .expect("all() has every appearance");
            cases.push((ThemeOptions::new().with_appearance(*choice), dark, index));
        }
    }
    assert_eq!(cases.len(), 8, "four choices, two system settings");
    cases
}

/// Environments that differ in everything but `dark` and `increased_contrast`.
fn environments(dark: bool) -> Vec<KitEnv> {
    let plain = KitEnv::new(dark);
    let green = Color::srgb_u8(0, 200, 0);
    let mut environments = Vec::new();
    for srgb_blend in [true, false] {
        for env in [
            plain,
            plain.accent(green),
            plain.text_scale(2.0),
            plain.touch_controls(true).hour_cycle(HourCycle::H12),
        ] {
            environments.push(env.srgb_blend(srgb_blend));
        }
    }
    environments
}

/// Every field of the `Kit` as text, without the group of the given name.
fn fields_without(kit: &Kit, left_out: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let mut fields = fields(kit);
    fields.retain(|(path, _)| !left_out(path));
    fields
}

fn palette(kit: &Kit) -> Vec<(String, String)> {
    let palette = fields_without(kit, |path| !path.starts_with("c."));
    assert!(palette.len() > 50, "the Debug output shows the palette");
    palette
}

/// The values that both `kit` and `kit_theme` guarantee: TFN-010 names those of TFN-014 and
/// TFN-015.
#[track_caller]
fn assert_theme_values(kit: &Kit, appearance: usize, context: &str) {
    assert_brand_values(kit, appearance, context);
    assert_eq!(
        kit.metrics.focus_ring,
        Some(FocusRingMetrics {
            width: 2.0,
            offset: 2.0
        }),
        "{context}"
    );
    assert_eq!(
        kit.metrics.field,
        Some(FieldMetrics {
            height: 32.0,
            large_height: 40.0,
            focus_width: 2.0,
            focus_offset: 2.0,
            // SPA-001.
            padding_x: 12.0,
            ..FieldMetrics::kit(kit)
        }),
        "{context}"
    );
}

#[test]
fn tfn_010_tfn_014_tfn_015_f1_4_kit_has_the_values_of_the_resolved_appearance() {
    for (options, dark, appearance) in cases() {
        for env in environments(dark) {
            let kit = options.kit(&env);
            let context = format!("{options:?}, {env:?}");
            assert_theme_values(&kit, appearance, &context);
            assert_eq!(
                kit.dark,
                Appearance::all()[appearance].is_dark(),
                "{context}"
            );
            assert!(!kit.is_increased_contrast(), "{context}");
        }
    }
}

#[test]
fn tfn_010_kit_theme_builds_the_same_values_as_kit() {
    for (options, dark, appearance) in cases() {
        let theme = options.kit_theme();
        for env in environments(dark) {
            let kit = theme.kit(&env);
            let context = format!("{options:?}, {env:?}");
            assert_theme_values(&kit, appearance, &context);
            assert_eq!(
                kit.dark,
                Appearance::all()[appearance].is_dark(),
                "{context}"
            );
        }
    }
}

#[test]
fn tfn_011_every_other_value_is_runes_own_derivation() {
    let brand = brand_values();
    let distances = spec::table("docs/specs/component-spacing/v1/interfaces.toml"); // SPA-001
    let distances = list(&distances["distance"]);
    let is_assigned = |path: &str| {
        brand.iter().any(|value| value.path == path)
            || ["elevation.", "motion.", "ty.", "glyph."] // glyph: ICO-010
                .iter()
                .any(|group| path.starts_with(group))
            || distances.iter().any(|field| text(&field["group"]) == path)
            || [
                "ring",
                "metrics.button",
                "metrics.icon_button",
                "metrics.checkbox",
                "metrics.focus_ring",
                "metrics.field",
                "metrics.hour_cycle",
                "metrics.touch_controls",
            ]
            .contains(&path)
    };
    for (options, dark, appearance) in cases() {
        let seed = |path: &str| {
            let value = brand.iter().find(|value| value.path == path);
            match &value.expect("the fixture has the seed").values[appearance] {
                Brand::Colour(hex) => rune::color::hex(hex).expect("a colour"),
                Brand::Radius(_) => panic!("{path} is a colour"),
            }
        };
        let theme = options.kit_theme();
        for srgb_blend in [true, false] {
            // Rune builds the Kit of a KitTheme in the blend mode of the environment.
            let expected = rune::theme::with_blend(srgb_blend, || {
                Kit::from_palette_focus(
                    PaletteSeed {
                        bg: seed("c.page"),
                        fg: seed("c.text_base"),
                        accent: seed("c.icon_accent"),
                    },
                    PaletteFocus::Custom(seed("c.border_focus")),
                )
            });
            let env = KitEnv::new(dark).srgb_blend(srgb_blend);
            assert_eq!(
                fields_without(&theme.kit(&env), is_assigned),
                fields_without(&expected, is_assigned),
                "{options:?}, {env:?}"
            );
        }
    }
}

#[test]
fn tfn_012_f3_2_increased_contrast_is_runes_own_result() {
    for (options, dark, _) in cases() {
        let theme = options.kit_theme();
        for env in environments(dark) {
            let context = format!("{options:?}, {env:?}");
            let increased = env.increased_contrast(true);

            let normal = options.kit(&env);
            let expected = normal.increased_contrast();
            let actual = options.kit(&increased);
            assert_eq!(palette(&actual), palette(&expected), "{context}");
            assert!(actual.is_increased_contrast(), "{context}");
            assert_ne!(palette(&actual), palette(&normal), "{context}");

            let expected = theme.kit(&env).increased_contrast();
            let actual = theme.kit(&increased);
            assert_eq!(palette(&actual), palette(&expected), "{context}");
            assert!(actual.is_increased_contrast(), "{context}");
            assert!(!theme.kit(&env).is_increased_contrast(), "{context}");
        }
    }
}

#[test]
fn tfn_013_f3_3_the_system_accent_and_text_size_change_nothing() {
    for (options, dark, _) in cases() {
        for increased in [false, true] {
            let env = KitEnv::new(dark).increased_contrast(increased);
            let expected = fields(&options.kit(&env));
            let theme = options.kit_theme();
            let expected_theme = fields(&theme.kit(&env));
            for other in [
                env.accent(Color::srgb_u8(0, 200, 0)),
                env.accent(Color::srgb_u8(200, 0, 200)).text_scale(1.5),
                env.text_scale(3.0),
            ] {
                assert_eq!(
                    fields(&options.kit(&other)),
                    expected,
                    "{options:?}, {other:?}"
                );
                assert_eq!(
                    fields(&theme.kit(&other)),
                    expected_theme,
                    "{options:?}, {other:?}"
                );
            }
        }
    }
}

#[test]
fn tfn_013_an_application_can_still_scale_the_text() {
    let env = KitEnv::new(false);
    let theme = ThemeOptions::new().kit_theme();
    let normal = theme.kit(&env);
    let scaled = theme.with_text_scale(1.5).kit(&env);
    assert_eq!(palette(&scaled), palette(&normal));
    assert_eq!(
        format!("{:?}", scaled.ty),
        format!("{:?}", normal.with_text_scale(1.5).ty)
    );
    assert_ne!(format!("{:?}", scaled.ty), format!("{:?}", normal.ty));
}
