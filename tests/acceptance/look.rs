//! TFN-015, TFN-032 and TFN-033: control sizes, shadows, motion, the checkbox, type and fonts.

use std::fs;

use rune::{Anim, Color, Curve, Easing, Family, Shadow, Spring, TextStyle};
use rune_kit::{
    ButtonMetrics, BySize, CheckboxColors, IconButtonMetrics, Kit, KitEnv, Motion, Radius,
};
use rune_theme_projectious::{AppearanceChoice, FAMILIES, FONTS, ThemeOptions};
use toml::Value;

use crate::kit::colour;
use crate::spec::{self, list, text};

/// The `Kit` of every appearance, from both functions, without and with increased contrast.
fn kits() -> Vec<(String, Kit)> {
    let mut kits = Vec::new();
    for choice in [
        AppearanceChoice::Light,
        AppearanceChoice::NavyDark,
        AppearanceChoice::DeepDark,
    ] {
        for increased in [false, true] {
            let options = ThemeOptions::new().with_appearance(choice);
            let env = KitEnv::new(false).increased_contrast(increased);
            let context = format!("{choice:?}, increased contrast {increased}");
            kits.push((format!("kit, {context}"), options.kit(&env)));
            kits.push((
                format!("kit_theme, {context}"),
                Kit::clone(&options.kit_theme().kit(&env)),
            ));
        }
    }
    kits
}

/// A number of the specification as Rune holds it.
#[expect(clippy::cast_possible_truncation, reason = "Rune's measures are f32")]
fn number(value: &Value) -> f32 {
    value.as_float().expect("a number") as f32
}

/// The entry of a `[[measure]]`.
fn entry(name: &str) -> Value {
    let fixture = spec::table("docs/specs/theme-foundation/v8/fixtures/brand-values.toml");
    let entry = list(&fixture["measure"])
        .iter()
        .find(|entry| text(&entry["name"]) == name);
    entry.unwrap_or_else(|| panic!("no measure {name}")).clone()
}

/// The key of the fixture for the appearance that a context of [`kits`] names.
fn appearance(context: &str) -> &'static str {
    let keys = [
        ("Light", "light"),
        ("NavyDark", "navy"),
        ("DeepDark", "deep"),
    ];
    let key = keys.into_iter().find(|(name, _)| context.contains(name));
    key.expect("an appearance").1
}

/// The numbers in the text of a `value`, in order.
fn numbers(entry: &Value) -> Vec<f32> {
    text(&entry["value"])
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().expect("a number"))
        .collect()
}

/// The numbers of a `[[measure]]` that is the same in every appearance.
fn measure(name: &str) -> Vec<f32> {
    numbers(&entry(name))
}

#[test]
fn tfn_015_buttons_have_the_specified_sizes() {
    let metrics = spec::interfaces()["metrics"].clone();
    let radius = |radii: &Radius, entry: &Value| match text(&entry["radius"]) {
        "sm" => radii.sm,
        "md" => radii.md,
        other => panic!("unknown radius {other}"),
    };
    for (context, kit) in kits() {
        let button = |size: &str| {
            let entry = &metrics["button"][size];
            ButtonMetrics {
                height: number(&entry["height"]),
                padding_x: number(&entry["padding_x"]),
                radius: radius(&kit.radius, entry),
                icon: number(&entry["icon"]),
            }
        };
        let expected = BySize {
            mini: button("mini"),
            small: button("small"),
            regular: button("regular"),
            large: button("large"),
            extra_large: button("extra_large"),
        };
        assert_eq!(kit.metrics.button, Some(expected), "{context}");

        let icon_button = |size: &str| {
            let entry = &metrics["icon_button"][size];
            IconButtonMetrics {
                size: number(&entry["size"]),
                radius: radius(&kit.radius, entry),
                icon: number(&entry["icon"]),
            }
        };
        let expected = BySize {
            mini: icon_button("mini"),
            small: icon_button("small"),
            regular: icon_button("regular"),
            large: icon_button("large"),
            extra_large: icon_button("extra_large"),
        };
        assert_eq!(kit.metrics.icon_button, Some(expected), "{context}");
    }
}

