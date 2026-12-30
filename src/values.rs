//! The brand's values that no field of a `Kit` holds, for one appearance.
//!
//! A library with components of its own reads them to dress those components in the brand, without a
//! Cargo feature and without this crate knowing that library:
//!
//! ```
//! use rune_theme_projectious::{Appearance, values::BrandValues};
//!
//! let values = BrandValues::of(Appearance::NavyDark);
//! let gap = values.spacing[2];
//! let first_line = values.charts.series[0];
//! # assert_eq!((gap, first_line.hex().as_str()), (12.0, "#3073f4ff"));
//! ```
//!
//! Colours, sizes and motion of Rune's own components are in the `Kit` of
//! [`ThemeOptions`](crate::ThemeOptions). Spacing, text, breakpoints and motion are the same in every
//! appearance.

use rune::{Color, Easing};

use crate::appearance::Appearance;
use crate::brand::{self, Shades};

/// Every value of this module for one appearance.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct BrandValues {
    /// The nine steps of distance, from the smallest to the largest, in units.
    pub spacing: [f32; 9],
    /// The text styles.
    pub text: TextStyles,
    /// The widths at which a layout changes.
    pub breakpoints: Breakpoints,
    /// Durations and curves.
    pub motion: Motion,
    /// The surfaces of the four levels of depth.
    pub levels: Levels,
    /// The colours of data in charts.
    pub charts: ChartColors,
    /// The colour scales with their twelve steps.
    pub scales: Scales,
    /// Text in the brand's accent, for example the name of the active chapter.
    ///
    /// It is for text on the levels `page` and `card`, where it has a contrast of at least 4.5:1. It
    /// does not follow high contrast. The `Kit` has no field with this colour: `Kit::c.text_accent` is
    /// the colour of links, because Rune also tints selected rows with it.
    pub accent_text: Color,
}

/// The brand's text styles. Its family for headings is Plus Jakarta Sans, for running text Source
/// Sans 3 and for code IBM Plex Mono; [`crate::FONTS`] has their files.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TextStyles {
    /// The largest heading, in the family for headings like `h1` to `h5`.
    pub display: TextStyle,
    /// Heading of level 1.
    pub h1: TextStyle,
    /// Heading of level 2.
    pub h2: TextStyle,
    /// Heading of level 3.
    pub h3: TextStyle,
    /// Heading of level 4.
    pub h4: TextStyle,
    /// Heading of level 5.
    pub h5: TextStyle,
    /// Large running text, in the family for running text like the next three.
    pub body_large: TextStyle,
    /// Running text.
    pub body: TextStyle,
    /// Captions.
    pub caption: TextStyle,
    /// Short labels above a heading.
    pub overline: TextStyle,
    /// Code, in the family for code.
    pub code: TextStyle,
}

/// Size, weight and line height of a text style.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TextStyle {
    /// Size in units.
    pub size: f32,
    /// Weight, for example 400 or 700.
    pub weight: f32,
    /// Line height as a multiple of `size`.
    pub line_height: f32,
}

/// The smallest window width of each layout, in units.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Breakpoints {
    /// The brand's `sm`.
    pub small: f32,
    /// The brand's `md`.
    pub medium: f32,
    /// The brand's `lg`.
    pub large: f32,
    /// The brand's `xl`.
    pub extra_large: f32,
}

/// Durations in seconds, and curves.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Motion {
    /// Changes of colour and opacity.
    pub micro: f32,
    /// Most transitions.
    pub standard: f32,
    /// Changes of height and width.
    pub expand: f32,
    /// Changes of the page.
    pub page: f32,
    /// The curve of what appears.
    pub ease_out: Easing,
    /// The curve of what leaves.
    pub ease_in: Easing,
}

/// The surfaces of the four levels of depth, from the back to the front.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Levels {
    /// The page itself.
    pub page: Level,
    /// Cards and panels on the page.
    pub card: Level,
    /// Menus, tooltips and other parts that float.
    pub floating: Level,
    /// Dialogs.
    pub dialog: Level,
}

/// The surface of one level. Its shadow is in `Kit::elevation`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Level {
    /// The colour of the surface.
    pub surface: Color,
    /// Opacity of the white edge, one unit high, along the top inside; 0 where there is none.
    pub light_edge: f32,
}

/// The colours of data in charts. Each has a contrast of at least 3:1 on the page and on a card.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ChartColors {
    /// The colours of series, in the order in which to use them.
    pub series: [Color; 5],
    /// Rising values.
    pub gain: Color,
    /// Falling values.
    pub loss: Color,
}

