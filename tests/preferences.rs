//! `accessibility-preferences@v1` in Rune's headless runtime: PRE-014 and PRE-016 to PRE-020.

#![expect(
    clippy::expect_used,
    reason = "a test helper that cannot do its work must stop the test"
)]

use std::cell::Cell;

use rune::runtime::ElementInfo;
use rune::{Cx, El, Env, Runtime, ScrollSpec, TextEdit, col, text};
use rune_kit::{Button, KitCx as _, SegmentedControl, Select, TextInput};
use rune_theme_projectious::{Preferences, TextSize, ThemeOptions, WindowTheme};

const FRAME: f64 = 1.0 / 60.0;

struct App {
    theme: WindowTheme,
    edit: TextEdit,
    /// Text height, backdrop opacity and reduced motion that the last run of the view read.
    read: Cell<(f32, f32, bool)>,
    own_motion: Option<bool>,
}

fn preferences(change: impl FnOnce(&mut Preferences)) -> WindowTheme {
    let mut preferences = Preferences::new();
    change(&mut preferences);
    ThemeOptions::new()
        .with_preferences(preferences)
        .window_theme()
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    if let Some(reduced) = app.own_motion {
        cx.reduced_motion(reduced);
    }
    app.theme.show(cx, |cx| {
        let kit = cx.kit();
        app.read.set((
            kit.ty.ui.line_height,
            kit.c.scrim.a,
            cx.system_reduced_transparency(),
        ));
        let rows = (0..50).map(|index| {
            text(format!("Row {index}"))
                .key(format!("row-{index}"))
                .h(24.0)
        });
        col()
            .w_full()
            .padding(16.0)
            .gap(16.0)
            .items_start()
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
            .child(
                col()
                    .key("select")
                    .child(Select::new("choice", &["One", "Two"]).build(&kit, &mut Vec::new())),
            )
            .child(
                col()
                    .key("segments")
                    .child(SegmentedControl::new(&["One", "Two"], Some(0)).build(&kit)),
            )
            .child(
                col()
                    .key("list")
                    .size(240.0, 160.0)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .children(rows),
            )
    })
}

fn runtime(theme: WindowTheme) -> Runtime<App> {
    let app = App {
        theme,
        edit: TextEdit::new("typed"),
        read: Cell::default(),
        own_motion: None,
    };
    let mut runtime = Runtime::new(app, view, (500.0, 1200.0), Env::new(false, 1.0));
    runtime.frame(0.0);
    runtime
}

fn element(runtime: &Runtime<App>, key: &str) -> ElementInfo {
    let mut elements = runtime.elements().into_iter();
    elements
        .find(|element| element.key.as_deref() == Some(key))
        .expect("an element with this key")
}

#[test]
fn controls_are_at_least_as_high_as_their_line_of_text() {
    for size in TextSize::all() {
        for loose in [false, true] {
            let runtime = runtime(preferences(|p| {
                p.text_size = Some(*size);
                p.loose_text_spacing = loose;
            }));
            let (line, ..) = runtime.state.read.get();
            for key in ["button", "field", "select", "segments"] {
                let height = element(&runtime, key).rect[3];
                eprintln!("{size:?} {loose} {key} {height} {line}");
                assert!(
                    height >= line,
                    "{key} is {height} high, a line {line}: {size:?}, {loose}"
                );
            }
        }
    }
}

#[test]
fn a_preference_for_motion_wins_and_without_one_runes_setting_stays() {
    for system in [false, true] {
        for own in [None, Some(false), Some(true)] {
            for wanted in [None, Some(false), Some(true)] {
                let mut runtime = runtime(preferences(|p| p.reduced_motion = wanted));
                runtime.set_system_reduced_motion(system);
                runtime.update(|app, _| app.own_motion = own);
                runtime.frame(FRAME);
                let expected = wanted.or(own).unwrap_or(system);
                assert_eq!(
                    runtime.reduced_motion(),
                    expected,
                    "{system} {own:?} {wanted:?}"
                );
            }
        }
    }
}

#[test]
fn the_backdrop_follows_the_preference_and_then_the_system() {
    for wanted in [None, Some(false), Some(true)] {
        let mut runtime = runtime(preferences(|p| p.reduced_transparency = wanted));
        for system in [true, false, true] {
            runtime.set_system_reduced_transparency(system);
            runtime.frame(FRAME);
            let expected = if wanted.unwrap_or(system) { 0.94 } else { 0.3 };
            let (_, opacity, _) = runtime.state.read.get();
            assert!(
                (opacity - expected).abs() < 0.01,
                "{wanted:?}, {system}: {opacity}"
            );
        }
    }
}

#[test]
fn new_preferences_keep_the_scroll_position_and_the_focus() {
    let mut runtime = runtime(preferences(|_| {}));
    runtime.click("field");
    let [x, y, ..] = element(&runtime, "list").rect;
    runtime.wheel(x + 20.0, y + 20.0, -400.0);
    for _ in 0..60 {
        runtime.frame(FRAME);
    }
    let kept = |runtime: &Runtime<App>| {
        let focused = runtime
            .elements()
            .into_iter()
            .find(|element| element.focused);
        (
            element(runtime, "row-20").scrolled,
            focused.expect("a focus").path,
        )
    };
    let before = kept(&runtime);
    assert!(before.0[1].abs() > 100.0, "{before:?}");
    for size in [TextSize::Double, TextSize::Normal] {
        runtime.update(|app, _| {
            app.theme = preferences(|p| {
                p.text_size = Some(size);
                p.high_contrast = Some(true);
            });
        });
        runtime.frame(FRAME);
        assert_eq!(kept(&runtime), before, "{size:?}");
        let (line, ..) = runtime.state.read.get();
        assert!((line - 20.0 * size.scale()).abs() < 0.01);
    }
}
