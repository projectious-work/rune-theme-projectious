---
title: Getting started
description: Add the theme to a Rune application and let the user choose an appearance.
weight: 10
icon: player-play
---

{{< callout type="warning" title="Not complete, not released" >}}
The theme sets colours, fonts, control heights, shadows, motion, corner radii
and the focus ring. Icons and the colours of code panels are still Rune's own.
The [token mapping](/docs/token-mapping.md) shows what is missing, and
the [roadmap](/roadmap.md) shows what comes next. There is no release yet, so
name a commit.
{{< /callout >}}

## Add the crate

The theme works with exactly one Rune revision,
`24916ef18c1ff7f7a22ba55e9cbd963193b0bb57`. Name the same one in your
`Cargo.toml`:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "24916ef18c1ff7f7a22ba55e9cbd963193b0bb57" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "24916ef18c1ff7f7a22ba55e9cbd963193b0bb57" }
rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", rev = "<commit>" }
```

Replace `<commit>` with the full hash of a commit on `main`. You need the Rust
version that Rune uses, 1.99.1. The file
[`compatibility.toml`](https://github.com/projectious-work/rune-theme-projectious/blob/main/compatibility.toml)
lists the versions that were tested together.

## Apply the theme

Keep a `KitTheme` in your state and wrap your view in `with_kit`. Components
inside it read their values from `cx.kit()`.

```rust
use rune::{Cx, El, col, text};
use rune_kit::{KitCx, KitTheme};
use rune_theme_projectious::ThemeOptions;

struct State {
    theme: KitTheme,
}

fn new_state() -> State {
    State { theme: ThemeOptions::new().kit_theme() }
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    cx.with_kit(&state.theme, |cx| {
        let kit = cx.kit();
        col().fill(kit.c.page).child(text("Hello").color(kit.c.text_base))
    })
}
```

To style only a part of the window, wrap only that part. Elements outside it
keep Rune's neutral values.

## Add the brand fonts

The fonts are WOFF2 files. Turn on the feature that reads them, in your
`Cargo.toml`:

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "24916ef18c1ff7f7a22ba55e9cbd963193b0bb57", features = ["woff2"] }
```

Then give the fonts to your application once, when you start it:

```rust
use rune_theme_projectious::{FAMILIES, FONTS};

rune::AppSpec {
    fonts: FONTS,
    families: FAMILIES,
    // your other settings
}
```

Without the feature or the fonts, text appears in the system's fonts.

## Offer the choice

`ThemeOptions::new()` follows the system. To let the user choose, replace the
theme and tell the window which scheme its title bar should use:

```rust
use rune::Tx;
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

fn choose(state: &mut State, tx: &mut Tx, choice: AppearanceChoice) {
    state.theme = ThemeOptions::new().with_appearance(choice).kit_theme();
    tx.set_color_scheme(choice.color_scheme());
    tx.instant();
}
```

`tx.instant()` shows the new colours at once. Without it, Rune fades to them, as
it does when the system changes between light and dark.

`AppearanceChoice::all()` lists the choices for a menu. The theme does not save
the choice; your application does that if it wants to. Give scrolling lists and
text fields a key, so that Rune keeps their state when the appearance changes.

The example
[`consumer-minimal`](https://github.com/projectious-work/rune-theme-projectious/blob/main/examples/consumer-minimal.rs)
is a complete small application. Run it in a clone of the repository:

```sh
cargo run --example consumer-minimal
```

## If it does not compile

An error such as this one means that your application uses another Rune revision
than the theme:

```text
error[E0308]: mismatched types
  expected `rune_kit::KitTheme`, found a different `rune_kit::KitTheme`
  note: there are multiple different versions of crate `rune_kit_core` in the dependency graph
```

The exact words differ between compiler versions. Cargo treats two revisions as
two crates, so their types do not match. Check with
`cargo tree -i rune-kit`: it reports an ambiguous package if there are two. Then
use the revision above for `rune` and `rune-kit`.

## Read next

- [Appearances](/docs/appearances.md): the three colour modes.
- [Token mapping](/docs/token-mapping.md): which values come from the brand, and the known deviations.
- [Architecture](/docs/architecture.md): what the theme owns and what it does not.
- [Contribution guide](https://github.com/projectious-work/rune-theme-projectious/blob/main/CONTRIBUTING.md): how to work on the project.
