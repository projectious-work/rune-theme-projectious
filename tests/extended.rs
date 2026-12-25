//! The values for rune-kit-extended (`extended-values@v1`: EXV-005 to EXV-008, EXV-010, EXV-011)
//! and its colours of charts (`chart-colours@v2`: CHC-010, CHC-011).

#![cfg(feature = "charts")]
#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use common::{APPEARANCES, contrast, kit, list, string, strings, toml};
use rune::{Color, Easing, Shadow};
use rune_kit::{Kit, KitEnv, KitExt as _};
use rune_kit_extended::view::tokens::{
    ChartTokens, Design, DocumentTokens, FontPurpose, GraphTokens, GridTokens, PatternTokens,
    PlanningTokens, TypeStyle,
};
use rune_theme_projectious::ThemeOptions;
use toml::Table;

fn spec(file: &str) -> Table {
    toml(&format!("docs/specs/extended-values/v1/{file}"))
}

fn design(kit: &Kit) -> &Design {
    let design = kit.ext_override::<Design>();
    design.expect("the theme attaches the design layer")
}

/// The numbers of a `[[list]]` of the fixture.
fn numbers(name: &str) -> Vec<f32> {
    let fixture = spec("fixtures/brand-values.toml");
    let lists = list(&fixture, "list");
    let entry = lists.iter().find(|entry| string(entry, "name") == name);
    let places = list(entry.unwrap_or_else(|| panic!("no {name}")), "places");
    let number = |place: &&Table| place["value"].as_float().expect("a number") as f32;
    places.iter().map(number).collect()
}

/// The colour of a `[[colour]]` of the fixture in an appearance.
fn level_colour(name: &str, appearance: &str) -> String {
    let fixture = spec("fixtures/brand-values.toml");
    let colours = list(&fixture, "colour");
    let entry = colours.iter().find(|entry| string(entry, "name") == name);
    let value = entry.expect("the colour")[appearance]["value"].as_str();
    format!("{}ff", value.expect("a text"))
}

#[test]
fn the_type_scale_is_the_brands() {
    for (_, choice) in APPEARANCES {
        let kit = kit(choice);
        let text = design(&kit).text;
        use FontPurpose::{Body, Code, Heading};
        for (name, style, family) in [
            ("DISPLAY", text.display, Heading),
            ("H1", text.h1, Heading),
            ("H2", text.h2, Heading),
            ("H3", text.h3, Heading),
            ("H4", text.h4, Heading),
            ("H5", text.h5, Heading),
            ("BODY_LARGE", text.body_large, Body),
            ("BODY", text.body, Body),
            ("CAPTION", text.caption, Body),
            ("OVERLINE", text.overline, Body),
            ("CODE", text.code, Code),
        ] {
            let values = numbers(&format!("TYPE_{name}"));
            let expected = TypeStyle {
                size: values[0],
                weight: values[1],
                line_height: values[0] * values[2],
                letter_spacing: 0.0,
                family,
            };
            assert_eq!(style, expected, "{name}");
        }
        assert_eq!(text.families, Design::derive(&kit).text.families);
        assert_eq!(text.families.heading, kit.ty.ui_medium.family);
    }
}

#[test]
fn distances_breakpoints_and_motion_are_the_brands_and_the_rest_is_neutral() {
    for (_, choice) in APPEARANCES {
        let kit = kit(choice);
        let design = design(&kit);
        let s = design.space;
        let steps = [s.s1, s.s2, s.s3, s.s4, s.s5, s.s6, s.s7, s.s8, s.s9];
        assert_eq!(steps[..], numbers("SPACING"));
        let b = design.breakpoint;
        assert_eq!(
            [b.small, b.medium, b.large, b.wide][..],
            numbers("BREAKPOINTS")
        );
        let m = design.motion;
        assert_eq!(
            [m.micro, m.standard, m.expand, m.page],
            [0.1, 0.2, 0.3, 0.4]
        );
        assert_eq!(m.enter, Easing::cubic(0.33, 1.0, 0.68, 1.0));
        assert_eq!(m.leave, Easing::cubic(0.32, 0.0, 0.67, 0.0));

        // What has no brand value is what Extended derives from the same Kit.
        let neutral = Design::derive(&kit);
        let mut others = design.clone();
        others.text = neutral.text;
        others.breakpoint = neutral.breakpoint;
        others.motion = neutral.motion;
        others.level = neutral.level.clone();
        let (own, derived) = (&mut others.space, neutral.space);
        [own.s1, own.s2, own.s3, own.s4, own.s5] =
            [derived.s1, derived.s2, derived.s3, derived.s4, derived.s5];
        [own.s6, own.s7, own.s8, own.s9] = [derived.s6, derived.s7, derived.s8, derived.s9];
        assert_eq!(others, neutral);
        // The neutral rules keep the brand's edge, quiet text and focus, because those are readable.
        assert_eq!(design.state.control_edge, kit.c.border_weak);
        assert_eq!(design.state.text_quiet, kit.c.text_muted);
        assert_eq!(design.state.focus, kit.c.border_focus);
    }
}

