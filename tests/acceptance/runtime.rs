//! TFN-015 to TFN-017 and TFN-029 in Rune's headless runtime: journeys F1.2, F2 and F3.4.
//!
//! Rune itself fades the colours that it paints when a view changes them. "The next frame shows
//! the new appearance" is therefore tested on the `Kit` that the next frame's view reads, and on
//! the painted colours once Rune's fade is over.

use std::cell::Cell;

use rune::runtime::ElementInfo;
use rune::{
    Color, Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, TextEdit, col, el, row, text,
};
use rune_kit::{Button, Kit, KitCx, KitTheme, TextInput};
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

use crate::kit::{Brand, brand_values};

const FRAME: f64 = 1.0 / 60.0;
const LIGHT: usize = 0;
const NAVY: usize = 1;
const DEEP: usize = 2;

struct App {
    theme: KitTheme,
    edit: TextEdit,
    /// The page colour and `Kit::dark` that the last run of the view read.
    read: Cell<Option<(Color, bool)>>,
}

fn app(choice: AppearanceChoice) -> App {
    App {
        theme: ThemeOptions::new().with_appearance(choice).kit_theme(),
        edit: TextEdit::new("typed text"),
        read: Cell::new(None),
    }
}

/// The view of TFN-026 without its controls: a text field and a list of 50 rows that scrolls.
fn list_and_field(app: &App, cx: &mut Cx<App>) -> El {
    cx.with_kit(&app.theme, |cx| {
        let kit = cx.kit();
        app.read.set(Some((kit.c.page, kit.dark)));
        let rows = (0..50).map(|index| {
            text(format!("Row {index}"))
                .key(format!("row-{index}"))
                .h(24.0)
                .color(kit.c.text_base)
        });
        col()
            .key("page")
            .w_full()
            .h_full()
            .padding(16.0)
            .gap(16.0)
            .fill(kit.c.page)
            .child(
                TextInput::new(&app.edit)
                    .label("Name")
                    .on_edit(|app: &mut App| &mut app.edit)
                    .build(&kit)
                    .key("field"),
            )
            .child(
                col()
                    .key("list")
                    .size(240.0, 160.0)
                    .fill(kit.c.layer_01)
                    .radius(kit.radius.lg)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .children(rows),
            )
    })
}

fn element<S: 'static>(runtime: &Runtime<S>, key: &str) -> ElementInfo {
    runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no element {key}"))
}

fn brand_hex(path: &str, appearance: usize) -> String {
    let value = brand_values().into_iter().find(|value| value.path == path);
    match &value.expect("a brand value").values[appearance] {
        Brand::Colour(hex) => format!("{hex}ff"),
        Brand::Radius(_) => panic!("{path} is a colour"),
    }
}

/// The state that a change of appearance must keep.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    scrolled: [f32; 2],
    row: [f32; 4],
    focused: Option<String>,
    range: Option<[usize; 2]>,
    text: Option<String>,
}

fn kept(runtime: &Runtime<App>) -> Kept {
    let row = element(runtime, "row-20");
    let focused = runtime.elements().into_iter().find(|other| other.focused);
    Kept {
        scrolled: row.scrolled,
        row: row.rect,
        range: focused.as_ref().and_then(|focused| focused.edit_range),
        text: focused.as_ref().and_then(|focused| focused.text.clone()),
        focused: focused.map(|focused| focused.path),
    }
}

/// Runs one frame and asserts that it has the appearance and kept the state.
#[track_caller]
fn assert_next_frame(runtime: &mut Runtime<App>, appearance: usize, before: &Kept) {
    runtime.state.read.set(None);
    runtime.frame(FRAME);
    let (page, dark) = runtime.state.read.get().expect("the view ran");
    assert_eq!(page.hex(), brand_hex("c.page", appearance));
    assert_eq!(dark, appearance != LIGHT);
    assert_eq!(&kept(runtime), before);

    for _ in 0..120 {
        runtime.frame(FRAME);
    }
    let fill = |key: &str| element(runtime, key).fill.hex();
    assert_eq!(fill("page"), brand_hex("c.page", appearance));
    assert_eq!(fill("list"), brand_hex("c.layer_01", appearance));
    let ink = element(runtime, "row-20").text_color.expect("a text");
    assert_eq!(ink.hex(), brand_hex("c.text_base", appearance));
    assert_eq!(&kept(runtime), before);
}

