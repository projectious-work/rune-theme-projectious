//! The `Kit` under each preference, against the contract of `accessibility-preferences@v2`.

use std::collections::BTreeMap;

use rune::{Color, TextStyle};
use rune_kit::{Kit, KitEnv, LinkUnderline};
use rune_theme_projectious::{AppearanceChoice, Preferences, TextSize, ThemeOptions};
use toml::Table;

use crate::kit::{APPEARANCES, colour, fields};
use crate::spec::{self, list, text, texts};

const CHOICES: [AppearanceChoice; 3] = [
    AppearanceChoice::Light,
    AppearanceChoice::NavyDark,
    AppearanceChoice::DeepDark,
];

fn contrast_fixture() -> Table {
    spec::table("docs/specs/accessibility-preferences/v2/fixtures/contrast.toml")
}

fn options(choice: AppearanceChoice, change: impl FnOnce(&mut Preferences)) -> ThemeOptions {
    let mut preferences = Preferences::new();
    change(&mut preferences);
    ThemeOptions::new()
        .with_appearance(choice)
        .with_preferences(preferences)
}

fn kit(choice: AppearanceChoice, change: impl FnOnce(&mut Preferences)) -> Kit {
    options(choice, change).kit(&KitEnv::new(false))
}

/// The paths of the fields that differ.
fn changed(a: &Kit, b: &Kit) -> Vec<String> {
    let (a, b) = (fields(a), fields(b));
    assert_eq!(a.len(), b.len());
    let pairs = a.into_iter().zip(b);
    pairs.filter(|(a, b)| a != b).map(|(a, _)| a.0).collect()
}

