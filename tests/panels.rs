//! Code and terminal panels, their colours and their entries in the coverage list
//! (`base-components@v1`: BCO-003 to BCO-008, BCO-011, BCO-015).

#![expect(clippy::unwrap_used, reason = "a helper that fails is a failed test")]

mod common;

use common::{base_components::path, colour, contrast, list, string, strings, toml};
use rune::Color;
use rune_kit::syntax::{Syntax, SyntaxTheme};
use rune_kit::{Kit, KitEnv};
use rune_theme_projectious::{
    AppearanceChoice, Panel, PanelTone, Preferences, TextSize, ThemeOptions, syntax_theme,
};
use toml::{Table, Value};

/// Each tone with its name in the specification and the choice whose values the panel takes.
const TONES: [(&str, PanelTone, AppearanceChoice); 2] = [
    ("dark", PanelTone::Dark, AppearanceChoice::DeepDark),
    ("light", PanelTone::Light, AppearanceChoice::Light),
];
const PANELS: [(&str, Panel); 2] = [("code", Panel::Code), ("terminal", Panel::Terminal)];

fn interfaces() -> Table {
    toml(&path("interfaces.toml"))
}

/// The colours of a constant of the fixture in one tone, as `#rrggbbff`.
fn constant(name: &str, tone: &str) -> Vec<String> {
    let fixture = toml(&path("fixtures/brand-values.toml"));
    let entries = list(&fixture, "tones");
    let entry = entries.iter().find(|entry| string(entry, "name") == name);
    let places = list(entry.unwrap_or_else(|| panic!("no {name}")), tone);
    places
        .iter()
        .map(|place| format!("{}ff", string(place, "value")))
        .collect()
}

fn kit_of(choice: AppearanceChoice, env: &KitEnv) -> Kit {
    ThemeOptions::new().with_appearance(choice).kit(env)
}

#[test]
fn bco_003_a_panel_has_its_surface_and_text_and_nothing_else_of_its_own() {
    let spec = interfaces();
    let spec = spec["panel"].as_table().unwrap();
    for (tone_name, tone, choice) in TONES {
        for (panel_name, panel) in PANELS {
            let own = spec[panel_name].as_table().unwrap();
            for (options, env) in settings() {
                let mut kit = options.panel_kit(panel, tone, &env);
                let usual = options.with_appearance(choice).kit(&env);
                for (fields, member) in [("surface_fields", "surface"), ("text_fields", "text")] {
                    let expected = &constant(string(own, member), tone_name)[0];
                    for field in strings(spec, fields) {
                        let actual = colour(&kit, field).hex();
                        assert_eq!(actual, *expected, "{panel:?} {tone:?} {field}");
                    }
                }
                assert_eq!(kit.dark, tone == PanelTone::Dark);
                kit.c.page = usual.c.page;
                kit.c.bg_base = usual.c.bg_base;
                kit.c.bg_deep = usual.c.bg_deep;
                kit.c.layer_01 = usual.c.layer_01;
                kit.c.text_base = usual.c.text_base;
                kit.c.text_strong = usual.c.text_strong;
                assert_eq!(format!("{kit:?}"), format!("{usual:?}"));
            }
        }
    }
}

/// Options and environments that change a `Kit`, also those of `accessibility-preferences@v1` (PRE-003).
fn settings() -> Vec<(ThemeOptions, KitEnv)> {
    let env = KitEnv::new(false);
    let mut contrast = Preferences::new();
    contrast.high_contrast = Some(true);
    let mut every = contrast;
    every.text_size = Some(TextSize::Double);
    every.loose_text_spacing = true;
    every.reduced_transparency = Some(true);
    let options = ThemeOptions::new();
    vec![
        (options, env),
        (options, env.srgb_blend(false)),
        (options, env.increased_contrast(true)),
        (options, env.text_scale(2.0)),
        (options.with_preferences(contrast), env),
        (options.with_preferences(every), env),
    ]
}