/// A running application with the field focused and the list scrolled (F2.1).
fn scrolled_and_focused(choice: AppearanceChoice, system_dark: bool) -> (Runtime<App>, Kept) {
    let env = Env::new(system_dark, 1.0);
    let mut runtime = Runtime::new(app(choice), list_and_field, (320.0, 280.0), env);
    runtime.frame(0.0);
    runtime.click("field");
    let [x, y, width, height] = element(&runtime, "list").rect;
    runtime.wheel(x + width / 2.0, y + height / 2.0, -400.0);
    for _ in 0..120 {
        runtime.frame(FRAME);
    }
    let kept = kept(&runtime);
    assert!(
        kept.scrolled[1].abs() > 100.0,
        "the list scrolled: {kept:?}"
    );
    let focused = kept.focused.as_deref().expect("a focused element");
    assert!(
        focused.contains("field"),
        "the field has the focus: {kept:?}"
    );
    (runtime, kept)
}

fn choose(runtime: &mut Runtime<App>, choice: AppearanceChoice) {
    runtime.update(|app, _| {
        app.theme = ThemeOptions::new().with_appearance(choice).kit_theme();
    });
}

#[test]
fn tfn_016_f2_3_replacing_the_theme_keeps_scroll_position_and_focus() {
    let (mut runtime, kept) = scrolled_and_focused(AppearanceChoice::Light, false);
    for (choice, appearance) in [
        (AppearanceChoice::Light, LIGHT),
        (AppearanceChoice::NavyDark, NAVY),
        (AppearanceChoice::DeepDark, DEEP),
        (AppearanceChoice::System, LIGHT),
        (AppearanceChoice::DeepDark, DEEP),
        (AppearanceChoice::Light, LIGHT),
    ] {
        choose(&mut runtime, choice);
        assert_next_frame(&mut runtime, appearance, &kept);
    }
}

#[test]
fn tfn_017_f2_2_the_system_choice_follows_the_system() {
    let (mut runtime, kept) = scrolled_and_focused(AppearanceChoice::System, false);
    for (dark, appearance) in [(true, NAVY), (false, LIGHT), (true, NAVY)] {
        runtime.set_system_dark(dark);
        assert_next_frame(&mut runtime, appearance, &kept);
    }
}

#[test]
fn tfn_007_f2_5_an_explicit_choice_ignores_the_system() {
    let (mut runtime, kept) = scrolled_and_focused(AppearanceChoice::System, true);
    choose(&mut runtime, AppearanceChoice::DeepDark);
    assert_next_frame(&mut runtime, DEEP, &kept);
    runtime.set_system_dark(false);
    assert_next_frame(&mut runtime, DEEP, &kept);
    choose(&mut runtime, AppearanceChoice::Light);
    runtime.set_system_dark(true);
    assert_next_frame(&mut runtime, LIGHT, &kept);
}

/// One themed panel between two elements outside it.
fn panel(app: &App, cx: &mut Cx<App>) -> El {
    let swatch = |key: &'static str, kit: &Kit| {
        el().key(key)
            .size(40.0, 40.0)
            .fill(kit.c.page)
            .radius(kit.radius.md)
            .child(
                text("text")
                    .key(format!("{key}-text"))
                    .color(kit.c.text_base),
            )
    };
    let before = swatch("before", &cx.kit());
    let inside = cx.with_kit(&app.theme, |cx| swatch("inside", &cx.kit()));
    let after = swatch("after", &cx.kit());
    row().child(before).child(inside).child(after)
}

