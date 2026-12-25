---
title: Getting started
description: Add the theme to a Rune application and let the user choose an appearance.
weight: 10
icon: player-play
---

{{< callout type="warning" title="Not complete" >}}
The theme sets colours, fonts, icons, control heights, shadows, motion, corner radii
and the focus ring. The colours of code panels are still Rune's own.
The [token mapping](/docs/token-mapping.md) shows what is missing, and
the [roadmap](/roadmap.md) shows what comes next. The first
release candidate, `v0.1.0-rc.1`, is for trying the theme, not for production.
{{< /callout >}}

## Add the crate

The theme works with exactly one Rune revision,
`6e57ad774e94b3409cd24ba138678b43e7e9ff5a`. Name the same one in your
`Cargo.toml`:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", tag = "v0.1.0-rc.1" }
```

The release candidate has neither the icons nor the chart colours. To use them,
write `rev` with the full hash of a commit on `main` in place of `tag`. You need the Rust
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

## Use it with rune-kit-extended

If your application uses the charts, grids, plans, documents or forms of
[rune-kit-extended](https://github.com/projectious-work/rune-kit-extended), turn
on the feature `extended` of the theme:

```toml
rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", tag = "v0.1.0", features = ["charts-core"] }
rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", tag = "v0.1.0-rc.1", features = ["extended"] }
```

If you draw charts, name a commit on `main` instead of the tag and write
`features = ["charts"]` for the theme: it includes `extended` and adds the chart colours. Choose the other features of
`rune-kit-extended` that you need; the theme turns none of them on.

{{< callout type="warning" title="Name the same tag" >}}
Write `tag = "v0.1.0"` and not the hash of the commit. Cargo treats a tag and a
hash as two crates. Your application would compile, but its charts and documents
would not get the brand's type scale. `cargo tree -d` must not list
`rune-kit-extended`.
{{< /callout >}}

## Add the brand fonts

The fonts are WOFF2 files. Turn on the feature that reads them, in your
`Cargo.toml`:

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a", features = ["woff2"] }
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

## Use the icons

The module `icons` has 138 icons of [Tabler](https://tabler.io/icons), the
brand's icon library. An icon takes the colour of its element:

```rust
use rune::icon;
use rune_theme_projectious::icons;

icon(&icons::CHART_CANDLE, 16.0).color(kit.c.icon_base)
```

The constants have Tabler's names in capitals, so `chart-candle` is
`CHART_CANDLE`. `icons::all()` lists them, and `icons::by_name("chart-candle")`
finds one by its name.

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
