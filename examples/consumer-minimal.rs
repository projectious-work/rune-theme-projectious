//! A small application with the projectious.work theme: one button for each appearance choice, a
//! text field and a list that scrolls.
//!
//! `cargo run --example consumer-minimal` opens the window. The text, the focus and the scroll
//! position stay when the appearance changes.

use rune::{AppSpec, Cx, El, ScrollSpec, TextEdit, Tx, col, row, text};
use rune_kit::{Button, KitCx as _, KitTheme, TextInput};
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

const ROWS: usize = 50;

/// The application owns the choice and keeps the theme that belongs to it.
pub struct State {
    choice: AppearanceChoice,
    theme: KitTheme,
    name: TextEdit,
}

impl Default for State {
    /// The application at its start: it follows the system.
    fn default() -> Self {
        let choice = AppearanceChoice::System;
        Self {
            choice,
            theme: theme(choice),
            name: TextEdit::new(""),
        }
    }
}

impl State {
    /// Replaces the theme. Rune shows it in the next frame.
    pub fn choose(&mut self, choice: AppearanceChoice) {
        self.choice = choice;
        self.theme = theme(choice);
    }
}

fn theme(choice: AppearanceChoice) -> KitTheme {
    ThemeOptions::new().with_appearance(choice).kit_theme()
}

fn label(choice: AppearanceChoice) -> &'static str {
    match choice {
        AppearanceChoice::System => "System",
        AppearanceChoice::Light => "Light",
        AppearanceChoice::NavyDark => "Navy Dark",
        AppearanceChoice::DeepDark => "Deep Dark",
        _ => "Other",
    }
}

/// The whole window. Every colour comes from the `Kit` of the theme.
pub fn view(state: &State, cx: &mut Cx<State>) -> El {
    cx.with_kit(&state.theme, |cx| {
        let kit = cx.kit();

        let mut choices = row().gap(8.0);
        for &choice in AppearanceChoice::all() {
            let button = Button::new(label(choice))
                .pressed(choice == state.choice)
                .on_press(move |state: &mut State, tx: &mut Tx| {
                    state.choose(choice);
                    // Without this, Rune fades from the old colours to the new ones.
                    tx.instant();
                    // The title bar and other native parts follow the choice too.
                    tx.set_color_scheme(choice.color_scheme());
                })
                .build(&kit)
                .key(format!("choice-{}", label(choice)));
            choices = choices.child(button);
        }

        let name = TextInput::new(&state.name)
            .placeholder("Your name")
            .on_edit(|state: &mut State| &mut state.name)
            .build(&kit)
            .key("name");

        let mut list = col().key("list").w_full().grow(1.0).min_h(0.0);
        for number in 1..=ROWS {
            let line = text(format!("Row {number}"))
                .font(kit.ty.ui)
                .color(kit.c.text_base);
            list = list.child(
                row()
                    .key(format!("row-{number}"))
                    .w_full()
                    .h(32.0)
                    .px(12.0)
                    .center_y()
                    .child(line),
            );
        }
        let list = list
            .radius(kit.radius.lg)
            .fill(kit.c.layer_01)
            .border(1.0, kit.c.border_base)
            .scroll(ScrollSpec::default());

        col()
            .key("page")
            .w_full()
            .h_full()
            .padding(24.0)
            .gap(16.0)
            .fill(kit.c.page)
            .child(choices)
            .child(name)
            .child(list)
    })
}

fn main() {
    rune::run(AppSpec::new(
        "projectious.work theme",
        (480.0, 480.0),
        State::default,
        view,
    ));
}