#[test]
fn bco_004_a_panel_does_not_follow_the_appearance() {
    assert_eq!(PanelTone::default(), PanelTone::Dark);
    for (_, tone, _) in TONES {
        for (_, panel) in PANELS {
            let kit = |choice, dark| {
                let options = ThemeOptions::new().with_appearance(choice);
                format!("{:?}", options.panel_kit(panel, tone, &KitEnv::new(dark)))
            };
            let first = kit(AppearanceChoice::System, false);
            for &choice in AppearanceChoice::all() {
                for dark in [false, true] {
                    assert_eq!(kit(choice, dark), first, "{panel:?} {tone:?} {choice:?}");
                }
            }
        }
    }
}

#[test]
fn bco_005_a_panel_follows_the_environment_like_the_rest_of_the_window() {
    for (_, tone, _) in TONES {
        for (_, panel) in PANELS {
            let options = ThemeOptions::new();
            let env = KitEnv::new(false);
            let kit = |env: &KitEnv| options.panel_kit(panel, tone, env);
            let plain = kit(&env);
            let increased = kit(&env.increased_contrast(true));
            assert!(increased.is_increased_contrast());
            assert_ne!(increased.c.text_muted, plain.c.text_muted);

            let other = kit(&env.accent(Color::WHITE));
            assert_eq!(format!("{other:?}"), format!("{plain:?}"));
            let larger = kit(&env.text_scale(2.0));
            assert_eq!(larger.text_scale(), 2.0);
        }
    }
}

/// The colour of a kind of source text in the catalog of Rune, by its name in the specification.
fn kind(theme: &SyntaxTheme, name: &str) -> Color {
    let kind = match name {
        "Keyword" => Syntax::Keyword,
        "Attribute" => Syntax::Attribute,
        "Heading" => Syntax::Heading,
        "String" => Syntax::String,
        "Regex" => Syntax::Regex,
        "Number" => Syntax::Number,
        "Comment" => Syntax::Comment,
        "Type" => Syntax::Type,
        "Function" => Syntax::Function,
        "Link" => Syntax::Link,
        "Punctuation" => Syntax::Punctuation,
        "Operator" => Syntax::Operator,
        "Property" => Syntax::Property,
        "Parameter" => Syntax::Parameter,
        "Variable" => Syntax::Variable,
        "Inserted" => Syntax::Inserted,
        "Deleted" => Syntax::Deleted,
        _ => panic!("unknown kind {name}"),
    };
    theme.color(kind)
}

#[test]
fn bco_006_each_kind_of_source_text_has_the_brands_colour() {
    let spec = interfaces();
    let kinds = spec["syntax"].as_table().unwrap();
    for (tone_name, tone, choice) in TONES {
        let theme = syntax_theme(tone);
        let usual = kit_of(choice, &KitEnv::new(false));
        let mut compared = 0;
        for (name, colour) in kinds.iter().filter(|(name, _)| *name != "requirements") {
            let expected = match colour.as_str().unwrap() {
                text if text.starts_with("c.success.fg") => usual.c.success.fg.hex(),
                text if text.starts_with("c.danger.fg") => usual.c.danger.fg.hex(),
                constant_name => constant(constant_name, tone_name)[0].clone(),
            };
            assert_eq!(kind(&theme, name).hex(), expected, "{name} {tone:?}");
            compared += 1;
        }
        assert_eq!(compared, 17);
        // No kind of this Rune revision is left with Rune's own colour.
        let own = SyntaxTheme::neutral(tone == PanelTone::Dark);
        assert_ne!(format!("{theme:?}"), format!("{own:?}"));
    }
}

/// The colour of `#rrggbb`, with or without the opacity.
fn parsed(hex: &str) -> Color {
    let [r, g, b] = [1, 3, 5].map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap());
    Color::srgb_u8(r, g, b)
}

/// The ratio of each entry in both tones against the surface of its panel.
fn assert_ratios(entries: &[&Table]) {
    for entry in entries {
        let name = string(entry, "constant");
        let (constant_name, index) = match name.split_once('[') {
            Some((name, rest)) => (name, rest.trim_end_matches(']').parse().unwrap()),
            None => (name, 0),
        };
        let surface = if name.starts_with("CODE") {
            "CODE_SURFACE"
        } else {
            "TERMINAL_SURFACE"
        };
        let below: Vec<&str> = entry
            .get("below")
            .map_or(vec![], |_| strings(entry, "below"));
        for (tone, _, _) in TONES {
            let hex = |name, index: usize| {
                let hex = constant(name, tone)[index].clone();
                parsed(&hex)
            };
            let ratio = contrast(hex(constant_name, index), hex(surface, 0));
            assert_eq!(
                Some(ratio),
                entry["ratio"][tone].as_float(),
                "{name} {tone}"
            );
            let minimum = entry["minimum"].as_float().unwrap();
            assert_eq!(ratio < minimum, below.contains(&tone), "{name} {tone}");
        }
    }
}

