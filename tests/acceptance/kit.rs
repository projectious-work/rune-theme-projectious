//! Reads a built `Kit`: single values by their field path, and every field from its `Debug` output.

use rune::Color;
use rune_kit::Kit;

use crate::spec::{self, list, text};

/// The names of the appearances in the contract's files, in the order of TFN-005.
pub const APPEARANCES: [&str; 3] = ["light", "navy", "deep"];

macro_rules! by_path {
    ($path:expr, $kit:expr, [$($field:ident)*], [$($state:ident . $part:ident)*]) => {
        match $path {
            $(concat!("c.", stringify!($field)) => $kit.c.$field,)*
            $(concat!("c.", stringify!($state), ".", stringify!($part)) => $kit.c.$state.$part,)*
            other => panic!("the test does not know the colour {other}"),
        }
    };
}

/// The colour at a field path such as `c.warning.bg`.
#[rustfmt::skip]
pub fn colour(kit: &Kit, path: &str) -> Color {
    if path == "roles.link" {
        return kit.roles.link.expect("the theme gives links a colour");
    }
    by_path!(path, kit, [
        page bg_base bg_deep layer_01 surface_raised surface_raised_base
        text_base text_strong text_muted text_weak text_faint text_accent text_contrast
        icon_base icon_muted icon_faint icon_weaker icon_accent
        std_text std_icon std_icon_strong std_border border_base border_weak border_focus
        bg_contrast bg_icon_button_contrast bg_accent submit_fg submit_icon submit_hover
        surface_weak bg_button_neutral bg_inverse surface_float border_muted border_disabled
        border_active text_inverse text_invert_strong icon_contrast icon_inverse std_icon_invert
        border_strong border_hover scrim layer_02 layer_03 layer_04 surface_base surface_disabled
        surface_raised_hover knob knob_on
    ], [
        success.bg success.fg success.icon success.border warning.bg warning.fg warning.icon warning.border
        danger.bg danger.fg danger.icon danger.border info.bg info.fg info.icon info.border
    ])
}

/// The corner radius at a field path such as `radius.md`.
pub fn radius(kit: &Kit, path: &str) -> f32 {
    match path {
        "radius.xs" => kit.radius.xs,
        "radius.sm" => kit.radius.sm,
        "radius.md" => kit.radius.md,
        "radius.lg" => kit.radius.lg,
        "radius.xl" => kit.radius.xl,
        other => panic!("the test does not know the radius {other}"),
    }
}

/// What `fixtures/brand-values.toml` expects of one field.
#[derive(Clone, Debug)]
pub struct Expected {
    pub path: String,
    /// The entry holds one value for all appearances.
    pub shared: bool,
    /// For light, navy and deep.
    pub sources: [String; 3],
    pub values: [Brand; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Brand {
    /// `#rrggbb`
    Colour(String),
    Radius(f32),
}

pub fn brand_values() -> Vec<Expected> {
    let fixture = spec::foundation("fixtures/brand-values.toml");
    let mut all = Vec::new();
    for entry in list(&fixture["brand"]) {
        let shared = entry.get("all").is_some();
        let of = |appearance: &str| &entry[if shared { "all" } else { appearance }];
        let value = |appearance: &str| match of(appearance)["value"].as_float() {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "TFN-014 compares radii as f32"
            )]
            Some(number) => Brand::Radius(number as f32),
            None => Brand::Colour(text(&of(appearance)["value"]).to_owned()),
        };
        for field in spec::texts(&entry["fields"]) {
            all.push(Expected {
                path: field,
                shared,
                sources: APPEARANCES.map(|name| text(&of(name)["source"]).to_owned()),
                values: APPEARANCES.map(value),
            });
        }
    }
    all
}

/// Asserts every value of the fixture for the appearance with this index in `APPEARANCES`.
#[track_caller]
pub fn assert_brand_values(kit: &Kit, appearance: usize, context: &str) {
    for expected in brand_values() {
        let path = &expected.path;
        let name = APPEARANCES[appearance];
        match &expected.values[appearance] {
            Brand::Colour(hex) => {
                let actual = colour(kit, path).hex();
                assert_eq!(actual, format!("{hex}ff"), "{path}, {name}, {context}");
            }
            Brand::Radius(value) => {
                let actual = radius(kit, path);
                assert!(actual == *value, "{path}, {name}, {context}: {actual}");
            }
        }
    }
}

/// The groups that the coverage list opens one level (`[coverage] paths`), and the colour groups
/// that it opens one level more.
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
const STATES: [&str; 4] = ["c.success", "c.warning", "c.danger", "c.info"];

/// Every field path of a `Kit` with the text of its value, in the order of the `Debug` output.
pub fn fields(kit: &Kit) -> Vec<(String, String)> {
    let mut all = Vec::new();
    for (name, value) in members(&format!("{kit:?}")) {
        if !GROUPS.contains(&name.as_str()) {
            all.push((name, value));
            continue;
        }
        for (member, value) in members(&value) {
            let path = format!("{name}.{member}");
            if STATES.contains(&path.as_str()) {
                let parts = members(&value).into_iter();
                all.extend(parts.map(|(part, value)| (format!("{path}.{part}"), value)));
            } else {
                all.push((path, value));
            }
        }
    }
    all
}

/// The fields of `Name { field: value, … }` as `Debug` prints them.
fn members(debug: &str) -> Vec<(String, String)> {
    let (_, body) = debug
        .split_once('{')
        .unwrap_or_else(|| panic!("not the Debug output of a struct: {debug}"));
    let body = body.trim_end().strip_suffix('}').expect("a closing brace");
    split_top_level(body)
        .into_iter()
        .map(|member| {
            let (name, value) = member.split_once(':').expect("field: value");
            (name.trim().to_owned(), value.trim().to_owned())
        })
        .collect()
}

/// Splits at commas that are outside brackets and texts.
fn split_top_level(body: &str) -> Vec<&str> {
    let (mut depth, mut start, mut in_text, mut escaped) = (0_u32, 0, false, false);
    let mut parts = Vec::new();
    for (index, character) in body.char_indices() {
        if in_text {
            match character {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_text = false,
                _ => {}
            }
            continue;
        }
        match character {
            '"' => in_text = true,
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&body[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    parts.retain(|part| !part.trim().is_empty());
    parts
}
