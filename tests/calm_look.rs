//! Selected rows, flat controls and the `Kit` for charts (`calm-look@v2`: CLK-003 to CLK-010, CLK-014).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use common::{APPEARANCES, calm_look, colour, list, string, strings};
use rune::Color;
use rune_kit::{Kit, KitEnv, RadioLook, SwitchLook};
use rune_theme_projectious::values::BrandValues;
use rune_theme_projectious::{
    Appearance, AppearanceChoice, Panel, PanelTone, Preferences, TextSize, ThemeOptions,
};

/// Each preference that changes a `Kit`, alone, and all together.
fn preferences() -> Vec<Preferences> {
    let changes: [fn(&mut Preferences); 4] = [
        |p| p.high_contrast = Some(true),
        |p| p.text_size = Some(TextSize::Double),
        |p| p.loose_text_spacing = true,
        |p| p.reduced_transparency = Some(true),
    ];
    let mut all = Preferences::new();
    let mut list = vec![all];
    for change in changes {
        let mut one = Preferences::new();
        change(&mut one);
        change(&mut all);
        list.push(one);
    }
    list.push(all);
    list
}

/// Every `Kit` that the theme returns for a choice, a preference and an environment, with its options.
fn kits() -> Vec<(ThemeOptions, Kit)> {
    let mut kits = Vec::new();
    for choice in AppearanceChoice::all() {
        for preferences in preferences() {
            let options = ThemeOptions::new()
                .with_appearance(*choice)
                .with_preferences(preferences);
            for bits in 0..8_u8 {
                let env = KitEnv::new(bits & 1 != 0)
                    .srgb_blend(bits & 2 != 0)
                    .increased_contrast(bits & 4 != 0);
                kits.push((options, options.kit(&env)));
                for panel in [Panel::Code, Panel::Terminal] {
                    for tone in [PanelTone::Dark, PanelTone::Light] {
                        kits.push((options, options.panel_kit(panel, tone, &env)));
                    }
                }
            }
        }
    }
    kits
}

/// Red, green and blue of a colour as the screen shows it, 0 to 1.
fn channels(colour: Color) -> [f64; 3] {
    let hex = colour.hex();
    [1, 3, 5].map(|at| {
        let byte = u8::from_str_radix(&hex[at..at + 2], 16).expect("two digits");
        f64::from(byte) / 255.0
    })
}

fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let luminance = |channels: [f64; 3]| {
        let [red, green, blue] = channels.map(|value| {
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn text_on_a_selected_row_is_readable() {
    let fixture = common::toml(&calm_look::path("fixtures/contrast.toml"));
    for (name, choice) in APPEARANCES {
        for high_contrast in [false, true] {
            let env = KitEnv::new(false).increased_contrast(high_contrast);
            let kit = ThemeOptions::new().with_appearance(choice).kit(&env);
            for row in list(&fixture, "selected") {
                let opacity = row["opacity"][usize::from(kit.dark)].as_float();
                let opacity = opacity.expect("a number");
                let tint = channels(colour(&kit, string(row, "tint")));
                let text = channels(colour(&kit, string(row, "foreground")));
                for on in strings(row, "on") {
                    let mut ground = channels(colour(&kit, on));
                    for (below, tint) in ground.iter_mut().zip(tint) {
                        *below += (tint - *below) * opacity;
                    }
                    let ratio = contrast(text, ground);
                    let minimum = row["minimum"].as_float().expect("a number");
                    assert!(ratio >= minimum, "{name} on {on}: {ratio}");
                }
            }
        }
    }
}

#[test]
fn controls_are_flat_and_a_submit_button_darkens_in_every_kit() {
    let hover = rune::color::hex("#b84228").expect("the brand's darker accent");
    for (options, kit) in kits() {
        assert!(kit.c.submit_highlight.a == 0.0, "{options:?}");
        assert_eq!(kit.c.submit_hover, hover, "{options:?}");
        assert_eq!(kit.metrics.switch_look, Some(SwitchLook::flat(&kit)));
        let radio = RadioLook {
            sheen: false,
            dot_depth: false,
            ..RadioLook::kit(&kit)
        };
        assert_eq!(kit.metrics.radio_look, Some(radio), "{options:?}");
    }
}

/// The colours that Rune gives the series of a chart, in its order.
fn series(kit: &Kit) -> [Color; 5] {
    let c = &kit.c;
    [
        c.icon_accent,
        c.success.icon,
        c.warning.icon,
        c.danger.icon,
        c.info.icon,
    ]
}

/// `kit` with the six changed fields of `chart`, so that every other field can be compared.
fn with_chart_fields(kit: &Kit, chart: &Kit) -> Kit {
    let mut kit = kit.clone();
    kit.c.icon_accent = chart.c.icon_accent;
    kit.c.success.icon = chart.c.success.icon;
    kit.c.warning.icon = chart.c.warning.icon;
    kit.c.danger.icon = chart.c.danger.icon;
    kit.c.info.icon = chart.c.info.icon;
    kit.c.border_weak = chart.c.border_weak;
    kit
}

#[test]
fn a_chart_kit_has_the_series_and_grid_of_the_theme_and_every_other_field_of_its_view() {
    let mut kits = kits();
    // Rune's own look, which this theme did not make.
    for dark in [false, true] {
        for choice in AppearanceChoice::all() {
            let options = ThemeOptions::new().with_appearance(*choice);
            kits.push((options, Kit::neutral(dark)));
        }
    }
    for (options, kit) in kits {
        let chart = options.chart_kit(&kit);
        let chosen = options.appearance().resolve(kit.dark);
        let appearance = match (chosen.is_dark() == kit.dark, kit.dark) {
            (true, _) => chosen,
            (false, true) => Appearance::NavyDark,
            (false, false) => Appearance::Light,
        };
        let expected = BrandValues::of(appearance).charts.series;
        assert_eq!(series(&chart), expected, "{options:?}, dark: {}", kit.dark);
        assert_eq!(chart.c.border_weak, kit.c.border_base);
        let others = with_chart_fields(&kit, &chart);
        assert_eq!(format!("{others:?}"), format!("{chart:?}"));
        let twice = options.chart_kit(&chart);
        assert_eq!(format!("{twice:?}"), format!("{chart:?}"));
    }
}

#[test]
fn a_chart_follows_the_system_and_a_dark_panel_in_a_light_window() {
    let light = BrandValues::of(Appearance::Light).charts.series;
    let dark = BrandValues::of(Appearance::NavyDark).charts.series;
    let system = ThemeOptions::new();
    for (is_dark, expected) in [(false, light), (true, dark)] {
        let kit = system.kit(&KitEnv::new(is_dark));
        assert_eq!(series(&system.chart_kit(&kit)), expected);
    }
    let options = ThemeOptions::new().with_appearance(AppearanceChoice::Light);
    let panel = options.panel_kit(Panel::Code, PanelTone::Dark, &KitEnv::new(false));
    assert_eq!(series(&options.chart_kit(&panel)), dark);
}