#[test]
fn each_level_has_the_surface_edge_and_shadow_of_its_appearance() {
    for (index, (name, choice)) in APPEARANCES.into_iter().enumerate() {
        for increased in [false, true] {
            let env = KitEnv::new(false).increased_contrast(increased);
            let kit = ThemeOptions::new().with_appearance(choice).kit(&env);
            let plain = common::kit(choice);
            let level = &design(&kit).level;
            assert_eq!(level[0].surface, plain.c.page);
            assert_eq!(level[1].surface, plain.c.layer_01);
            assert_eq!(level[2].surface.hex(), level_colour("LEVEL_FLOATING", name));
            assert_eq!(level[3].surface.hex(), level_colour("LEVEL_DIALOG", name));

            let e = &kit.elevation;
            let shadows = [&vec![], &e.raised, &e.floating, &e.overlay];
            assert_eq!(level.each_ref().map(|level| &level.shadow), shadows);

            assert!(level[0].rim.is_empty());
            for (level, rim) in level[1..].iter().zip(["CARD", "FLOATING", "DIALOG"]) {
                let opacity = numbers(&format!("RIM_{rim}"))[index];
                let edge = Shadow {
                    y: 1.0,
                    color: kit.c.white.alpha(opacity),
                    inset: true,
                    ..Shadow::default()
                };
                let expected = if opacity > 0.0 { vec![edge] } else { vec![] };
                assert_eq!(level.rim, expected, "{name} {rim}");
            }
        }
    }
}

#[test]
fn the_kit_has_the_layer_and_the_chart_colours_and_nothing_else_attached() {
    for (_, choice) in APPEARANCES {
        for bits in 0..16_u8 {
            let env = KitEnv::new(bits & 1 != 0)
                .srgb_blend(bits & 2 != 0)
                .increased_contrast(bits & 4 != 0)
                .touch_controls(bits & 8 != 0);
            let mut kit = ThemeOptions::new().with_appearance(choice).kit(&env);
            assert!(format!("{kit:?}").contains("KitExtensions { len: 2 }"));
            assert!(kit.remove_ext::<Design>());
            assert!(kit.remove_ext::<ChartTokens>());
            assert!(format!("{kit:?}").contains("KitExtensions { len: 0 }"));
        }
    }
}

/// The colours at a path of `fixtures/contrast.toml`; a list of series has several.
fn colours(kit: &Kit, path: &str) -> Vec<Color> {
    let (pattern, grid) = (kit.ext::<PatternTokens>(), kit.ext::<GridTokens>());
    let (chart, plan) = (kit.ext::<ChartTokens>(), kit.ext::<PlanningTokens>());
    let (document, graph) = (kit.ext::<DocumentTokens>(), kit.ext::<GraphTokens>());
    let level = |index: usize| design(kit).level[index].surface;
    let colour = match path {
        "page" => kit.c.bg_base,
        "surface" => kit.c.layer_01,
        "c.text_base" => kit.c.text_base,
        "Design.level.page" => level(0),
        "Design.level.card" => level(1),
        "Design.level.floating" => level(2),
        "Design.level.dialog" => level(3),
        "PatternTokens.section_label" => pattern.section_label,
        "PatternTokens.step_done" => pattern.step_done,
        "PatternTokens.step_current" => pattern.step_current,
        "PatternTokens.step_upcoming" => pattern.step_upcoming,
        "PatternTokens.step_error" => pattern.step_error,
        "GridTokens.header_bg" => grid.header_bg,
        "GridTokens.header_text" => grid.header_text,
        "GridTokens.focus" => grid.focus,
        "GridTokens.pending" => grid.pending,
        "GridTokens.error" => grid.error,
        "GridTokens.pinned_edge" => grid.pinned_edge,
        "GridTokens.total_bg" => grid.total_bg,
        "ChartTokens.series" => return chart.series.to_vec(),
        "ChartTokens.background" => chart.background,
        "ChartTokens.axis" => chart.axis,
        "ChartTokens.label" => chart.label,
        "ChartTokens.sequential_high" => chart.sequential_high,
        "ChartTokens.gain" => chart.gain,
        "ChartTokens.loss" => chart.loss,
        "ChartTokens.crosshair" => chart.crosshair,
        "ChartTokens.selection" => chart.selection,
        "PlanningTokens.working" => plan.working,
        "PlanningTokens.non_working" => plan.non_working,
        "PlanningTokens.label" => plan.label,
        "PlanningTokens.task" => plan.task,
        "PlanningTokens.summary" => plan.summary,
        "PlanningTokens.milestone" => plan.milestone,
        "PlanningTokens.baseline" => plan.baseline,
        "PlanningTokens.open" => plan.open,
        "PlanningTokens.dependency" => plan.dependency,
        "PlanningTokens.today" => plan.today,
        "DocumentTokens.outline_text" => document.outline_text,
        "DocumentTokens.outline_current" => document.outline_current,
        "DocumentTokens.outline_marker" => document.outline_marker,
        "DocumentTokens.search_match" => document.search_match,
        "DocumentTokens.search_current" => document.search_current,
        "DocumentTokens.embed_error" => document.embed_error,
        "GraphTokens.node_bg" => graph.node_bg,
        "GraphTokens.node_border" => graph.node_border,
        "GraphTokens.group_bg" => graph.group_bg,
        "GraphTokens.edge" => graph.edge,
        "GraphTokens.edge_label" => graph.edge_label,
        "GraphTokens.highlight" => graph.highlight,
        "GraphTokens.error" => graph.error,
        _ => panic!("unknown colour {path}"),
    };
    vec![colour]
}

