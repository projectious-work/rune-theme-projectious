//! Public entry points: the options value, the `KitTheme` and the resolved `Kit`.

use rune_kit::{Kit, KitEnv, KitTheme};

use crate::appearance::{Appearance, AppearanceChoice};
use crate::code::{Panel, PanelTone};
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
        finished(env, appearance, || mapping::kit(appearance))
    }

    /// The theme to apply to a window or a part of it with [`KitCx::with_kit`](rune_kit::KitCx).
    ///
    /// Keep it in the application's state and replace it when the choice changes. Each call returns
    /// a new theme, and Rune builds a view again when its theme is replaced.
    pub fn kit_theme(&self) -> KitTheme {
        let options = *self;
        KitTheme::new(move |env| options.kit(env))
    }

    /// The values for a code or terminal panel, like [`Self::kit`] for the rest of a window.
    ///
    /// A panel does not follow the appearance: it is dark unless `tone` is [`PanelTone::Light`].
    pub fn panel_kit(&self, panel: Panel, tone: PanelTone, env: &KitEnv) -> Kit {
        finished(env, mapping::panel_appearance(tone), || {
            mapping::panel_kit(panel, tone)
        })
    }

    /// The theme to apply around a code or terminal panel with
    /// [`KitCx::with_kit`](rune_kit::KitCx), so that its surface, line numbers and scroll bar fit the
    /// colours of [`syntax_theme`](crate::syntax_theme) or `ansi_palette` in the same tone.
    ///
    /// ```
    /// use rune::{Cx, El};
    /// use rune_kit::diff::{DiffState, DiffView};
    /// use rune_kit::{KitCx, KitTheme};
    /// use rune_theme_projectious::{Panel, PanelTone, ThemeOptions, syntax_theme};
    ///
    /// struct State {
    ///     code: KitTheme,
    ///     diff: DiffState,
    /// }
    ///
    /// fn new_state(options: ThemeOptions, diff: DiffState) -> State {
    ///     State { code: options.panel_theme(Panel::Code, PanelTone::Dark), diff }
    /// }
    ///
    /// fn changes(state: &State, cx: &mut Cx<State>) -> El {
    ///     cx.with_kit(&state.code, |cx| {
    ///         DiffView::new(|state: &State| &state.diff, |state| &mut state.diff)
    ///             .syntax_theme(syntax_theme(PanelTone::Dark))
    ///             .build(state, &cx.kit())
    ///     })
    /// }
    /// ```
    pub fn panel_theme(&self, panel: Panel, tone: PanelTone) -> KitTheme {
        let options = *self;
        KitTheme::new(move |env| options.panel_kit(panel, tone, env))
    }
}

/// The `Kit` that `build` makes, with the settings of `env`. Every `Kit` of this crate passes here.
fn finished(env: &KitEnv, appearance: Appearance, build: impl FnOnce() -> Kit) -> Kit {
    let kit = rune::theme::with_blend(env.srgb_blend, build)
        .with_hour_cycle(env.hour_cycle)
        .with_touch_controls(env.touch_controls);
    if env.increased_contrast {
        let mut kit = kit.increased_contrast();
        mapping::distances(&mut kit);
        mapping::elevation(&mut kit, appearance);
        kit
    } else {
        kit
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