fn contrast_of(a: Color, b: Color) -> f64 {
    let luminance = |colour: Color| {
        let hex = colour.hex();
        let channel = |at: usize| {
            let part = u8::from_str_radix(&hex[at..at + 2], 16).expect("two digits");
            let part = f64::from(part) / 255.0;
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126f64.mul_add(
            channel(1),
            0.7152f64.mul_add(channel(3), 0.0722 * channel(5)),
        )
    };
    let (a, b) = (luminance(a), luminance(b));
    ((a.max(b) + 0.05) / (a.min(b) + 0.05) * 100.0).floor() / 100.0
}

#[test]
fn pre_002_new_options_have_unset_preferences_and_each_builder_changes_its_own_value() {
    let new = Preferences::new();
    assert_eq!(new, Preferences::default());
    assert_eq!(ThemeOptions::new().preferences(), new);
    assert_eq!((new.high_contrast, new.text_size), (None, None));
    assert_eq!((new.reduced_motion, new.reduced_transparency), (None, None));
    assert!(!new.loose_text_spacing && !new.underlined_links);

    let mut other = new;
    other.underlined_links = true;
    let options = ThemeOptions::new()
        .with_preferences(other)
        .with_appearance(AppearanceChoice::Light);
    assert_eq!(options.preferences(), other);
    assert_eq!(
        options.with_preferences(new).appearance(),
        AppearanceChoice::Light
    );
    assert_eq!(options.window_theme().preferences(), other);
}

#[test]
fn pre_004_preferences_that_ask_for_nothing_change_nothing() {
    for choice in CHOICES {
        let usual = kit(choice, |_| {});
        let refused = kit(choice, |p| {
            p.high_contrast = Some(false);
            p.text_size = Some(TextSize::Normal);
            p.reduced_motion = Some(true);
            p.reduced_transparency = Some(false);
            p.underlined_links = true;
        });
        assert_eq!(changed(&usual, &refused), [""; 0]);
        assert!(!usual.is_increased_contrast());
    }
}

#[test]
fn pre_005_pre_006_pre_007_high_contrast_has_the_fixtures_colours_and_only_those() {
    let fixture = contrast_fixture();
    let mut colours = BTreeMap::new();
    for entry in list(&fixture["colour"]) {
        for field in texts(&entry["fields"]) {
            colours.insert(field, [text(&entry["light"]), text(&entry["dark"])]);
        }
    }
    for (index, choice) in CHOICES.into_iter().enumerate() {
        let usual = kit(choice, |_| {});
        let asked = kit(choice, |p| p.high_contrast = Some(true));
        let system = options(choice, |_| {}).kit(&KitEnv::new(false).increased_contrast(true));
        assert_eq!(changed(&asked, &system), [""; 0], "one look for both");
        assert!(asked.is_increased_contrast());
        for (field, shades) in &colours {
            let expected = format!("{}ff", shades[index.min(1)]);
            assert_eq!(colour(&asked, field).hex(), expected, "{choice:?} {field}");
        }
        for path in changed(&usual, &asked) {
            assert!(
                colours.contains_key(&path)
                    || path.starts_with("elevation.")
                    || path.starts_with("metrics."),
                "{choice:?}: {path} changed"
            );
        }

        let ring = asked.metrics.focus_ring.expect("a focus ring");
        assert_eq!((ring.width, ring.offset), (3.0, 2.0));
        let field = asked.metrics.field.expect("a field");
        assert_eq!((field.focus_width, field.focus_offset), (3.0, 2.0));
        let before = usual.metrics.field.expect("a field");
        assert_eq!(
            (field.height, field.padding_x),
            (before.height, before.padding_x)
        );

        assert_eq!(asked.elevation.raised[0].color, asked.c.border_base);
        assert_eq!(asked.elevation.button_neutral[0].color, asked.c.border_weak);
        assert_eq!(asked.elevation.raised[1], usual.elevation.raised[1]);
        let keybind = asked.metrics.keybind.expect("a shortcut");
        assert_eq!(keybind.border_color, asked.c.border_base);
    }
}

#[test]
fn pre_008_a_refusal_wins_over_the_system() {
    for choice in CHOICES {
        let options = options(choice, |p| p.high_contrast = Some(false));
        let env = KitEnv::new(false);
        let kit = options.kit(&env.increased_contrast(true));
        assert_eq!(changed(&kit, &options.kit(&env)), [""; 0]);
    }
}

#[test]
fn pre_009_every_pair_reaches_its_minimum_and_has_its_ratio() {
    let fixture = contrast_fixture();
    for (choice, name) in CHOICES.into_iter().zip(APPEARANCES) {
        let kit = kit(choice, |p| p.high_contrast = Some(true));
        for pair in list(&fixture["pair"]) {
            let (front, back) = (text(&pair["foreground"]), text(&pair["background"]));
            let ratio = contrast_of(colour(&kit, front), colour(&kit, back));
            let place = format!("{name}: {front} on {back}");
            assert!(
                Some(ratio) >= pair["minimum"].as_float(),
                "{place}: {ratio}"
            );
            if let Some(expected) = pair.get("ratio") {
                assert_eq!(Some(ratio), expected[name].as_float(), "{place}");
            }
        }
    }
}

#[test]
fn pre_010_pre_012_the_text_follows_the_preference_then_the_system() {
    for choice in CHOICES {
        let usual = kit(choice, |_| {});
        for size in TextSize::all() {
            let expected = usual.with_text_scale(size.scale());
            let own = options(choice, |p| p.text_size = Some(*size));
            for system in [1.0, 3.0] {
                let kit = own.kit(&KitEnv::new(false).text_scale(system));
                assert_eq!(changed(&kit, &expected), [""; 0], "{size:?}, {system}");
            }
        }
        for (system, size) in [
            (0.8, TextSize::Normal),
            (1.1, TextSize::Large),
            (3.0, TextSize::Double),
        ] {
            let env = KitEnv::new(false).text_scale(system);
            let kit = options(choice, |_| {}).kit(&env);
            let expected = usual.with_text_scale(size.scale());
            assert_eq!(changed(&kit, &expected), [""; 0], "{system}");
        }
        let theme = options(choice, |p| p.text_size = Some(TextSize::Double)).kit_theme();
        let kit = theme
            .with_text_scale(1.3)
            .kit(&KitEnv::new(false).text_scale(1.5));
        assert_eq!(kit.ty.ui.size, usual.ty.ui.size * 1.3);
    }
}

fn styles(kit: &Kit) -> [TextStyle; 12] {
    let ty = &kit.ty;
    [
        ty.ui,
        ty.ui_medium,
        ty.ui_compact,
        ty.small,
        ty.small_medium,
        ty.body,
        ty.body_medium,
        ty.text_small,
        ty.text_small_medium,
        ty.text_xsmall,
        ty.text_xsmall_medium,
        ty.mono,
    ]
}

#[test]
fn pre_013_loose_text_has_the_brands_letter_and_line_spacing() {
    for contrast in [None, Some(true)] {
        let usual = kit(AppearanceChoice::Light, |p| p.high_contrast = contrast);
        let loose = kit(AppearanceChoice::Light, |p| {
            p.high_contrast = contrast;
            p.loose_text_spacing = true;
        });
        let area = |kit: &Kit| kit.metrics.text_area.expect("a text area").style;
        let before = styles(&usual).into_iter().chain([area(&usual)]);
        for (before, after) in before.zip(styles(&loose).into_iter().chain([area(&loose)])) {
            assert_eq!(after.size, before.size);
            assert_eq!(after.tracking, before.size * 0.12);
            assert_eq!(after.line_height, before.line_height.max(before.size * 1.5));
        }
        let label = |kit: &Kit| kit.metrics.keybind.expect("a shortcut").label;
        assert_eq!(label(&loose).tracking, loose.ty.small_medium.tracking);
        assert_eq!(label(&loose).line_height, label(&usual).line_height);
        assert!(loose.metrics.dialog.expect("a dialog").title.is_none());
        for path in changed(&usual, &loose) {
            let text = ["metrics.text_area", "metrics.keybind"].contains(&path.as_str());
            assert!(text || path.starts_with("ty."), "{path} changed");
        }
    }
}

#[test]
fn pre_015_links_are_underlined_by_preference_and_with_high_contrast() {
    for (underlined, contrast, expected) in [
        (false, false, LinkUnderline::Hover),
        (true, false, LinkUnderline::Always),
        (false, true, LinkUnderline::Always),
        (true, true, LinkUnderline::Always),
    ] {
        let mut preferences = Preferences::new();
        preferences.underlined_links = underlined;
        let kit = kit(AppearanceChoice::Light, |p| {
            p.high_contrast = Some(contrast)
        });
        assert_eq!(preferences.link_underline(&kit), expected);
    }
}

#[test]
fn pre_017_pre_018_only_the_backdrop_changes_with_less_transparency() {
    for choice in CHOICES {
        let usual = kit(choice, |_| {});
        let opaque = kit(choice, |p| p.reduced_transparency = Some(true));
        assert_eq!(changed(&usual, &opaque), ["c.scrim"]);
        assert!(
            opaque.c.scrim.hex().starts_with("#142438"),
            "{}",
            opaque.c.scrim.hex()
        );
        assert_eq!(opaque.c.scrim.a, 0.94);
    }
}

#[test]
fn pre_003_the_preferences_work_together() {
    for choice in CHOICES {
        for bits in 0..16_u8 {
            let on = |bit: u8| bits & bit != 0;
            let all = kit(choice, |p| {
                p.high_contrast = Some(on(1));
                p.text_size = on(2).then_some(TextSize::Double);
                p.loose_text_spacing = on(4);
                p.reduced_transparency = Some(on(8));
            });
            let contrast = kit(choice, |p| p.high_contrast = Some(on(1)));
            let scrim = kit(choice, |p| p.reduced_transparency = Some(on(8)));
            let text = kit(choice, |p| {
                p.text_size = on(2).then_some(TextSize::Double);
                p.loose_text_spacing = on(4);
            });
            assert_eq!(all.c.scrim, scrim.c.scrim);
            assert_eq!(styles(&all), styles(&text));
            for path in changed(&all, &contrast) {
                let expected =
                    path == "c.scrim" || path.starts_with("ty.") || path.starts_with("metrics.");
                assert!(expected, "{choice:?} {bits}: {path}");
            }
            assert_eq!(all.metrics.focus_ring, contrast.metrics.focus_ring);
        }
    }
}
