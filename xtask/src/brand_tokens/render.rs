//! Writes the brand values as Rust source, formatted as rustfmt formats it.

use super::charts::{Chart, Charts, SERIES};
use super::panels::Tones;
use super::source::Source;
use super::supplement::{ENTRIES, Supplement, Supplied};
use super::tokens::{List, Measure, Measured, Scale, Unit};

/// The checked value of one token.
#[derive(Clone, Debug)]
pub(crate) enum Value {
    /// Six lower-case digits for Light, Navy Dark and Deep Dark, with their source paths.
    Colours([(&'static str, String); 3]),
    /// A radius in Rune units with its source path.
    Radius(&'static str, f64),
}

/// The checked values that no `Kit` field holds.
#[derive(Debug)]
pub(crate) struct Public {
    pub(crate) tokens: Vec<(&'static str, Value)>,
    pub(crate) lists: Vec<(&'static List, Vec<f64>)>,
    pub(crate) measures: Vec<Measured>,
    pub(crate) scales: Vec<(&'static Scale, [Vec<String>; 3])>,
    pub(crate) charts: Charts,
    pub(crate) panels: Vec<Toned>,
}

/// The checked dark and light colours of a panel constant, as six lower-case digits.
pub(crate) type Toned = (&'static Tones, [Vec<String>; 2]);

/// The complete text of `src/brand.rs`.
pub(crate) fn brand_rs(
    source: &Source,
    tokens: &[(&'static str, Value)],
    measures: &[Measured],
    supplement: &Supplement,
    public: &Public,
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

/// One black shadow for each appearance: vertical offset, blur and opacity.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drops {{
    pub(crate) light: [f32; 3],
    pub(crate) navy: [f32; 3],
    pub(crate) deep: [f32; 3],
}}

/// One colour of a code or terminal panel, dark and light, as `0xRRGGBB` in sRGB.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tones {{
    pub(crate) dark: u32,
    pub(crate) light: u32,
}}
"
    );
    for (name, value) in tokens {
        text.push_str(&constant(name, value));
    }
    for (measure, numbers) in measures {
        text.push_str(&numbers_of(measure, numbers));
    }
    for ((entry, name), value) in ENTRIES.iter().zip(supplement) {
        text.push_str(&supplied(name, entry.name(), value));
    }
    let tokens = public.tokens.iter().map(|(n, v)| constant(n, v));
    let lists = public.lists.iter().map(|(list, n)| list_of(list, n));
    let measures = public.measures.iter().map(|(m, n)| numbers_of(m, n));
    let scales = public
        .scales
        .iter()
        .map(|(scale, steps)| scale_of(scale, steps));
    text.extend(tokens.chain(lists).chain(measures).chain(scales));
    text.extend(chart_constants(&public.charts));
    text.extend(public.panels.iter().map(tones_of));
    text
}

fn supplied(name: &str, entry: &str, value: &Supplied) -> String {
    let source = format!("supplement: {entry}");
    match value {
        Supplied::Number(value) => number(name, &source, *value),
        Supplied::Colour(colour) => {
            format!("\n/// `{source}`\npub(crate) const {name}: u32 = 0x{colour};\n")
        }
        Supplied::Shades { light, dark } => format!(
            "
/// `{source}`
pub(crate) const {name}: Shades = Shades {{
    light: 0x{light},
    navy: 0x{dark},
    deep: 0x{dark},
}};
"
        ),
    }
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

/// A scale as one `Shades` for each step, with the ramps that the steps come from.
fn scale_of(scale: &Scale, [light, navy, deep]: &[Vec<String>; 3]) -> String {
    let mut ramps: Vec<&str> = scale
        .places
        .iter()
        .filter_map(|steps| Some(steps.first()?.source.rsplit_once('.')?.0))
        .collect();
    ramps.dedup();
    let doc: String = ramps.iter().map(|ramp| format!("/// `{ramp}`\n")).collect();
    let steps: String = light
        .iter()
        .zip(navy)
        .zip(deep)
        .map(|((light, navy), deep)| {
            format!(
                "    Shades {{
        light: 0x{light},
        navy: 0x{navy},
        deep: 0x{deep},
    }},
"
            )
        })
        .collect();
    let (name, count) = (scale.name, light.len());
    format!("\n{doc}pub(crate) const {name}: [Shades; {count}] = [\n{steps}];\n")
}

fn tones_of((tones, [dark, light]): &Toned) -> String {
    let name = tones.name;
    let paths = tones.dark.iter().chain(tones.light);
    let doc: String = paths.map(|p| format!("/// `{}`\n", p.source)).collect();
    let pairs = || dark.iter().zip(light);
    if let [_] = tones.dark {
        let pair: String = pairs()
            .map(|(dark, light)| format!("    dark: 0x{dark},\n    light: 0x{light},\n"))
            .collect();
        return format!("\n{doc}pub(crate) const {name}: Tones = Tones {{\n{pair}}};\n");
    }
    let count = tones.dark.len();
    let list: String = pairs()
        .map(|(dark, light)| {
            format!("    Tones {{\n        dark: 0x{dark},\n        light: 0x{light},\n    }},\n")
        })
        .collect();
    // Only the terminal palette has several colours, and it needs the Cargo feature.
    format!(
        "\n{doc}#[cfg(feature = \"terminal\")]\npub(crate) const {name}: [Tones; {count}] = [\n{list}];\n"
    )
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

fn numbers_of(measure: &Measure, numbers: &[Vec<f64>]) -> String {
    let Measure { name, places, .. } = measure;
    let mut paths: Vec<&str> = places.iter().map(|place| place.source).collect();
    paths.dedup();
    let doc: String = paths.iter().map(|path| format!("/// `{path}`\n")).collect();
    match numbers {
        [light, navy, deep] => format!(
            "
{doc}pub(crate) const {name}: Drops = Drops {{
    light: {light:?},
    navy: {navy:?},
    deep: {deep:?},
}};
"
        ),
        [one] if one.len() == 1 => number(name, paths[0], one[0]),
        _ => {
            let numbers = numbers.concat();
            let count = numbers.len();
            format!(
                "\n/// The curve `cubic-bezier(x1, y1, x2, y2)`: `{}`\npub(crate) const {name}: [f32; {count}] = {numbers:?};\n",
                paths[0]
            )
        }
    }
}

fn number(name: &str, origin: &str, value: f64) -> String {
    format!("\n/// `{origin}`\npub(crate) const {name}: f32 = {value:?};\n")
}
