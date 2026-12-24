//! The theme in running headless applications: on a part of the view only (TFN-029), and changed
//! while the application runs, which must keep its state (TFN-016, TFN-017).

#![expect(clippy::expect_used, reason = "a helper that fails is a failed test")]

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{colour, kit};
use rune::{Cx, El, Env, Runtime, ScrollSpec, TextEdit, col, el, row, text};
use rune_kit::{Button, Kit, KitCx as _, KitEnv, KitTheme, TextInput};
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

const FRAME: f64 = 1.0 / 60.0;
/// Frames after which scrolling and every transition have ended.
const SETTLE: usize = 90;

struct Panel {
    theme: KitTheme,
}

/// Three boxes that show the page colour of the `Kit` they are built with.
fn panel_view(state: &Panel, cx: &mut Cx<Panel>) -> El {
    let swatch = |key: &str, cx: &Cx<Panel>| el().key(key).size(20.0, 20.0).fill(cx.kit().c.page);
    let before = swatch("before", cx);
    let inside = cx.with_kit(&state.theme, |cx| swatch("inside", cx));
    let after = swatch("after", cx);
    row().child(before).child(inside).child(after)
}

fn fill<S>(app: &Runtime<S>, key: &str) -> String {
    let elements = app.elements();
    let element = elements.iter().find(|e| e.key.as_deref() == Some(key));
    element.unwrap_or_else(|| panic!("no {key}")).fill.hex()
}

#[test]
fn elements_outside_the_themed_part_keep_runes_neutral_values() {
    for &choice in AppearanceChoice::all() {
        for dark in [false, true] {
            let options = ThemeOptions::new().with_appearance(choice);
            let state = Panel {
                theme: options.kit_theme(),
            };
            let mut app = Runtime::new(state, panel_view, (100.0, 40.0), Env::new(dark, 1.0));
            app.frame(0.0);

            let neutral = Kit::neutral(dark).c.page.hex();
            assert_eq!(fill(&app, "before"), neutral);
            assert_eq!(fill(&app, "after"), neutral);
            let themed = options.kit(&KitEnv::new(dark)).c.page.hex();
            assert_eq!(fill(&app, "inside"), themed);
        }
    }
}

struct App {
    theme: KitTheme,
    name: TextEdit,
    /// The page colour with which the view was built last.
    built: Rc<RefCell<String>>,
}

impl App {
    fn choose(&mut self, choice: AppearanceChoice) {
        self.theme = ThemeOptions::new().with_appearance(choice).kit_theme();
    }
}

fn app_view(state: &App, cx: &mut Cx<App>) -> El {
    cx.with_kit(&state.theme, |cx| {
        let kit = cx.kit();
        *state.built.borrow_mut() = kit.c.page.hex();
        let mut list = col().key("list").w_full().h(160.0);
        for number in 0..50 {
            let line = text(format!("Row {number}")).color(kit.c.text_base);
            list = list.child(row().key(format!("row-{number}")).h(24.0).child(line));
        }
        let field = TextInput::new(&state.name)
            .on_edit(|state: &mut App| &mut state.name)
            .build(&kit)
            .key("name");
        col()
            .key("page")
            .fill(kit.c.page)
            .child(field)
            .child(
                Button::new("Save")
                    .on_press(|_: &mut App| {})
                    .build(&kit)
                    .key("save"),
            )
            .child(list.scroll(ScrollSpec::default()))
    })
}

fn settle(app: &mut Runtime<App>) {
    for _ in 0..SETTLE {
        app.frame(FRAME);
    }
}

/// An application whose list is scrolled and whose text field has the focus.
fn running(choice: AppearanceChoice) -> Runtime<App> {
    let state = App {
        theme: ThemeOptions::new().with_appearance(choice).kit_theme(),
        name: TextEdit::new("Ada"),
        built: Rc::default(),
    };
    let mut app = Runtime::new(state, app_view, (320.0, 320.0), Env::new(false, 1.0));
    app.frame(0.0);
    let (x, y) = app.find("row-2").expect("the list is shown");
    app.wheel(x, y, -240.0);
    app.update(|_, tx| tx.focus("name", true));
    settle(&mut app);
    app
}