#[test]
fn tfn_032_f3_5_every_shadow_list_has_the_specified_drop_and_edge() {
    let lists = spec::interfaces()["elevation"].clone();
    for (context, kit) in kits() {
        let e = &kit.elevation;
        let actual: [(&str, &[Shadow]); 11] = [
            ("raised", &e.raised),
            ("floating", &e.floating),
            ("md", &e.md),
            ("overlay", &e.overlay),
            ("button_neutral", &e.button_neutral),
            ("input", e.input()),
            ("elements", &e.elements),
            ("knob", &e.knob),
            ("button_contrast", &e.button_contrast),
            ("switch_off", &e.switch_off),
            ("switch_on", &e.switch_on),
        ];
        assert_eq!(lists.as_table().expect("a table").len(), actual.len());
        for (name, shadows) in actual {
            let mut expected = Vec::new();
            if let Some(edge) = lists[name].get("edge") {
                expected.push(Shadow {
                    spread: 1.0,
                    color: colour(&kit, &format!("c.{}", text(edge))),
                    ..Shadow::default()
                });
            }
            if let Some(drop) = lists[name].get("drop") {
                // `0 <y>px <blur>px rgba(0,0,0,<alpha>)`
                let [_, y, blur, _, _, _, alpha] =
                    numbers(&entry(text(drop))[appearance(&context)])[..]
                else {
                    panic!("{name}: not a shadow");
                };
                expected.push(Shadow {
                    y,
                    blur,
                    color: Color::BLACK.alpha(alpha),
                    ..Shadow::default()
                });
            }
            assert_eq!(
                format!("{shadows:?}"),
                format!("{expected:?}"),
                "{name}, {context}"
            );
        }
        assert!(kit.ring.is_none(), "{context}");
    }
}

#[test]
fn tfn_032_motion_has_the_brands_durations_and_curve() {
    let names = spec::interfaces()["motion"].clone();
    let seconds = |field: &str| measure(text(&names[field]))[0] / 1000.0;
    let [x1, y1, x2, y2] = measure("EASE_OUT")[..] else {
        panic!("not a curve");
    };
    let ease = |field: &str| {
        let anim = Anim::new(Curve::tween(seconds(field), Easing::cubic(x1, y1, x2, y2)));
        (anim, anim)
    };
    let spring = |field: &str| Spring {
        duration: seconds(field),
        bounce: 0.0,
    };
    let (hover, press) = (ease("hover"), ease("press"));
    let expected = Motion {
        control: spring("control"),
        overlay: spring("overlay"),
        disclosure: spring("disclosure"),
        ..Motion::default()
    }
    .hover_motion(hover.0, hover.1)
    .press_motion(press.0, press.1);
    for (context, kit) in kits() {
        assert_eq!(
            format!("{:?}", kit.motion),
            format!("{expected:?}"),
            "{context}"
        );
    }
}

#[test]
fn tfn_032_f3_5_a_checked_checkbox_is_filled_with_the_accent() {
    for (context, kit) in kits() {
        let expected = CheckboxColors {
            fill: kit.c.bg_accent,
            border: kit.c.bg_accent,
            mark: kit.c.submit_icon,
            ..CheckboxColors::kit(&kit)
        };
        assert_eq!(
            format!("{:?}", kit.metrics.checkbox),
            format!("{:?}", Some(expected)),
            "{context}"
        );
    }
}

#[test]
fn tfn_033_f3_6_every_text_style_has_the_specified_values() {
    let styles = spec::interfaces()["type"].clone();
    for (context, kit) in kits() {
        let ty = &kit.ty;
        let actual = [
            ("ui", ty.ui),
            ("ui_compact", ty.ui_compact),
            ("ui_medium", ty.ui_medium),
            ("small", ty.small),
            ("small_medium", ty.small_medium),
            ("body", ty.body),
            ("body_medium", ty.body_medium),
            ("text_small", ty.text_small),
            ("text_small_medium", ty.text_small_medium),
            ("text_xsmall", ty.text_xsmall),
            ("text_xsmall_medium", ty.text_xsmall_medium),
            ("mono", ty.mono),
        ];
        assert_eq!(styles.as_table().expect("a table").len(), actual.len());
        for (name, style) in actual {
            let entry = &styles[name];
            let family = match entry.get("family").map(text) {
                None => Family::Sans,
                Some("mono slot") => Family::Mono,
                Some("Plus Jakarta Sans") => Family::Named("Plus Jakarta Sans"),
                Some(other) => panic!("unknown family {other}"),
            };
            let expected = TextStyle {
                family,
                ..TextStyle::new(number(&entry["size"]), number(&entry["weight"]))
                    .lh(number(&entry["line_height"]))
            };
            assert_eq!(
                format!("{style:?}"),
                format!("{expected:?}"),
                "{name}, {context}"
            );
        }
    }
}

#[test]
fn tfn_033_the_fonts_are_the_snapshots_files_in_the_specified_order() {
    let interfaces = spec::interfaces();
    let files: Vec<Vec<u8>> = list(&interfaces["snapshot"]["file"])
        .iter()
        .map(|file| text(&file["name"]))
        .filter(|name| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "woff2")
        })
        .map(|name| fs::read(spec::repository().join("brand").join(name)).expect("a font"))
        .collect();
    assert_eq!(files.len(), 3);
    assert!(FONTS.iter().eq(files.iter()), "FONTS differ from brand/");

    let families = list(&interfaces["item"])
        .iter()
        .find(|item| text(&item["path"]) == "FAMILIES")
        .expect("the item FAMILIES");
    assert_eq!(spec::texts(&families["value"]), [FAMILIES.0, FAMILIES.1]);
}