#[test]
fn bco_011_text_is_readable_on_its_panel() {
    let fixture = toml(&path("fixtures/contrast.toml"));
    assert_ratios(&list(&fixture, "text"));
    assert_ratios(&list(&fixture, "quiet"));
    // Lines in a difference view are written in these, on the surface or on a tint of it.
    for (_, tone, _) in TONES {
        let kit = ThemeOptions::new().panel_kit(Panel::Code, tone, &KitEnv::new(false));
        for text in [Syntax::Inserted, Syntax::Deleted] {
            assert!(contrast(syntax_theme(tone).color(text), kit.c.bg_base) >= 4.5);
        }
    }
}

#[cfg(feature = "terminal")]
#[test]
fn bco_007_terminal_output_has_the_brands_sixteen_colours() {
    use rune_theme_projectious::ansi_palette;

    let spec = interfaces();
    let fixture = toml(&path("fixtures/contrast.toml"));
    for (tone_name, tone, _) in TONES {
        let palette = ansi_palette(tone);
        let colours = palette.colors.map(Color::hex).to_vec();
        assert_eq!(colours, constant("TERMINAL_COLOURS", tone_name));
        let text = palette.default_fg;
        let surface = palette.default_bg;
        assert_eq!(text.hex(), constant("TERMINAL_TEXT", tone_name)[0]);
        assert_eq!(surface.hex(), constant("TERMINAL_SURFACE", tone_name)[0]);

        let dim = &fixture["dim"];
        let opacity = dim["opacity"].as_float().unwrap();
        assert_eq!(spec["terminal"]["dim_alpha"].as_float(), Some(opacity));
        assert!((f64::from(palette.dim_alpha) - opacity).abs() < 1e-6);
        let byte =
            |hex: &str, at: usize| f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap());
        let mixed = [1, 3, 5].map(|at| {
            let mixed =
                byte(&text.hex(), at) * opacity + byte(&surface.hex(), at) * (1.0 - opacity);
            format!("{:02x}", mixed.round() as u8)
        });
        let mixed = parsed(&format!("#{}", mixed.concat()));
        let ratio = contrast(mixed, surface);
        assert_eq!(Some(ratio), dim["ratio"][tone_name].as_float());
        assert!(ratio >= dim["minimum"].as_float().unwrap());
    }
}

#[test]
fn bco_015_each_panel_colour_is_in_the_coverage_list() {
    let coverage = toml("docs/token-coverage.toml");
    let mut actual = list(&coverage, "value");
    actual.retain(|entry| string(entry, "path").starts_with("code."));

    let fixture = toml(&path("fixtures/brand-values.toml"));
    let spec = interfaces();
    let entries = list(&spec, "coverage");
    let own = |path: &str| *entries.iter().find(|e| string(e, "path") == path).unwrap();
    let mut expected: Vec<Table> = list(&fixture, "tones")
        .iter()
        .map(|tones| {
            let path = format!("code.{}", string(tones, "name").to_lowercase());
            let token = if path == "code.terminal_colours" {
                own(&path)["token"].clone()
            } else {
                let source = |tone: &str| (tone.to_owned(), tones[tone][0]["source"].clone());
                Value::Table(Table::from_iter(["dark", "light"].map(source)))
            };
            Table::from_iter([
                ("path".to_owned(), path.into()),
                ("origin".to_owned(), "brand".into()),
                ("token".to_owned(), token),
            ])
        })
        .collect();
    let mut dim = own("code.terminal_dim").clone();
    dim.remove("requirements");
    expected.push(dim);
    expected.sort_by_key(|entry| string(entry, "path").to_owned());
    assert_eq!(actual, expected.iter().collect::<Vec<_>>());
}
