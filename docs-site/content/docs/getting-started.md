---
title: Getting started
description: Add the theme to a Rune application and let the user choose an appearance.
weight: 10
icon: player-play
---

{{< callout type="warning" title="Release candidate" >}}
This page describes `v1.0.0-rc.1`, which is for testing. Until version 1.0.0 the theme
does not count as complete; the latest version is `v0.3.0`.
{{< /callout >}}

The theme sets colours, fonts, icons, control heights, shadows, motion, corner radii,
the focus ring and accessibility preferences. The
[token mapping](/docs/token-mapping.md) shows where Rune does not follow the brand.

## Add the crate

The theme works with exactly one Rune revision,
`6e57ad774e94b3409cd24ba138678b43e7e9ff5a`. Name the same one in your
`Cargo.toml`:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a" }
rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", tag = "v1.0.0-rc.1" }
```

You need the Rust version that Rune uses, 1.99.1. The file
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

## Read the brand's other values

Rune's components take what they need from the `Kit`. If you draw something
yourself, or if your components come from another library, read the brand's
spacing, text styles, surfaces, motion, chart colours and colour scales from
`values`:

```rust
use rune_theme_projectious::{Appearance, values::BrandValues};

let values = BrandValues::of(Appearance::NavyDark);
let gap = values.spacing[3]; // 16
let first_series = values.charts.series[0];
let border = values.scales.midnight[6]; // step 7
let heat_map = &values.scales.midnight[2..8]; // steps 3 to 8
```

The brand counts the steps of a scale from 1, Rust counts from 0.
[Token mapping](/docs/token-mapping.md) says what each step is for.

`AppearanceChoice::resolve` gives you the `Appearance` of the user's choice.

Text in the brand's accent, such as the name of the active chapter, takes
`values.accent_text`. `kit.c.text_accent` is the colour of links, because Rune
also tints selected rows with it.

## Draw a chart

Rune draws data in the accent and in the colours of success, warning and danger.
`chart_kit` gives a chart the brand's palette and quiet grid lines instead. It
keeps the text size and contrast of the view:

```rust
use rune::{Cx, El};
use rune_kit::{BarChart, KitCx};
use rune_theme_projectious::ThemeOptions;

fn hours<S: 'static>(options: ThemeOptions, cx: &mut Cx<S>) -> El {
    let kit = options.chart_kit(&cx.kit());
    BarChart::new("hours").bar("Design", 310.0).bar("Research", 204.0).build(&kit)
}
```

Charts are in Rune Kit's default features; without them, turn on `chart`. Use this
`Kit` for the chart only: its status colours no longer mean success or danger.

## Fit two controls to the brand

Rune fixes two looks that a theme cannot change. Set them where you build the control:

- A **select** in a form is 28 high, a text field 32. `.control_size(ControlSize::Regular)`
  makes the select as high as the field.
- A **contrast button** is a little paler at the top. `.skin_with(|skin| skin.sheen(None))`
  makes it flat.

## Use other components

[rune-kit-extended](https://github.com/projectious-work/rune-kit-extended) has
charts, grids, plans and documents. The theme does not know that library and
brings nothing for it; its own documentation says how it uses these values.

## Add the brand fonts

The fonts are WOFF2 files. Turn on the feature that reads them, in your
`Cargo.toml`:

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a", features = ["woff2"] }
```

Then register the fonts at the start, before the first window opens, and name
their families:

```rust
use rune_theme_projectious::{FAMILIES, register_fonts};

fn main() {
    if let Err(error) = register_fonts() {
        eprintln!("warning: {error}");
    }
    rune::run(rune::AppSpec {
        families: FAMILIES,
        // your other settings
    });
}
```

If a font is missing, `register_fonts` returns an error, and `error.fonts()`
has the names. All three are missing if the feature `woff2` is off. The
application still works and shows its text in another font; you decide whether
it logs the error, shows it or stops. Calling `register_fonts` again changes
nothing.

Setting `fonts: FONTS` beside `families` instead, as in `v0.1.0`, still works, but
does not report a missing font.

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
finds one by its name. Icons are part of the program: they need no registration
and cannot be missing.

## Show code and terminal output

The brand shows code on a dark panel, also in Light. Keep a second theme for the
panel, wrap the panel in it, and give Rune's view the brand's colours:

```rust
use rune_kit::CodeView;
use rune_theme_projectious::{Panel, PanelTone, ThemeOptions, syntax_theme};

// In your state:
let code_theme = ThemeOptions::new().panel_theme(Panel::Code, PanelTone::Dark);

// In your view:
cx.with_kit(&state.code_theme, |cx| {
    CodeView::new(source)
        .language("rust")
        .syntax_theme(syntax_theme(PanelTone::Dark))
        .build(&cx.kit())
})
```

`DiffView` and the code editor take `syntax_theme` in the same way. Always use both
parts with the same tone: the dark colours cannot be read on a light surface.
`PanelTone::Light` gives the brand's light version. A panel does not follow the
appearance; if you want that, choose the tone yourself.

For terminal output, turn on the feature `terminal` of this crate, use
`Panel::Terminal`, and give the view the brand's 16 colours:

```rust
use rune_theme_projectious::ansi_palette;

AnsiLogView::new(&state.log)
    .palette(ansi_palette(PanelTone::Dark))
    .build(&cx.kit())
```

Code blocks in Markdown take their surface from the style, not from a theme around
them:

```rust
let code = ThemeOptions::new().panel_kit(Panel::Code, PanelTone::Dark, &env).c;
let style = MarkdownStyle::from_kit(&kit)
    .code_block(code.layer_01, code.border_muted)
    .code_block_text(code.text_base)
    .syntax_theme(syntax_theme(PanelTone::Dark));
```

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

## Offer accessibility preferences

Text size and contrast follow the system without any code. To follow the system's
settings for motion and transparency too, and to let the user choose, show the
window in a `WindowTheme` instead of a `KitTheme`:

```rust
use rune::{Cx, El};
use rune_theme_projectious::{Preferences, TextSize, ThemeOptions, WindowTheme};

struct State {
    options: ThemeOptions, // the user's appearance and preferences
    theme: WindowTheme,    // options.window_theme()
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    state.theme.show(cx, |cx| page(state, cx))
}

fn enlarge(state: &mut State) {
    let mut preferences = state.options.preferences();
    preferences.text_size = Some(TextSize::Huge); // None follows the system
    state.options = state.options.with_preferences(preferences);
    state.theme = state.options.window_theme();
}
```

Pass on the setting for links yourself, because Rune's `Kit` has no place for it:

```rust
let underline = state.theme.preferences().link_underline(&kit);
Link::new("Read more").underline(underline)
```

The theme does not save the preferences. They can say something about a person's
health, so keep them on the device and out of logs. What each setting does, and
its limits: [Appearances](/docs/appearances.md#accessibility-preferences).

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
- [Stability](/docs/stability.md): what stays the same from version 1.0.0 on.
- [Architecture](/docs/architecture.md): what the theme owns and what it does not.
- [Contribution guide](https://github.com/projectious-work/rune-theme-projectious/blob/main/CONTRIBUTING.md): how to work on the project.
