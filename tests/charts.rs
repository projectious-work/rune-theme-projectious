//! The colours of charts (`chart-colours@v2`: CHC-001 to CHC-006).

#![cfg(feature = "charts")]
#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use common::{APPEARANCES, contrast, strings, toml};
use rune::Color;
use rune_kit::{Kit, KitEnv, KitExt as _};
use rune_kit_extended::view::tokens::ChartTokens;
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};
use toml::{Table, Value};

fn palette(appearance: &str) -> Table {
    let fixture = toml("docs/specs/chart-colours/v2/fixtures/palette.toml");
    fixture[appearance].as_table().expect("a table").clone()
}

fn kit(choice: AppearanceChoice, increased: bool) -> Kit {
    let env = KitEnv::new(false).increased_contrast(increased);
    ThemeOptions::new().with_appearance(choice).kit(&env)
}

/// The series, then gain and loss.
fn data_colours(chart: &ChartTokens) -> Vec<Color> {
    let mut colours = chart.series.to_vec();
    colours.extend([chart.gain, chart.loss]);
    colours
}

fn floor(number: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (number * scale).floor() / scale
}

#[test]
fn the_kit_has_the_palette_and_derives_the_rest_also_with_increased_contrast() {
    for (name, choice) in APPEARANCES {
        let palette = palette(name);
        let mut expected = strings(&palette, "series");
        expected.extend(["gain", "loss"].map(|key| palette[key].as_str().expect("a colour")));
        for increased in [false, true] {
            let kit = kit(choice, increased);
            let chart = kit.ext_override::<ChartTokens>().expect("attached").clone();
            let actual: Vec<String> = data_colours(&chart).iter().map(|c| c.hex()).collect();
            let expected: Vec<String> = expected.iter().map(|c| format!("{c}ff")).collect();
            assert_eq!(actual, expected, "{name}");

            let derived = ChartTokens {
                series: chart.series,
                gain: chart.gain,
                loss: chart.loss,
                sequential_high: chart.series[0],
                diverging_low: chart.series[1],
                diverging_high: chart.series[0],
                ..ChartTokens::derive(&kit)
            };
            assert_eq!(chart, derived, "{name}");
        }
    }
}

#[test]
fn each_colour_has_the_contrast_of_the_fixture_and_at_least_three() {
    for (name, choice) in APPEARANCES {
        let (palette, kit) = (palette(name), kit(choice, false));
        let colours = data_colours(&kit.ext::<ChartTokens>());
        for (key, ground) in [
            ("contrast_page", kit.c.page),
            ("contrast_surface", kit.c.layer_01),
        ] {
            let ratios: Vec<f64> = colours.iter().map(|c| contrast(*c, ground)).collect();
            assert!(
                ratios.iter().all(|ratio| *ratio >= 3.0),
                "{name}: {ratios:?}"
            );
            let expected = palette[key].as_array().expect("a list").iter();
            let expected: Vec<f64> = expected.filter_map(Value::as_float).collect();
            assert_eq!(ratios, expected, "{name}: {key}");
        }
    }
}

type Matrix = [[f64; 3]; 3];
/// Machado, Oliveira and Fernandes (2009), severity 1.0, on linear RGB; the first is normal sight.
const SIGHT: [(&str, Matrix); 3] = [
    (
        "normal",
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ),
    (
        "protan",
        [
            [0.152_286, 1.052_583, -0.204_868],
            [0.114_503, 0.786_281, 0.099_216],
            [-0.003_882, -0.048_116, 1.051_998],
        ],
    ),
    (
        "deutan",
        [
            [0.367_322, 0.860_646, -0.227_968],
            [0.280_085, 0.672_501, 0.047_413],
            [-0.011_820, 0.042_940, 0.968_881],
        ],
    ),
];

fn times(matrix: &Matrix, [x, y, z]: [f64; 3]) -> [f64; 3] {
    matrix.map(|[a, b, c]| a * x + b * y + c * z)
}

/// The place of a colour in OKLab, as a person with this sight sees it.
fn oklab(colour: Color, sight: &Matrix) -> [f64; 3] {
    let hex = colour.hex();
    let linear = [1, 3, 5].map(|start| {
        let byte = u8::from_str_radix(&hex[start..start + 2], 16).expect("two digits");
        let value = f64::from(byte) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    let seen = times(sight, linear).map(|part| part.clamp(0.0, 1.0));
    let cones = times(
        &[
            [0.412_221_470_8, 0.536_332_536_3, 0.051_445_994_5],
            [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
            [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
        ],
        seen,
    );
    times(
        &[
            [0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8],
            [1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9],
            [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0],
        ],
        cones.map(f64::cbrt),
    )
}

/// The Euclidean distance in OKLab, times 100.
fn distance(a: Color, b: Color, sight: &Matrix) -> f64 {
    let (a, b) = (oklab(a, sight), oklab(b, sight));
    let squares = a.iter().zip(b).map(|(a, b)| (a - b).powi(2));
    100.0 * squares.sum::<f64>().sqrt()
}

#[test]
fn colours_can_be_told_apart_with_normal_and_with_red_green_blind_sight() {
    for (name, choice) in APPEARANCES {
        let (palette, kit) = (palette(name), kit(choice, false));
        let chart = kit.ext::<ChartTokens>();
        for (sight, matrix) in &SIGHT {
            let normal = *sight == "normal";
            let check = |key: &str, least: f64, minimum: f64| {
                let place = format!("{name}: {key}, {sight}: {least}");
                assert!(least >= minimum, "{place}");
                assert_eq!(
                    Some(floor(least, 1)),
                    palette[key][*sight].as_float(),
                    "{place}"
                );
            };
            let to = |a, b| distance(a, b, matrix);

            let pairs = (0..5).flat_map(|a| (0..a).map(move |b| (a, b)));
            let least = pairs.map(|(a, b)| to(chart.series[a], chart.series[b]));
            let least = least.fold(f64::INFINITY, f64::min);
            check(
                "least_distance_series",
                least,
                if normal { 15.0 } else { 8.0 },
            );

            let both = to(chart.gain, chart.loss);
            check("distance_gain_loss", both, if normal { 15.0 } else { 8.0 });

            let least = chart.series.iter();
            let least = least.flat_map(|s| [to(*s, chart.gain), to(*s, chart.loss)]);
            let least = least.fold(f64::INFINITY, f64::min);
            let minimum = if normal { 12.0 } else { 7.0 };
            check("least_distance_series_to_gain_or_loss", least, minimum);
        }
    }
}

#[test]
fn no_series_has_a_status_colour_or_the_accent() {
    for (name, choice) in APPEARANCES {
        let kit = kit(choice, false);
        let c = &kit.c;
        let states = [&c.success, &c.warning, &c.danger, &c.info];
        let mut reserved = vec![c.icon_accent, c.text_accent, c.bg_accent];
        reserved.extend(states.iter().flat_map(|s| [s.bg, s.fg, s.icon]));
        let reserved: Vec<String> = reserved.into_iter().map(Color::hex).collect();
        for series in kit.ext::<ChartTokens>().series {
            assert!(
                !reserved.contains(&series.hex()),
                "{name}: {}",
                series.hex()
            );
        }
    }
}
