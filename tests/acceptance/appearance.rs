//! TFN-002 and TFN-004 to TFN-010: public items, appearances and the choice.

use std::collections::HashSet;
use std::fmt::Debug;
use std::hash::Hash;

use rune::ColorScheme;
use rune_kit::{Kit, KitEnv, KitTheme};
use rune_theme_projectious::{Appearance, AppearanceChoice, BRAND_RELEASE, ThemeOptions};

use crate::spec::{self, list, text};

const CHOICES: [AppearanceChoice; 4] = [
    AppearanceChoice::System,
    AppearanceChoice::Light,
    AppearanceChoice::NavyDark,
    AppearanceChoice::DeepDark,
];

fn assert_value_type<T: Copy + Debug + Eq + Hash>() {}

#[test]
fn tfn_002_public_items_have_the_specified_signatures() {
    let _: fn() -> &'static [Appearance] = Appearance::all;
    let _: fn(Appearance) -> bool = Appearance::is_dark;
    let _: fn() -> &'static [AppearanceChoice] = AppearanceChoice::all;
    let _: fn(AppearanceChoice, bool) -> Appearance = AppearanceChoice::resolve;
    let _: fn(AppearanceChoice) -> ColorScheme = AppearanceChoice::color_scheme;
    let _: fn() -> ThemeOptions = ThemeOptions::new;
    let _: fn(ThemeOptions, AppearanceChoice) -> ThemeOptions = ThemeOptions::with_appearance;
    let _: fn(&ThemeOptions) -> AppearanceChoice = ThemeOptions::appearance;
    let _: fn(&ThemeOptions, &KitEnv) -> Kit = ThemeOptions::kit;
    let _: fn(&ThemeOptions) -> KitTheme = ThemeOptions::kit_theme;
    let _: &'static str = BRAND_RELEASE;
}

#[test]
fn tfn_002_public_types_have_the_specified_derives() {
    assert_value_type::<Appearance>();
    assert_value_type::<AppearanceChoice>();
    assert_value_type::<ThemeOptions>();
    assert_eq!(format!("{:?}", Appearance::NavyDark), "NavyDark");
    assert_eq!(format!("{:?}", AppearanceChoice::DeepDark), "DeepDark");
    let different: HashSet<ThemeOptions> = CHOICES
        .iter()
        .map(|choice| ThemeOptions::new().with_appearance(*choice))
        .collect();
    assert_eq!(different.len(), CHOICES.len());
}

#[test]
fn tfn_002_const_functions_work_in_constants() {
    const APPEARANCES: &[Appearance] = Appearance::all();
    const DARK: bool = Appearance::DeepDark.is_dark();
    const ALL: &[AppearanceChoice] = AppearanceChoice::all();
    const RESOLVED: Appearance = AppearanceChoice::System.resolve(true);
    const SCHEME: ColorScheme = AppearanceChoice::NavyDark.color_scheme();
    const OPTIONS: ThemeOptions = ThemeOptions::new().with_appearance(AppearanceChoice::Light);
    const CHOICE: AppearanceChoice = OPTIONS.appearance();
    assert_eq!((APPEARANCES.len(), ALL.len()), (3, 4));
    assert_eq!((DARK, RESOLVED), (true, Appearance::NavyDark));
    assert_eq!(
        (SCHEME, CHOICE),
        (ColorScheme::Dark, AppearanceChoice::Light)
    );
}

#[test]
fn tfn_004_brand_release_is_the_recorded_tag() {
    let source = spec::table("brand/source.toml");
    assert_eq!(BRAND_RELEASE, "v3.0.2");
    assert_eq!(BRAND_RELEASE, text(&list(&source["source"])[0]["tag"]));
}

#[test]
fn tfn_005_only_light_is_not_dark() {
    assert!(!Appearance::Light.is_dark());
    assert!(Appearance::NavyDark.is_dark());
    assert!(Appearance::DeepDark.is_dark());
}

#[test]
fn tfn_006_the_default_choice_is_system() {
    assert_eq!(AppearanceChoice::default(), AppearanceChoice::System);
}

#[test]
fn tfn_007_a_choice_resolves_as_in_the_table() {
    use Appearance::{DeepDark, Light, NavyDark};
    let table = [[Light, NavyDark], [Light; 2], [NavyDark; 2], [DeepDark; 2]];
    for (choice, [light, dark]) in CHOICES.into_iter().zip(table) {
        assert_eq!(choice.resolve(false), light, "{choice:?}, light system");
        assert_eq!(choice.resolve(true), dark, "{choice:?}, dark system");
    }
}

#[test]
fn tfn_008_all_returns_every_variant_once_in_order() {
    use Appearance::{DeepDark, Light, NavyDark};
    assert_eq!(Appearance::all(), [Light, NavyDark, DeepDark]);
    assert_eq!(AppearanceChoice::all(), CHOICES);
}

#[test]
fn tfn_009_f2_6_color_scheme_matches_the_choice() {
    let schemes: Vec<ColorScheme> = AppearanceChoice::all()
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

#[test]
fn tfn_010_theme_options_hold_the_choice() {
    assert_eq!(ThemeOptions::new(), ThemeOptions::default());
    assert_eq!(ThemeOptions::new().appearance(), AppearanceChoice::System);
    for choice in CHOICES {
        let options = ThemeOptions::new().with_appearance(choice);
        assert_eq!(options.appearance(), choice);
        assert_eq!(options.with_appearance(choice), options);
    }
}
