//! What several test files need: the specification's data and the `Kit` of each appearance.

#![allow(
    dead_code,
    clippy::allow_attributes,
    clippy::expect_used,
    reason = "each test file uses a part of this module, and a helper that fails is a failed test"
)]

pub mod base_components;
pub mod calm_look;

use std::fs;
use std::path::Path;

use rune::Color;
use rune_kit::{Kit, KitEnv, StateColors};
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};
use toml::{Table, Value};

/// The names that the specification files give the appearances, with a choice for each.
pub const APPEARANCES: [(&str, AppearanceChoice); 3] = [
    ("light", AppearanceChoice::Light),
    ("navy", AppearanceChoice::NavyDark),
    ("deep", AppearanceChoice::DeepDark),
];

pub fn text(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

pub fn toml(file: &str) -> Table {
    text(file)
        .parse()
        .unwrap_or_else(|error| panic!("{file}: {error}"))
}

/// A file of `theme-foundation` with the changes that `base-components@v1` and `calm-look@v2` make to it.
pub fn feature(file: &str) -> Table {
    let mut table = toml(&format!("docs/specs/theme-foundation/v9/{file}"));
    base_components::apply(file, &mut table, toml);
    calm_look::apply(file, &mut table, toml);
    table
}

/// The tables of a list such as `[[pair]]`.
pub fn list<'a>(table: &'a Table, name: &str) -> Vec<&'a Table> {
    let entries = table.get(name).and_then(Value::as_array);
    entries
        .unwrap_or_else(|| panic!("no list {name}"))
        .iter()
        .map(|entry| entry.as_table().expect("a table"))
        .collect()
}

pub fn string<'a>(table: &'a Table, key: &str) -> &'a str {
    table
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("no text {key} in {table:?}"))
}

pub fn strings<'a>(table: &'a Table, key: &str) -> Vec<&'a str> {
    let entries = table.get(key).and_then(Value::as_array);
    entries
        .unwrap_or_else(|| panic!("no list {key} in {table:?}"))
        .iter()
        .map(|entry| entry.as_str().expect("a text"))
        .collect()
}

/// The `Kit` in an environment that asks for nothing special.
pub fn kit(choice: AppearanceChoice) -> Kit {
    ThemeOptions::new()
        .with_appearance(choice)
        .kit(&KitEnv::new(false))
}

/// The colour at a path of the fixtures, such as `c.success.fg`.
pub fn colour(kit: &Kit, path: &str) -> Color {
    let c = &kit.c;
    let state = |state: &StateColors, part: &str| match part {
        "bg" => state.bg,
        "fg" => state.fg,
        "icon" => state.icon,
        _ => panic!("unknown colour {path}"),
    };
    match path.split('.').collect::<Vec<_>>().as_slice() {
        ["c", "success", part] => state(&c.success, part),
        ["c", "warning", part] => state(&c.warning, part),
        ["c", "danger", part] => state(&c.danger, part),
        ["c", "info", part] => state(&c.info, part),
        ["roles", "link"] => kit.roles.link.expect("the theme gives links a colour"),
        ["c", name] => match *name {
            "page" => c.page,
            "bg_base" => c.bg_base,
            "bg_deep" => c.bg_deep,
            "layer_01" => c.layer_01,
            "surface_raised" => c.surface_raised,
            "surface_raised_base" => c.surface_raised_base,
            "bg_contrast" => c.bg_contrast,
            "bg_icon_button_contrast" => c.bg_icon_button_contrast,
            "bg_accent" => c.bg_accent,
            "submit_fg" => c.submit_fg,
            "submit_icon" => c.submit_icon,
            "submit_hover" => c.submit_hover,
            "text_base" => c.text_base,
            "text_strong" => c.text_strong,
            "text_muted" => c.text_muted,
            "text_weak" => c.text_weak,
            "text_faint" => c.text_faint,
            "text_contrast" => c.text_contrast,
            "text_accent" => c.text_accent,
            "icon_base" => c.icon_base,
            "icon_muted" => c.icon_muted,
            "icon_faint" => c.icon_faint,
            "icon_weaker" => c.icon_weaker,
            "icon_accent" => c.icon_accent,
            "border_base" => c.border_base,
            "border_weak" => c.border_weak,
            "border_focus" => c.border_focus,
            "std_text" => c.std_text,
            "std_icon" => c.std_icon,
            "std_icon_strong" => c.std_icon_strong,
            "std_border" => c.std_border,
            "surface_weak" => c.surface_weak,
            "bg_button_neutral" => c.bg_button_neutral,
            "bg_inverse" => c.bg_inverse,
            "surface_float" => c.surface_float,
            "border_muted" => c.border_muted,
            "border_disabled" => c.border_disabled,
            "border_active" => c.border_active,
            "text_inverse" => c.text_inverse,
            "text_invert_strong" => c.text_invert_strong,
            "icon_contrast" => c.icon_contrast,
            "icon_inverse" => c.icon_inverse,
            "std_icon_invert" => c.std_icon_invert,
            "border_strong" => c.border_strong,
            "border_hover" => c.border_hover,
            "layer_02" => c.layer_02,
            "layer_03" => c.layer_03,
            "layer_04" => c.layer_04,
            "surface_base" => c.surface_base,
            "surface_disabled" => c.surface_disabled,
            "surface_raised_hover" => c.surface_raised_hover,
            "knob" => c.knob,
            "knob_on" => c.knob_on,
            _ => panic!("unknown colour {path}"),
        },
        _ => panic!("unknown colour {path}"),
    }
}

/// The WCAG 2.2 contrast ratio of two opaque colours, rounded down to two decimals.
pub fn contrast(foreground: Color, background: Color) -> f64 {
    let (a, b) = (luminance(foreground), luminance(background));
    let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
    (ratio * 100.0).floor() / 100.0
}

/// WCAG relative luminance from the 8-bit colour that is shown.
fn luminance(colour: Color) -> f64 {
    let hex = colour.hex();
    assert!(hex.ends_with("ff"), "{hex} is opaque");
    let channel = |start: usize| {
        let byte = u8::from_str_radix(&hex[start..start + 2], 16).expect("two digits");
        let value = f64::from(byte) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}