/// The brand's three colour scales. Each has twelve steps from the background to the text of an
/// appearance, and a step has the same purpose in every scale and appearance.
///
/// The brand counts the steps from 1, so step 9 is `midnight[8]`:
///
/// | Steps | Index | Purpose |
/// |---|---|---|
/// | 1 and 2 | `[0]`, `[1]` | Backgrounds of the page and of sections |
/// | 3 to 5 | `[2]` to `[4]` | Fill of an element, also on hover and when active |
/// | 6 to 8 | `[5]` to `[7]` | Borders: subtle, default and strong |
/// | 9 and 10 | `[8]`, `[9]` | Solid fill, also on hover |
/// | 11 and 12 | `[10]`, `[11]` | Quiet and strong text |
///
/// Only the steps 11 and 12 are for text. They have a contrast of at least 4.5:1 on the levels `page`
/// and `card` of [`Levels`]; on `floating` and `dialog`, step 11 can have less.
///
/// For ordered data such as a heat map, use the steps 3 to 8 of one scale, `midnight[2..8]`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Scales {
    /// The primary colour: structure and text.
    pub midnight: [Color; 12],
    /// The accent: the main action and the active state.
    pub orange: [Color; 12],
    /// The secondary colour: supporting text, borders and neutral surfaces.
    pub slate: [Color; 12],
}

impl BrandValues {
    /// The values for `appearance`.
    pub fn of(appearance: Appearance) -> Self {
        let colour = |shades: Shades| {
            Color::srgb(pick(appearance, [shades.light, shades.navy, shades.deep]))
        };
        let level = |surface, light_edges| Level {
            surface: colour(surface),
            light_edge: pick(appearance, light_edges),
        };
        Self {
            spacing: brand::SPACING,
            text: text(),
            breakpoints: breakpoints(),
            motion: motion(),
            levels: Levels {
                page: level(brand::PAGE, [0.0; 3]),
                card: level(brand::SURFACE, brand::RIM_CARD),
                floating: level(brand::LEVEL_FLOATING, brand::RIM_FLOATING),
                dialog: level(brand::LEVEL_DIALOG, brand::RIM_DIALOG),
            },
            charts: ChartColors {
                series: brand::CHART_SERIES.map(colour),
                gain: colour(brand::CHART_GAIN),
                loss: colour(brand::CHART_LOSS),
            },
            scales: Scales {
                midnight: brand::MIDNIGHT.map(colour),
                orange: brand::ORANGE.map(colour),
                slate: brand::SLATE.map(colour),
            },
            accent_text: colour(brand::ACCENT_TEXT),
        }
    }
}

fn text() -> TextStyles {
    let style = |[size, weight, line_height]: [f32; 3]| TextStyle {
        size,
        weight,
        line_height,
    };
    TextStyles {
        display: style(brand::TYPE_DISPLAY),
        h1: style(brand::TYPE_H1),
        h2: style(brand::TYPE_H2),
        h3: style(brand::TYPE_H3),
        h4: style(brand::TYPE_H4),
        h5: style(brand::TYPE_H5),
        body_large: style(brand::TYPE_BODY_LARGE),
        body: style(brand::TYPE_BODY),
        caption: style(brand::TYPE_CAPTION),
        overline: style(brand::TYPE_OVERLINE),
        code: style(brand::TYPE_CODE),
    }
}

fn breakpoints() -> Breakpoints {
    let [small, medium, large, extra_large] = brand::BREAKPOINTS;
    Breakpoints {
        small,
        medium,
        large,
        extra_large,
    }
}

fn motion() -> Motion {
    let curve = |[x1, y1, x2, y2]: [f32; 4]| Easing::cubic(x1, y1, x2, y2);
    Motion {
        micro: brand::MICRO,
        standard: brand::STANDARD,
        expand: brand::EXPAND,
        page: brand::PAGE_CHANGE,
        ease_out: curve(brand::EASE_OUT),
        ease_in: curve(brand::EASE_IN),
    }
}

/// The value for `appearance` from those for Light, Navy Dark and Deep Dark.
fn pick<T>(appearance: Appearance, [light, navy, deep]: [T; 3]) -> T {
    match appearance {
        Appearance::Light => light,
        Appearance::NavyDark => navy,
        Appearance::DeepDark => deep,
    }
}