#[test]
fn every_pair_reaches_its_minimum() {
    let fixture = spec("fixtures/contrast.toml");
    for (name, choice) in APPEARANCES {
        let kit = kit(choice);
        for pair in list(&fixture, "pair") {
            let minimum = pair["minimum"].as_float().expect("a number");
            for field in strings(pair, "fields") {
                for ground in strings(pair, "on") {
                    for (colour, below) in colours(&kit, field)
                        .into_iter()
                        .zip(colours(&kit, ground).into_iter().cycle())
                    {
                        let ratio = contrast(colour, below);
                        assert!(ratio >= minimum, "{name}: {field} on {ground}: {ratio}");
                    }
                }
            }
        }
    }
}

fn is_extended(entry: &Table) -> bool {
    ["path", "target", "against"]
        .iter()
        .filter_map(|key| entry.get(*key)?.as_str())
        .any(|name| name.starts_with("extended."))
}

#[test]
fn the_coverage_list_has_exactly_the_entries_of_the_specifications() {
    let (coverage, interfaces) = (toml("docs/token-coverage.toml"), spec("interfaces.toml"));
    let entries = |name| {
        let all = list(&coverage, name).into_iter().filter(|e| is_extended(e));
        all.cloned().collect::<Vec<Table>>()
    };
    let sorted = |mut entries: Vec<Table>, key: &str| {
        entries.sort_by_key(|entry| string(entry, key).to_owned());
        entries
    };
    let charts = toml("docs/specs/chart-colours/v2/interfaces.toml");
    let specifications = [&interfaces, &charts].into_iter();
    let values = specifications.flat_map(|spec| list(spec, "coverage"));
    let values: Vec<Table> = values.cloned().collect();
    assert_eq!(entries("value"), sorted(values, "path"));

    let resolved = charts["resolved"]["deviation"].as_str();
    let mut known: Vec<Table> = list(&interfaces, "deviation")
        .into_iter()
        .cloned()
        .collect();
    known.retain(|deviation| Some(string(deviation, "target")) != resolved);

    let mut deviations = entries("deviation");
    for deviation in &mut deviations {
        let effect = deviation.remove("effect");
        assert!(effect.is_some_and(|text| text.as_str().is_some_and(|text| !text.is_empty())));
    }
    assert_eq!(deviations, sorted(known, "target"));
}

#[test]
fn quiet_text_on_a_floating_surface_has_the_recorded_ratio() {
    let interfaces = spec("interfaces.toml");
    let deviations = list(&interfaces, "deviation");
    let known = deviations.iter().find(|d| d.contains_key("against"));
    let known = known.expect("the deviation of the floating surface");
    for (name, choice) in APPEARANCES {
        let kit = kit(choice);
        let ratio = contrast(kit.c.text_muted, design(&kit).level[2].surface);
        assert_eq!(Some(ratio), known["ratio"][name].as_float(), "{name}");
        assert_eq!(ratio < 4.5, strings(known, "appearances").contains(&name));
    }
}
