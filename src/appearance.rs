//! The appearances, the user's choice, and the rule that resolves a choice.

use rune::ColorScheme;

/// One of the brand's appearances.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Appearance {
    /// Dark text on a light page.
    Light,
    /// The default dark appearance, on a navy page.
    NavyDark,
    /// A darker appearance, shown only when it is chosen.
    DeepDark,
}

impl Appearance {
    /// Every appearance once.
    pub const fn all() -> &'static [Appearance] {
        &[Self::Light, Self::NavyDark, Self::DeepDark]
    }

    /// Whether the appearance shows light text on a dark page.
    pub const fn is_dark(self) -> bool {
        match self {
            Self::Light => false,
            Self::NavyDark | Self::DeepDark => true,
        }
    }
}

/// What a user can choose: to follow the system, or one appearance.
///
/// The application keeps the choice and saves it if it wants to; this crate stores nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AppearanceChoice {
    /// Follow the system: Light, or Navy Dark while the system is dark.
    #[default]
    System,
    /// Always [`Appearance::Light`].
    Light,
    /// Always [`Appearance::NavyDark`].
    NavyDark,
    /// Always [`Appearance::DeepDark`].
    DeepDark,
}

impl AppearanceChoice {
    /// Every choice once, for example to build a menu.
    pub const fn all() -> &'static [AppearanceChoice] {
        &[Self::System, Self::Light, Self::NavyDark, Self::DeepDark]
    }

    /// The appearance to show while the system is dark or light. Only [`Self::System`] depends on it.
    pub const fn resolve(self, system_dark: bool) -> Appearance {
        match (self, system_dark) {
            (Self::Light, _) | (Self::System, false) => Appearance::Light,
            (Self::NavyDark, _) | (Self::System, true) => Appearance::NavyDark,
            (Self::DeepDark, _) => Appearance::DeepDark,
        }
    }

    /// The scheme to set on the window, so that its native parts such as the title bar match.
    pub const fn color_scheme(self) -> ColorScheme {
        match self {
            Self::System => ColorScheme::System,
            Self::Light => ColorScheme::Light,
            Self::NavyDark | Self::DeepDark => ColorScheme::Dark,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_resolves_as_specified() {
        use AppearanceChoice as Choice;
        for (choice, light, dark) in [
            (Choice::System, Appearance::Light, Appearance::NavyDark),
            (Choice::Light, Appearance::Light, Appearance::Light),
            (Choice::NavyDark, Appearance::NavyDark, Appearance::NavyDark),
            (Choice::DeepDark, Appearance::DeepDark, Appearance::DeepDark),
        ] {
            assert_eq!(choice.resolve(false), light, "{choice:?}");
            assert_eq!(choice.resolve(true), dark, "{choice:?}");
        }
    }

    #[test]
    fn the_lists_are_complete_and_in_order() {
        assert_eq!(
            Appearance::all(),
            [
                Appearance::Light,
                Appearance::NavyDark,
                Appearance::DeepDark
            ]
        );
        assert_eq!(
            AppearanceChoice::all(),
            [
                AppearanceChoice::System,
                AppearanceChoice::Light,
                AppearanceChoice::NavyDark,
                AppearanceChoice::DeepDark
            ]
        );
        assert_eq!(AppearanceChoice::default(), AppearanceChoice::System);
    }

    #[test]
    fn only_light_is_not_dark() {
        let dark: Vec<_> = Appearance::all().iter().map(|a| a.is_dark()).collect();
        assert_eq!(dark, [false, true, true]);
    }

    #[test]
    fn the_window_scheme_matches_the_choice() {
        let schemes: Vec<_> = AppearanceChoice::all()
            .iter()
            .map(|choice| choice.color_scheme())
            .collect();
        assert_eq!(
            schemes,
            [
                ColorScheme::System,
                ColorScheme::Light,
                ColorScheme::Dark,
                ColorScheme::Dark
            ]
        );
    }
}