/// What must stay when the appearance changes: the place of a row, the focus and the text.
fn kept(app: &Runtime<App>) -> (Option<[f32; 4]>, Option<String>, String) {
    let row = app.presented("row-12").map(|(rect, _)| rect);
    let elements = app.elements();
    let focus = elements.iter().find(|e| e.focused).map(|e| e.path.clone());
    (row, focus, app.state.name.text.clone())
}

fn page(choice: AppearanceChoice) -> String {
    colour(&kit(choice), "c.page").hex()
}

#[test]
fn a_change_shows_in_the_next_frame_and_keeps_scroll_position_and_focus() {
    let mut app = running(AppearanceChoice::System);
    let before = kept(&app);
    let top = |app: &Runtime<App>| app.presented("row-0").map(|(rect, _)| rect[1]);
    let field = app.presented("name").expect("the field is shown").0;
    assert!(
        top(&app).is_none_or(|y| y < field[1]),
        "the list is scrolled"
    );
    let focus = before.1.as_deref().expect("an element has the focus");
    assert!(focus.contains("name"), "{focus}");
    assert_eq!(fill(&app, "page"), page(AppearanceChoice::Light));

    // System: the appearance follows the system without a call to the theme. Rune fades to the new
    // colours, so the next frame is built with them and shows them completely a little later.
    app.set_system_dark(true);
    app.frame(FRAME);
    assert_eq!(*app.state.built.borrow(), page(AppearanceChoice::NavyDark));
    assert_eq!(kept(&app), before);
    settle(&mut app);
    assert_eq!(fill(&app, "page"), page(AppearanceChoice::NavyDark));
    assert_eq!(kept(&app), before);

    // A change that asks for no transition is complete in the next frame.
    for choice in [
        AppearanceChoice::DeepDark,
        AppearanceChoice::Light,
        AppearanceChoice::NavyDark,
        AppearanceChoice::DeepDark,
    ] {
        app.update(|state, tx| {
            state.choose(choice);
            tx.instant();
        });
        app.frame(FRAME);
        assert_eq!(fill(&app, "page"), page(choice), "{choice:?}");
        assert_eq!(kept(&app), before, "{choice:?}");
    }

    // An explicit choice does not follow the system.
    app.set_system_dark(false);
    settle(&mut app);
    assert_eq!(fill(&app, "page"), page(AppearanceChoice::DeepDark));
    assert_eq!(kept(&app), before);
}

#[test]
fn no_colour_of_the_previous_appearance_remains() {
    let mut app = running(AppearanceChoice::System);
    app.update(|state, _| state.choose(AppearanceChoice::DeepDark));
    app.frame(FRAME);
    let fresh = running(AppearanceChoice::DeepDark);
    settle(&mut app);
    let colours = |app: &Runtime<App>| -> Vec<_> {
        let elements = app.elements();
        let shown = elements.iter().map(|e| {
            let hex = |c: Option<rune::Color>| c.map(rune::Color::hex);
            (
                e.path.clone(),
                e.fill.hex(),
                hex(e.border_color),
                hex(e.text_color),
            )
        });
        shown.collect()
    };
    let light = kit(AppearanceChoice::Light);
    let old = [light.c.page, light.c.text_base, light.c.layer_01].map(rune::Color::hex);
    for (path, fill, border, text) in colours(&app) {
        let border = border.unwrap_or_default();
        let text = text.unwrap_or_default();
        for colour in [fill, border, text] {
            assert!(!old.contains(&colour), "{path} still shows {colour}");
        }
    }
    assert_eq!(colours(&app), colours(&fresh));
}
