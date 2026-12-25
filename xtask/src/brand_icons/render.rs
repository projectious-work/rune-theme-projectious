//! Writes the icons as Rust source.

use super::source::Source;
use super::{Icon, Style};

/// The complete text of `src/icons.rs`.
pub(super) fn icons_rs(source: &Source, icons: &[Icon]) -> String {
    let Source { tag, commit, .. } = source;
    let mut text = format!(
        "//! Icons of the brand's icon library, [Tabler](https://tabler.io/icons), for Rune's `icon` element.
//!
//! Outline icons have a stroke of 1.5 units on a grid of 24. They take the colour of their element.
//! Tabler's licence (MIT) is `brand/icons/LICENSE` in the repository.
//!
//! ```
//! use rune::{{El, icon}};
//! use rune_theme_projectious::icons;
//!
//! fn chart_icon() -> El {{
//!     icon(&icons::CHART_CANDLE, 16.0)
//! }}
//! ```
//
// Generated from brand/icons; do not edit. To change it, run
// `cargo run -p xtask -- brand-icons`.
//
// Tabler release: {tag}
// Commit: {commit}

use rune::Icon;

pub(crate) const RELEASE: &str = \"{tag}\";

macro_rules! outline {{
    ($name:literal, $paths:literal) => {{
        Icon {{
            name: $name,
            view: 24.0,
            body: concat!(
                r#\"<g fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" \"#,
                r#\"stroke-linecap=\"round\" stroke-linejoin=\"round\">\"#,
                $paths,
                \"</g>\"
            ),
        }}
    }};
}}

macro_rules! filled {{
    ($name:literal, $paths:literal) => {{
        Icon {{
            name: $name,
            view: 24.0,
            body: concat!(r#\"<g fill=\"currentColor\">\"#, $paths, \"</g>\"),
        }}
    }};
}}

/// Every icon once: the outline icons by name, then the filled ones by name.
pub fn all() -> &'static [&'static Icon] {{
    ALL
}}

/// The icon with this name, such as `chart-candle` or `caret-down-filled`.
pub fn by_name(name: &str) -> Option<&'static Icon> {{
    ALL.iter().copied().find(|icon| icon.name == name)
}}

static ALL: &[&Icon] = &[
"
    );
    for icon in icons {
        text.push_str(&format!("    &{},\n", constant(icon)));
    }
    text.push_str("];\n");
    for icon in icons {
        text.push_str(&definition(icon));
    }
    text
}

/// One constant, as rustfmt writes it: on one line while the arguments are short.
fn definition(icon: &Icon) -> String {
    let (name, constant, paths) = (name(icon), constant(icon), &icon.paths);
    let start = format!("pub static {constant}: Icon = {}!(", style(icon));
    let arguments = format!("\"{name}\", r#\"{paths}\"#");
    let line = format!("{start}{arguments});");
    if arguments.len() <= 60 && line.len() <= 100 {
        return format!("\n/// `{name}`\n{line}\n");
    }
    format!("\n/// `{name}`\n{start}\n    \"{name}\",\n    r#\"{paths}\"#\n);\n")
}

fn style(icon: &Icon) -> &'static str {
    match icon.style {
        Style::Outline => "outline",
        Style::Filled => "filled",
    }
}

/// The name that the icon has in Rune: Tabler's, for a filled icon with `-filled`.
fn name(icon: &Icon) -> String {
    match icon.style {
        Style::Outline => icon.name.clone(),
        Style::Filled => format!("{}-filled", icon.name),
    }
}

fn constant(icon: &Icon) -> String {
    name(icon).replace('-', "_").to_ascii_uppercase()
}
