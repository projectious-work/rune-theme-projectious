//! The brand's distances in Rune's components (`component-spacing@v1`): the values in the `Kit`, what the
//! components draw with them, and how the mapping gets them.

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use common::{APPEARANCES, list, string, strings, toml};
use rune::runtime::ElementInfo;
use rune::{Cx, El, Env, Runtime, TextEdit, col, text};
use rune_kit::{
    AccordionMetrics, Badge, BadgeMetrics, Callout, CalloutMetrics, Checkbox, CheckboxMetrics,
    DialogMetrics, FieldMetrics, KeybindMetrics, Kit, KitCx, KitEnv, KitTheme, Menu, MenuItem,
    MenuMetrics, PopoverMetrics, PopupRowMetrics, SegmentedMetrics, SelectMetrics, TabStripMetrics,
    TextAreaMetrics, TextInput, root,
};
use rune_theme_projectious::values::BrandValues;
use rune_theme_projectious::{Appearance, ThemeOptions};
use toml::Table;

/// Parts of a field name that mean a distance.
const DISTANCES: [&str; 6] = ["padding", "gap", "inset", "separator", "margin", "spacing"];

type Fields = BTreeMap<String, String>;

fn interfaces() -> Table {
    toml("docs/specs/component-spacing/v1/interfaces.toml")
}

/// The fields of a group with their values as `Debug` text.
fn fields(group: &impl Debug) -> Fields {
    let output = format!("{group:#?}");
    let mut fields = Fields::new();
    let mut last = String::new();
    for line in output.lines().filter(|line| line.starts_with(' ')) {
        let field = line.trim_start();
        let name = field
            .split_once(':')
            .filter(|_| line.len() - field.len() == 4);
        if let Some((name, value)) = name {
            name.clone_into(&mut last);
            fields.insert(last.clone(), value.trim().to_owned());
        } else if let Some(value) = fields.get_mut(&last) {
            value.push_str(field);
        }
    }
    assert!(!fields.is_empty(), "no fields in {output}");
    fields
}

