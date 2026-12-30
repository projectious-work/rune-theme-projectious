//! The user's accessibility preferences, as plain values.

use rune_kit::{Kit, LinkUnderline};

/// What a user can set to read and operate an application more easily.
///
/// `None` follows the system. The application keeps the preferences and saves them if it wants to;
/// this crate stores nothing.
///
/// ```
/// use rune_theme_projectious::{Preferences, TextSize, ThemeOptions};
///
/// let mut preferences = Preferences::new();
/// preferences.high_contrast = Some(true);
/// preferences.text_size = Some(TextSize::Huge);
/// let theme = ThemeOptions::new().with_preferences(preferences).window_theme();
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Preferences {
    /// Black or white text and edges, stronger colours and a wider focus ring.
    pub high_contrast: Option<bool>,
    /// The size of all text, and of the controls that hold it.
    pub text_size: Option<TextSize>,
    /// More space between the lines and letters of a text.
    pub loose_text_spacing: bool,
    /// An underline on every link, not only under the pointer. See [`Self::link_underline`].
    pub underlined_links: bool,
    /// No travel and no long transitions. Needs [`WindowTheme`](crate::WindowTheme).
    pub reduced_motion: Option<bool>,
    /// An almost opaque backdrop behind dialogs.
    pub reduced_transparency: Option<bool>,
}

impl Preferences {
    /// Preferences that follow the system, without loose text spacing and underlined links.
    pub const fn new() -> Preferences {
        Self {
            high_contrast: None,
            text_size: None,
            loose_text_spacing: false,
            underlined_links: false,
            reduced_motion: None,
            reduced_transparency: None,
        }
    }

    /// The setting for [`Link::underline`](rune_kit::Link::underline), because a `Kit` cannot hold it.
    ///
    /// Links are also underlined while `kit` has increased contrast, as the brand asks.
    pub fn link_underline(&self, kit: &Kit) -> LinkUnderline {
        if self.underlined_links || kit.is_increased_contrast() {
            LinkUnderline::Always
        } else {
            LinkUnderline::Hover
        }
    }
}

/// The brand's steps of text size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextSize {
    /// 100 %.
    #[default]
    Normal,
    /// 112.5 %.
    Large,
    /// 125 %.
    Larger,
    /// 150 %.
    Huge,
    /// 200 %.
    Double,
}

impl TextSize {
    /// Every step once, from the smallest to the largest.
    pub const fn all() -> &'static [TextSize] {
        &[
            Self::Normal,
            Self::Large,
            Self::Larger,
            Self::Huge,
            Self::Double,
        ]
    }

    /// The step closest to a factor such as the system's, the larger one if two are equally close.
    /// A factor that is not a number gives [`Self::Normal`].
    pub fn nearest(scale: f32) -> TextSize {
        let mut nearest = Self::Normal;
        for &step in Self::all() {
            if (step.scale() - scale).abs() <= (nearest.scale() - scale).abs() {
                nearest = step;
            }
        }
        // Every step is equally far from infinity.
        if scale == f32::NEG_INFINITY {
            Self::Normal
        } else {
            nearest
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_preferences_equal_the_default() {
        assert_eq!(Preferences::new(), Preferences::default());
    }

    #[test]
    fn the_steps_of_text_size_are_complete_and_in_order() {
        let scales: Vec<_> = TextSize::all().iter().map(|size| size.scale()).collect();
        assert_eq!(scales, [1.0, 1.125, 1.25, 1.5, 2.0]);
        assert_eq!(TextSize::default(), TextSize::Normal);
    }

    #[test]
    fn a_factor_gives_the_nearest_step() {
        for (scale, size) in [
            (f32::NEG_INFINITY, TextSize::Normal),
            (-1.0, TextSize::Normal),
            (0.5, TextSize::Normal),
            (1.0, TextSize::Normal),
            (1.06, TextSize::Normal),
            (1.0625, TextSize::Large),
            (1.1, TextSize::Large),
            (1.2, TextSize::Larger),
            (1.375, TextSize::Huge),
            (1.74, TextSize::Huge),
            (1.75, TextSize::Double),
            (2.25, TextSize::Double),
            (f32::MAX, TextSize::Double),
            (f32::INFINITY, TextSize::Double),
            (f32::NAN, TextSize::Normal),
        ] {
            assert_eq!(TextSize::nearest(scale), size, "{scale}");
        }
    }
}
