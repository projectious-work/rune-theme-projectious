//! Writes the brand values as Rust source, formatted as rustfmt formats it.

use super::source::Source;
use super::supplement::Supplement;

/// The checked value of one token.
#[derive(Debug)]
pub(crate) enum Value {
    /// Six lower-case digits for Light, Navy Dark and Deep Dark, with their source paths.
    Colours([(&'static str, String); 3]),
    /// A radius in Rune units with its source path.
    Radius(&'static str, f64),
}

/// The complete text of `src/brand.rs`.
pub(crate) fn brand_rs(
    source: &Source,
    tokens: &[(&'static str, Value)],
    supplement: &Supplement,
) -> String {
    let Source {
        tag,
        commit,
        sha256: [yaml, json],
    } = source;
    let mut text = format!(
        "//! Generated from the brand snapshot; do not edit. To change it, run
//! `cargo run -p xtask -- brand-tokens`.
//!
//! Brand release: {tag}
//! Commit: {commit}
//! SHA-256 of brand/brand.yaml: {yaml}
//! SHA-256 of brand/tokens.json: {json}

/// The release of the projectious.work brand that the values of this theme come from.
pub const BRAND_RELEASE: &str = \"{tag}\";

/// One colour for each appearance, as `0xRRGGBB` in sRGB.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shades {{
    pub(crate) light: u32,
    pub(crate) navy: u32,
    pub(crate) deep: u32,
}}
"
    );
    for (name, value) in tokens {
        text.push_str(&constant(name, value));
    }
    text.push_str(&supplement_value(
        "FOCUS_RING_WIDTH",
        "focus-ring.width",
        supplement.focus_ring_width,
    ));
    text.push_str(&supplement_value(
        "FOCUS_RING_OFFSET",
        "focus-ring.offset",
        supplement.focus_ring_offset,
    ));
    text
}

fn constant(name: &str, value: &Value) -> String {
    match value {
        Value::Colours(shades) => {
            let mut paths: Vec<&str> = shades.iter().map(|(path, _)| *path).collect();
            paths.dedup();
            let doc: String = paths.iter().map(|path| format!("/// `{path}`\n")).collect();
            let [(_, light), (_, navy), (_, deep)] = shades;
            format!(
                "
{doc}pub(crate) const {name}: Shades = Shades {{
    light: 0x{light},
    navy: 0x{navy},
    deep: 0x{deep},
}};
"
            )
        }
        Value::Radius(path, radius) => number(name, path, *radius),
    }
}

fn supplement_value(name: &str, entry: &str, value: f64) -> String {
    number(name, &format!("supplement: {entry}"), value)
}

fn number(name: &str, origin: &str, value: f64) -> String {
    format!("\n/// `{origin}`\npub(crate) const {name}: f32 = {value:?};\n")
}
