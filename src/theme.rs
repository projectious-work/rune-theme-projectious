//! Public entry points: the options value, the `KitTheme`, the theme of a window and the resolved
//! `Kit`.

use rune::Cx;
use rune_kit::{Kit, KitCx as _, KitEnv, KitTheme};

use crate::appearance::{Appearance, AppearanceChoice};
use crate::code::{Panel, PanelTone};
use crate::mapping;
use crate::preferences::{Preferences, TextSize};

/// What the theme is built from: the appearance choice and the user's preferences.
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
    preferences: Preferences,
}

impl ThemeOptions {
    /// Options that follow the system.
    pub const fn new() -> ThemeOptions {
        Self {
            appearance: AppearanceChoice::System,
            preferences: Preferences::new(),
        }
    }

    /// The same options with another appearance choice.
    #[must_use]
    pub const fn with_appearance(self, choice: AppearanceChoice) -> ThemeOptions {
        Self {
            appearance: choice,
            ..self
        }
    }

    /// The same options with other preferences.
    #[must_use]
    pub const fn with_preferences(self, preferences: Preferences) -> ThemeOptions {
        Self {
            preferences,
            ..self
        }
    }

    /// The appearance choice.
    pub const fn appearance(&self) -> AppearanceChoice {
        self.appearance
    }

    /// The user's preferences.
    pub const fn preferences(&self) -> Preferences {
        self.preferences
    }

    /// The values for one environment, for code that does not run inside a view.
    ///
    /// Contrast and text size follow `env` where the user has set no preference. `env` does not say
    /// whether the system asks for less transparency, so without a preference the result has the
    /// usual backdrop. The system's accent colour does not change the result.
    pub fn kit(&self, env: &KitEnv) -> Kit {
        self.finished(self.appearance.resolve(env.dark), None, env)
    }

    /// The theme to apply to a part of a window with [`KitCx::with_kit`](rune_kit::KitCx).
    ///
    /// Keep it in the application's state and replace it when the choice or a preference changes.
    /// Each call returns a new theme, and Rune builds a view again when its theme is replaced. For a
    /// whole window use [`Self::window_theme`], which also handles motion and transparency.
    pub fn kit_theme(&self) -> KitTheme {
        let options = *self;
        KitTheme::new(move |env| options.kit(env))
    }

    /// The values for a code or terminal panel, like [`Self::kit`] for the rest of a window.
    ///
    /// A panel does not follow the appearance: it is dark unless `tone` is [`PanelTone::Light`].
    pub fn panel_kit(&self, panel: Panel, tone: PanelTone, env: &KitEnv) -> Kit {
        self.finished(mapping::panel_appearance(tone), Some((panel, tone)), env)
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

    /// The values for one of Rune's charts: `kit` with the brand's series colours and quiet grid lines.
    ///
    /// Rune has no colours of its own for charts. It would draw the first series in the accent, which
    /// is close to the colour of danger, and the next ones in the colours of success and warning. Pass
    /// the `Kit` of the view that shows the chart, so that its text size and contrast stay:
    ///
    /// ```
    /// use rune::{Cx, El};
    /// use rune_kit::{BarChart, KitCx};
    /// use rune_theme_projectious::ThemeOptions;
    ///
    /// fn hours<S: 'static>(options: ThemeOptions, cx: &mut Cx<S>) -> El {
    ///     let kit = options.chart_kit(&cx.kit());
    ///     BarChart::new("hours").bar("Design", 310.0).bar("Research", 204.0).build(&kit)
    /// }
    /// ```
    ///
    /// In a panel whose brightness is not that of the appearance, such as a dark code panel in Light,
    /// the series are those for the brightness of `kit`.
    #[must_use]
    pub fn chart_kit(&self, kit: &Kit) -> Kit {
        let mut appearance = self.appearance.resolve(kit.dark);
        if appearance.is_dark() != kit.dark {
            appearance = AppearanceChoice::System.resolve(kit.dark);
        }
        let mut kit = kit.clone();
        mapping::chart_colours(&mut kit, appearance);
        kit
    }

    /// The `Kit` of an appearance or panel with the preferences and the settings of `env`. Every `Kit`
    /// of this crate passes here.
    fn finished(
        &self,
        appearance: Appearance,
        panel: Option<(Panel, PanelTone)>,
        env: &KitEnv,
    ) -> Kit {
        let Preferences {
            high_contrast,
            text_size,
            loose_text_spacing,
            reduced_transparency,
            ..
        } = self.preferences;
        rune::theme::with_blend(env.srgb_blend, || {
            let mut kit = mapping::kit(appearance)
                .with_hour_cycle(env.hour_cycle)
                .with_touch_controls(env.touch_controls);
            if high_contrast.unwrap_or(env.increased_contrast) {
                kit = kit.increased_contrast();
                mapping::high_contrast(&mut kit, appearance);
            }
            // After the contrast, because a panel keeps its own surface and text.
            if let Some((panel, tone)) = panel {
                mapping::panel_colours(&mut kit, panel, tone);
            }
            mapping::flat_looks(&mut kit);
            if loose_text_spacing {
                mapping::loose_text(&mut kit);
            }
            if reduced_transparency == Some(true) {
                mapping::opaque_scrim(&mut kit);
            }
            // Last, because Rune scales the measures that are set at this moment.
            let size = text_size.unwrap_or_else(|| TextSize::nearest(env.text_scale));
            kit.with_text_scale(size.scale())
        })
    }

    /// The theme to show a whole window in, with every preference.
    ///
    /// Keep it in the application's state and replace it when the choice or a preference changes.
    pub fn window_theme(&self) -> WindowTheme {
        let with_transparency = |reduced| {
            let preferences = Preferences {
                reduced_transparency: Some(reduced),
                ..self.preferences
            };
            self.with_preferences(preferences).kit_theme()
        };
        WindowTheme {
            preferences: self.preferences,
            usual: with_transparency(false),
            opaque: with_transparency(true),
        }
    }
}

/// The theme of a window, which also follows what a `Kit` cannot: motion and transparency.
///
/// ```
/// use rune::{Cx, El, col, text};
/// use rune_kit::KitCx;
/// use rune_theme_projectious::WindowTheme;
///
/// struct State {
///     theme: WindowTheme,
/// }
///
/// fn view(state: &State, cx: &mut Cx<State>) -> El {
///     state.theme.show(cx, |cx| {
///         let kit = cx.kit();
///         col().fill(kit.c.page).child(text("Hello").color(kit.c.text_base))
///     })
/// }
/// ```
#[derive(Clone, Debug)]
pub struct WindowTheme {
    preferences: Preferences,
    usual: KitTheme,
    opaque: KitTheme,
}

impl WindowTheme {
    /// Builds a view in this theme.
    ///
    /// If the user has set a preference for motion, it holds for the whole window in place of the
    /// system's setting. Otherwise Rune follows the system, or what the application has told it.
    pub fn show<S, R>(&self, cx: &mut Cx<S>, build: impl FnOnce(&mut Cx<S>) -> R) -> R {
        if let Some(reduced) = self.preferences.reduced_motion {
            cx.reduced_motion(reduced);
        }
        let opaque = self.preferences.reduced_transparency;
        let opaque = opaque.unwrap_or_else(|| cx.system_reduced_transparency());
        let theme = if opaque { &self.opaque } else { &self.usual };
        cx.with_kit(theme, build)
    }

    /// The preferences that the theme was built with.
    pub const fn preferences(&self) -> Preferences {
        self.preferences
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