#[test]
fn tfn_029_f1_2_a_scoped_theme_leaves_the_rest_neutral() {
    for (dark, choice, appearance) in [
        (false, AppearanceChoice::System, LIGHT),
        (true, AppearanceChoice::System, NAVY),
        (false, AppearanceChoice::DeepDark, DEEP),
        (true, AppearanceChoice::Light, LIGHT),
    ] {
        let env = Env::new(dark, 1.0);
        let mut runtime = Runtime::new(app(choice), panel, (240.0, 80.0), env);
        runtime.frame(0.0);
        let shown = |key: &str| {
            let ink = element(&runtime, &format!("{key}-text")).text_color;
            let swatch = element(&runtime, key);
            (swatch.fill.hex(), ink.expect("a text").hex(), swatch.radius)
        };
        let neutral = Kit::neutral(dark);
        let expected = (
            neutral.c.page.hex(),
            neutral.c.text_base.hex(),
            neutral.radius.md,
        );
        assert_eq!(shown("before"), expected);
        assert_eq!(shown("after"), expected);
        assert_eq!(
            shown("inside"),
            (
                brand_hex("c.page", appearance),
                brand_hex("c.text_base", appearance),
                6.0
            )
        );
    }
}

fn button_and_field(app: &App, cx: &mut Cx<App>) -> El {
    cx.with_kit(&app.theme, |cx| {
        let kit = cx.kit();
        col()
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(24.0)
            .items_start()
            .fill(kit.c.page)
            .child(
                Button::new("Save")
                    .on_press(|_: &mut App| {})
                    .build(&kit)
                    .key("button"),
            )
            .child(
                TextInput::new(&app.edit)
                    .label("Name")
                    .on_edit(|app: &mut App| &mut app.edit)
                    .build(&kit)
                    .key("field"),
            )
    })
}

/// Whether the last frame painted a ring 2 units wide, 2 units outside the element, in this
/// colour: its outer edge is then 4 units outside.
fn has_focus_ring(runtime: &Runtime<App>, key: &str, colour: Color) -> bool {
    let [x, y, width, height] = element(runtime, key).rect;
    let outer = [x - 4.0, y - 4.0, width + 8.0, height + 8.0];
    let ring = [colour.r, colour.g, colour.b, colour.a];
    let near = |a: &[f32; 4], b: &[f32; 4], tolerance: f32| {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < tolerance)
    };
    runtime.instances.iter().any(|instance| {
        // Rune aligns the ring to whole pixels.
        near(&instance.rect, &outer, 0.51)
            && near(&instance.border, &ring, 0.01)
            && (instance.params[0] - 2.0).abs() < 0.01
    })
}

#[test]
fn tfn_015_f3_4_tab_shows_the_focus_ring_on_a_button_and_a_field() {
    for (choice, appearance) in [
        (AppearanceChoice::Light, LIGHT),
        (AppearanceChoice::NavyDark, NAVY),
        (AppearanceChoice::DeepDark, DEEP),
    ] {
        let env = Env::new(false, 1.0);
        let mut runtime = Runtime::new(app(choice), button_and_field, (400.0, 200.0), env);
        // Instances then hold colours as Rune's Color does, and Tab stops at buttons everywhere.
        runtime.set_srgb_blend(false);
        runtime.set_full_keyboard_access(true);
        runtime.frame(0.0);
        let hex = brand_hex("c.border_focus", appearance);
        let colour = rune::color::hex(&hex).expect("a colour");
        for key in ["button", "field"] {
            assert!(!has_focus_ring(&runtime, key, colour), "{key} before Tab");
        }
        for key in ["button", "field"] {
            runtime.key(KeyEvent {
                key: Key::Tab,
                mods: Mods::default(),
            });
            for _ in 0..60 {
                runtime.frame(FRAME);
            }
            for other in ["button", "field"] {
                assert_eq!(
                    has_focus_ring(&runtime, other, colour),
                    other == key,
                    "{choice:?}: the ring of {other} while {key} has the focus"
                );
            }
        }
    }
}