/// Each group of the `Kit` that has a distance, as the theme and as Rune's own function gives it.
fn groups(kit: &Kit) -> [(&'static str, Fields, Fields); 10] {
    fn pair<T: Debug>(
        name: &'static str,
        theme: Option<T>,
        rune: T,
    ) -> (&'static str, Fields, Fields) {
        let theme = theme.unwrap_or_else(|| panic!("{name} is not set"));
        (name, fields(&theme), fields(&rune))
    }
    let m = &kit.metrics;
    [
        pair("metrics.accordion", m.accordion, AccordionMetrics::kit(kit)),
        pair("metrics.badge", m.badge, BadgeMetrics::kit(kit)),
        pair("metrics.callout", m.callout, CalloutMetrics::kit(kit)),
        pair(
            "metrics.checkbox_metrics",
            m.checkbox_metrics,
            CheckboxMetrics::kit(kit),
        ),
        pair("metrics.dialog", m.dialog, DialogMetrics::kit(kit)),
        pair("metrics.field", m.field, FieldMetrics::kit(kit)),
        pair("metrics.keybind", m.keybind, KeybindMetrics::kit(kit)),
        pair("metrics.menu", m.menu, MenuMetrics::kit(kit)),
        pair("metrics.segmented", m.segmented, SegmentedMetrics::kit(kit)),
        pair("metrics.text_area", m.text_area, TextAreaMetrics::kit(kit)),
    ]
}

/// The fields of `[[distance]]`, as paths with their values.
fn specified() -> BTreeMap<String, f64> {
    let interfaces = interfaces();
    let steps = BrandValues::of(Appearance::Light).spacing;
    let entries = list(&interfaces, "distance").into_iter().map(|entry| {
        let path = format!("{}.{}", string(entry, "group"), string(entry, "field"));
        let step = entry["step"].as_integer().expect("a number");
        let value = entry["value"].as_float().expect("a number");
        let brand = steps[usize::try_from(step).expect("a step") - 1];
        assert_eq!(f64::from(brand), value, "{path}");
        (path, value)
    });
    entries.collect()
}

#[test]
fn spa_001_spa_002_only_the_distances_differ_from_rune_and_they_are_steps() {
    let specified = specified();
    for (name, choice) in APPEARANCES {
        for bits in 0..8_u8 {
            let env = KitEnv::new(false)
                .srgb_blend(bits & 1 != 0)
                .increased_contrast(bits & 2 != 0)
                .touch_controls(bits & 4 != 0);
            let kit = ThemeOptions::new().with_appearance(choice).kit(&env);
            let mut found = 0;
            for (group, theme, rune) in groups(&kit) {
                assert!(theme.keys().eq(rune.keys()));
                for (field, value) in theme {
                    let path = format!("{group}.{field}");
                    if let Some(expected) = specified.get(&path) {
                        assert_eq!(
                            value.trim_end_matches(','),
                            format!("{expected:.1}"),
                            "{name}: {path}"
                        );
                        found += 1;
                    } else if !["height", "large_height", "focus_width", "focus_offset"]
                        .map(|field| format!("metrics.field.{field}"))
                        .contains(&path)
                    {
                        assert_eq!(value, rune[&field], "{name}, {env:?}: {path}");
                    }
                }
            }
            assert_eq!(found, specified.len());
        }
    }
}

#[test]
fn spa_007_every_distance_of_rune_is_known() {
    let kit = common::kit(APPEARANCES[0].1);
    let mut names = BTreeSet::new();
    let others = [
        ("metrics.popover", fields(&PopoverMetrics::kit(&kit))),
        ("metrics.popup_row", fields(&PopupRowMetrics::kit(&kit))),
        ("metrics.select", fields(&SelectMetrics::kit(&kit))),
        ("metrics.tab_strip", fields(&TabStripMetrics::kit(&kit))),
        // The fields of `Kit::metrics` itself.
        ("metrics", fields(&kit.metrics)),
    ];
    let groups = groups(&kit).map(|(group, _, rune)| (group, rune));
    for (group, fields) in groups.into_iter().chain(others) {
        for field in fields.keys() {
            if DISTANCES.iter().any(|part| field.contains(part)) {
                names.insert(format!("{group}.{field}"));
            }
        }
    }
    let interfaces = interfaces();
    let zero = interfaces["zero"].as_table().expect("a table");
    let mut known: BTreeSet<String> = specified().into_keys().collect();
    known.extend(strings(zero, "fields").into_iter().map(str::to_owned));
    // Where the arrow of a popover stands, no padding.
    known.insert("metrics.popover_arrow_inset".to_owned());
    assert_eq!(names, known);

    // A new group has to be looked at too.
    let looked_at = [
        "accordion",
        "badge",
        "button",
        "callout",
        "checkbox",
        "checkbox_metrics",
        "dialog",
        "disclosure_header_height",
        "divider_thickness",
        "field",
        "fill_fields",
        "focus_ring",
        "hour_cycle",
        "icon_button",
        "icon_button_look",
        "image_zoom",
        "increased_contrast",
        "keybind",
        "menu",
        "popover",
        "popover_arrow_inset",
        "popup_backdrop",
        "popup_row",
        "progress",
        "radio_look",
        "segmented",
        "segmented_look",
        "select",
        "standard_switch",
        "switch",
        "switch_look",
        "tab_strip",
        "text_area",
        "text_area_min_height",
        "text_scale",
        "touch_controls",
    ];
    assert!(fields(&kit.metrics).keys().eq(looked_at));
}

#[test]
fn spa_003_the_mapping_states_no_distance_as_a_number() {
    let mapping = common::text("src/mapping.rs");
    let (_, body) = mapping.split_once("fn distances(").expect("the function");
    let (body, _) = body.split_once("\n}").expect("its end");
    assert!(body.contains("brand::SPACING") && body.contains("MenuMetrics"));
    assert!(!body.contains(|c: char| c.is_ascii_digit()), "{body}");
}

struct App {
    theme: KitTheme,
    edit: TextEdit,
}

fn components(app: &App, cx: &mut Cx<App>) -> El {
    cx.with_kit(&app.theme, |cx| {
        let kit = cx.kit();
        let mut layer = Vec::new();
        let menu = |key: &str| {
            Menu::new(key)
                .trigger(text(key))
                .item(MenuItem::new("Open").key(format!("{key}-item")))
                .open(true)
        };
        let page = col()
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(100.0)
            .items_start()
            .child(menu("menu").build(&kit, &mut layer))
            .child(menu("wide").padding(12.0).build(&kit, &mut layer))
            .child(
                Checkbox::new(false)
                    .label("Agree")
                    .build(&kit)
                    .key("checkbox"),
            )
            .child(
                Checkbox::new(false)
                    .label("Agree")
                    .gap(24.0)
                    .build(&kit)
                    .key("own-gap"),
            )
            .child(Badge::new("New").build(&kit).key("badge"))
            .child(Callout::info().title("Notice").build(&kit).key("callout"))
            .child(
                TextInput::new(&app.edit)
                    .label("Name")
                    .on_edit(|app: &mut App| &mut app.edit)
                    .build(&kit)
                    .key("field"),
            );
        root(page, layer)
    })
}

/// The components in a window, once at this text size.
fn drawn(text_scale: f32) -> Vec<ElementInfo> {
    let app = App {
        theme: ThemeOptions::new().kit_theme().with_text_scale(text_scale),
        edit: TextEdit::new("Ada"),
    };
    let mut runtime = Runtime::new(app, components, (800.0, 1600.0), Env::default());
    for _ in 0..60 {
        runtime.frame(1.0 / 60.0);
    }
    runtime.elements()
}

/// The rectangle of the element `key` inside the element `parent`.
fn rect(elements: &[ElementInfo], parent: &str, key: &str) -> [f32; 4] {
    let mut inside = elements.iter().filter(|element| {
        element.key.as_deref() == Some(key) && element.path.split('/').any(|part| part == parent)
    });
    let element = inside.next();
    element
        .unwrap_or_else(|| {
            let paths: Vec<_> = elements.iter().map(|element| &element.path).collect();
            panic!("no {key} in {parent}: {paths:#?}")
        })
        .rect
}

#[test]
fn spa_001_spa_004_components_draw_the_distances_and_an_own_one_wins() {
    for text_scale in [1.0, 2.0] {
        let elements = drawn(text_scale);
        let near = |actual: f32, expected: f32, what: &str| {
            assert!(
                (actual - expected).abs() < 0.6,
                "{what} at {text_scale}: {actual}, not {expected}"
            );
        };
        for (checkbox, gap) in [("checkbox", 8.0), ("own-gap", 24.0)] {
            let [x, _, width, _] = rect(&elements, checkbox, "control");
            near(
                rect(&elements, checkbox, "content")[0] - x - width,
                gap,
                checkbox,
            );
        }
        let [x, _, width, height] = rect(&elements, "badge", "badge");
        let label = rect(&elements, "badge", "label");
        near(label[0] - x, 8.0, "badge");
        near(x + width - label[0] - label[2], 8.0, "badge");
        assert!(
            label[3] <= height + 4.0,
            "badge at {text_scale}: {label:?} in {height}"
        );

        let callout = rect(&elements, "callout", "callout");
        let (icon, body) = (
            rect(&elements, "callout", "icon"),
            rect(&elements, "callout", "body"),
        );
        near(icon[0] - callout[0], 13.0, "callout with its border");
        near(icon[1] - callout[1], 9.0, "callout with its border");
        near(body[0] - icon[0] - icon[2], 8.0, "callout");

        let field = rect(&elements, "field", "field");
        near(
            rect(&elements, "field", "input")[0] - field[0],
            12.0,
            "field",
        );

        for (menu, padding) in [("menu", 4.0), ("wide", 12.0)] {
            let rows = rect(&elements, &format!("{menu}-menu"), "rows");
            let item = rect(&elements, "rows", &format!("{menu}-item"));
            near(item[0] - rows[0], padding, menu);
            near(item[1] - rows[1], padding, menu);
        }
    }
}
