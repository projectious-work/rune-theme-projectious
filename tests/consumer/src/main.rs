//! Uses the theme as an application does; `tests/consumer.rs` compiles it.

use rune::{Cx, El, col, text};
use rune_kit::{Kit, KitCx as _, KitEnv, KitTheme};
use rune_theme_projectious::{AppearanceChoice, BRAND_RELEASE, ThemeOptions, register_fonts};

struct State {
    theme: KitTheme,
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    cx.with_kit(&state.theme, |cx| {
        let kit = cx.kit();
        col().fill(kit.c.page).child(text(BRAND_RELEASE).color(kit.c.text_base))
    })
}

fn main() {
    let options = ThemeOptions::new().with_appearance(AppearanceChoice::DeepDark);
    // The types of the theme are the types of this application's own Rune.
    let kit: Kit = options.kit(&KitEnv::new(false));
    let state = State { theme: options.kit_theme() };
    let view: fn(&State, &mut Cx<State>) -> El = view;
    println!("{} {} {}", kit.dark, state.theme.id(), view as usize != 0);
    // This application does not turn on Rune's feature `woff2`, so all brand fonts are missing.
    if let Err(error) = register_fonts() {
        println!("{}", error.fonts().join("|"));
        println!("{error}");
    }
}
