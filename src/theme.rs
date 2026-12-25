//! Public entry points: the options value, the `KitTheme` and the resolved `Kit`.

use rune_kit::{Kit, KitEnv, KitTheme};

use crate::appearance::AppearanceChoice;
#[cfg(feature = "extended")]
use crate::extended;
use crate::mapping;

/// What the theme is built from: the appearance choice.
///
/// ```
/// use rune_kit::KitEnv;
/// use rune_theme_projectious::{AppearanceChoice, ThemeOptions};
///
/// let options = ThemeOptions::new().with_appearance(AppearanceChoice::DeepDark);
/// assert!(options.kit(&KitEnv::new(false)).dark);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ThemeOptions {
    appearance: AppearanceChoice,
}

impl ThemeOptions {
    /// Options that follow the system.
    pub const fn new() -> ThemeOptions {
        Self {
            appearance: AppearanceChoice::System,
        }
    }

    /// The same options with another appearance choice.
    #[must_use]
    pub const fn with_appearance(self, choice: AppearanceChoice) -> ThemeOptions {
        Self { appearance: choice }
    }

    /// The appearance choice.
    pub const fn appearance(&self) -> AppearanceChoice {
        self.appearance
    }

    /// The values for one environment, for code that does not run inside a view.
    ///
    /// Contrast follows `env`. The system's accent colour and text size do not change the result;
    /// for another text size, call [`KitTheme::with_text_scale`] on [`Self::kit_theme`].
    pub fn kit(&self, env: &KitEnv) -> Kit {
        let appearance = self.appearance.resolve(env.dark);
        let kit = rune::theme::with_blend(env.srgb_blend, || mapping::kit(appearance))
            .with_hour_cycle(env.hour_cycle)
            .with_touch_controls(env.touch_controls);
        let kit = if env.increased_contrast {
            let mut kit = kit.increased_contrast();
            mapping::elevation(&mut kit);
            kit
        } else {
            kit
        };
        #[cfg(feature = "extended")]
        let kit = extended::attach(kit, appearance);
        kit
    }

    /// The theme to apply to a window or a part of it with [`KitCx::with_kit`](rune_kit::KitCx).
    ///
    /// Keep it in the application's state and replace it when the choice changes. Each call returns
    /// a new theme, and Rune builds a view again when its theme is replaced.
    pub fn kit_theme(&self) -> KitTheme {
        let options = *self;
        KitTheme::new(move |env| options.kit(env))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_options_equal_the_default_and_keep_the_choice() {
        assert_eq!(ThemeOptions::new(), ThemeOptions::default());
        for choice in AppearanceChoice::all() {
            let options = ThemeOptions::new().with_appearance(*choice);
            assert_eq!(options.appearance(), *choice);
        }
    }

    #[test]
    fn the_theme_and_the_kit_are_equal_for_each_environment() {
        for choice in AppearanceChoice::all() {
            let options = ThemeOptions::new().with_appearance(*choice);
            let theme = options.kit_theme();
            for bits in 0..16_u8 {
                let env = KitEnv::new(bits & 1 != 0)
                    .srgb_blend(bits & 2 != 0)
                    .increased_contrast(bits & 4 != 0)
                    .touch_controls(bits & 8 != 0);
                let kit = options.kit(&env);
                assert_eq!(kit.dark, choice.resolve(env.dark).is_dark());
                // Debug shows every field, also those that this crate cannot read.
                assert_eq!(format!("{:?}", theme.kit(&env)), format!("{kit:?}"));
            }
        }
    }
}
