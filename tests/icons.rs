//! The icons for applications and in Rune's controls (`icons@v1`: ICO-001 to ICO-004, ICO-010).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use std::collections::BTreeSet;

use common::{APPEARANCES, string, strings, toml};
use rune::{Color, Cx, El, Env, Icon, Runtime, col, icon};
use rune_kit::{Kit, KitEnv};
use rune_theme_projectious::{TABLER_RELEASE, ThemeOptions, icons};
use toml::Table;

fn spec() -> Table {
    toml("docs/specs/icons/v1/interfaces.toml")
}

fn names(style: &str) -> Vec<String> {
    let spec = spec();
    let style = spec[style].as_table().expect("a table");
    let names = strings(style, "names");
    names.into_iter().map(str::to_owned).collect()
}

/// The icon in the constant `NAME` or `NAME_FILLED`, which the generator derives from its name.
fn constant(name: &str) -> &'static Icon {
    let name = name.to_ascii_lowercase().replace('_', "-");
    icons::by_name(&name).unwrap_or_else(|| panic!("no icon {name}"))
}

#[test]
fn all_has_every_icon_of_the_specification_once_in_order() {
    let filled = names("filled").into_iter().map(|n| format!("{n}-filled"));
    let expected: Vec<String> = names("outline").into_iter().chain(filled).collect();
    let actual: Vec<&str> = icons::all().iter().map(|icon| icon.name).collect();
    assert_eq!(actual, expected);
    assert_eq!(actual.iter().collect::<BTreeSet<_>>().len(), 138);
}

#[test]
fn constants_are_the_icons_of_their_names() {
    for (constant, name) in [
        (&icons::CHART_CANDLE, "chart-candle"),
        (&icons::X, "x"),
        (&icons::MENU_2, "menu-2"),
        (&icons::CARET_DOWN_FILLED, "caret-down-filled"),
    ] {
        assert_eq!(constant.name, name);
        assert!(std::ptr::eq(constant, icons::by_name(name).expect("known")));
    }
    assert!(icons::by_name("no-such-icon").is_none());
    assert!(icons::by_name("").is_none());
    let release = spec();
    let source = release["snapshot"]["source"].as_table().expect("a table");
    assert_eq!(TABLER_RELEASE, string(source, "tag"));
}

/// The `d` of each path in a text of SVG.
fn drawings(svg: &str) -> Vec<&str> {
    svg.split(" d=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn each_icon_has_the_paths_of_its_tabler_file_and_the_drawing_of_its_style() {
    for icon in icons::all() {
        let (folder, name, start) = match icon.name.strip_suffix("-filled") {
            Some(name) => ("filled", name, "<g fill=\"currentColor\"><path"),
            None => (
                "outline",
                icon.name,
                "<g fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" \
                 stroke-linecap=\"round\" stroke-linejoin=\"round\"><path",
            ),
        };
        let file = common::text(&format!("brand/icons/{folder}/{name}.svg"));
        assert_eq!(drawings(icon.body), drawings(&file), "{}", icon.name);
        assert!(icon.body.starts_with(start), "{}", icon.body);
        assert_eq!(icon.view, 24.0);
    }
}

#[test]
fn every_control_sign_is_the_icon_of_the_specification() {
    for (_, choice) in APPEARANCES {
        for increased in [false, true] {
            let env = KitEnv::new(false).increased_contrast(increased);
            let kit = ThemeOptions::new().with_appearance(choice).kit(&env);
            let g = &kit.glyph;
            let fields = [
                ("check", g.check),
                ("check_small", g.check_small),
                ("chevron_down", g.chevron_down),
                ("chevron_up", g.chevron_up),
                ("caret_right", g.caret_right),
                ("triangle_down", g.triangle_down),
                ("triangle_right", g.triangle_right),
                ("close", g.close),
                ("clear", g.clear),
                ("copy", g.copy),
                ("search", g.search),
                ("lock", g.lock),
                ("eye", g.eye),
                ("eye_off", g.eye_off),
                ("circle_x", g.circle_x),
                ("dash", g.dash),
            ];
            let spec = spec();
            let glyphs = spec["glyph"].as_table().expect("a table");
            assert_eq!(glyphs.len() - 1, fields.len(), "all but `requirements`");
            for (field, icon) in fields {
                assert!(
                    std::ptr::eq(icon, constant(string(glyphs, field))),
                    "{field}"
                );
            }
        }
    }
}

struct Sheet {
    kit: Kit,
}

fn sheet(state: &Sheet, _: &mut Cx<Sheet>) -> El {
    let ink = state.kit.c.text_base;
    let icons = icons::all().iter().copied();
    let shown = icons.map(|i| icon(i, 16.0).key(i.name).color(ink));
    shown.fold(col().fill(state.kit.c.page), El::child)
}

#[test]
fn icons_take_the_colour_of_their_element_in_each_appearance() {
    for (_, choice) in APPEARANCES {
        let kit = common::kit(choice);
        let ink = kit.c.text_base.hex();
        let mut app = Runtime::new(Sheet { kit }, sheet, (100.0, 2400.0), Env::new(false, 1.0));
        app.frame(0.0);
        let elements = app.elements();
        for icon in icons::all() {
            let element = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(icon.name));
            let element = element.unwrap_or_else(|| panic!("{} is shown", icon.name));
            assert_eq!(element.text_color.map(Color::hex).as_deref(), Some(&*ink));
        }
    }
}
