//! Writes the brand values as Rust source, formatted as rustfmt formats it.

use super::charts::{Chart, Charts, SERIES};
use super::source::Source;
use super::supplement::{NAMES, Supplement};
use super::tokens::{Kind, List, Measure, Unit};

/// The checked value of one token.
#[derive(Debug)]
pub(crate) enum Value {
    /// Six lower-case digits for Light, Navy Dark and Deep Dark, with their source paths.
    Colours([(&'static str, String); 3]),
    /// A radius in Rune units with its source path.
    Radius(&'static str, f64),
}

/// The checked values that only the feature `extended` uses.
#[derive(Debug)]
pub(crate) struct Extended {
    pub(crate) tokens: Vec<(&'static str, Value)>,
    pub(crate) lists: Vec<(&'static List, Vec<f64>)>,
    pub(crate) measures: Vec<(&'static Measure, Vec<f64>)>,
    pub(crate) charts: Charts,
}

/// The complete text of `src/brand.rs`.
pub(crate) fn brand_rs(
    source: &Source,
    tokens: &[(&'static str, Value)],
    measures: &[(&Measure, Vec<f64>)],
    supplement: &Supplement,
    extended: &Extended,
) -> String {
    let Source {
        tag,
        commit,
        sha256: [yaml, json, ..],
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
    for (measure, numbers) in measures {
        text.push_str(&numbers_of(measure, numbers));
    }
    for ((entry, name), value) in NAMES.iter().zip(supplement) {
        text.push_str(&number(name, &format!("supplement: {entry}"), *value));
    }
    let tokens = extended.tokens.iter().map(|(n, v)| constant(n, v));
    let lists = extended.lists.iter().map(|(list, n)| list_of(list, n));
    let measures = extended.measures.iter().map(|(m, n)| numbers_of(m, n));
    for constant in tokens.chain(lists).chain(measures) {
        text.push_str(&only_with("extended", &constant));
    }
    for constant in chart_constants(&extended.charts) {
        text.push_str(&only_with("charts", &constant));
    }
    text
}

/// The constant, compiled only with a Cargo feature.
fn only_with(feature: &str, constant: &str) -> String {
    let attribute = format!("\n#[cfg(feature = \"{feature}\")]\npub");
    constant.replacen("\npub", &attribute, 1)
}

fn chart_constants(charts: &Charts) -> [String; 3] {
    let shades = |of: &dyn Fn(&Chart) -> String, indent: &str| {
        let [light, navy, deep] = charts.each_ref().map(of);
        format!(
            "Shades {{
{indent}    light: 0x{light},
{indent}    navy: 0x{navy},
{indent}    deep: 0x{deep},
{indent}}}"
        )
    };
    let series: String = (0..SERIES)
        .map(|place| {
            let shades = shades(&|chart| chart.series[place].clone(), "    ");
            format!("    {shades},\n")
        })
        .collect();
    let gain = shades(&|chart| chart.gain.clone(), "");
    let loss = shades(&|chart| chart.loss.clone(), "");
    let constant = |name: &str, kind: &str, value: &str| {
        let key = name.to_ascii_lowercase();
        format!("\n/// `charts: {key}`\npub(crate) const CHART_{name}: {kind} = {value};\n")
    };
    [
        constant(
            "SERIES",
            &format!("[Shades; {SERIES}]"),
            &format!("[\n{series}]"),
        ),
        constant("GAIN", "Shades", &gain),
        constant("LOSS", "Shades", &loss),
    ]
}

fn list_of(list: &List, numbers: &[f64]) -> String {
    let List { name, unit, places } = list;
    let paths = places.iter().map(|p| format!("/// `{}`\n", p.source));
    let doc = match unit {
        Unit::Number => paths.collect::<String>(),
        Unit::Rim => format!(
            "/// Opacity of the light edge:\n{}",
            paths.collect::<String>()
        ),
    };
    let count = numbers.len();
    format!("\n{doc}pub(crate) const {name}: [f32; {count}] = {numbers:?};\n")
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

fn numbers_of(measure: &Measure, numbers: &[f64]) -> String {
    let Measure { name, kind, place } = measure;
    match (kind, numbers) {
        (Kind::Duration, [seconds]) => number(name, place.source, *seconds),
        (kind, _) => {
            let what = if *kind == Kind::Shadow {
                "Vertical offset, blur and opacity in black"
            } else {
                "The curve `cubic-bezier(x1, y1, x2, y2)`"
            };
            let count = numbers.len();
            format!(
                "\n/// {what}: `{}`\npub(crate) const {name}: [f32; {count}] = {numbers:?};\n",
                place.source
            )
        }
    }
}

fn number(name: &str, origin: &str, value: f64) -> String {
    format!("\n/// `{origin}`\npub(crate) const {name}: f32 = {value:?};\n")
}
