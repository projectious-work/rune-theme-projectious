# Token mapping

> Which values of Rune's Kit come from the brand, and which Rune derives.


{{< callout type="info" title="Two kinds of values" >}}
The brand gives the values in the first table. The theme also turns off `ring`, because
each shadow list has its own edge, and fills a checked box (`metrics.checkbox`)
with the accent. Submit buttons (`c.submit_highlight`), switches (`metrics.switch_look`)
and radio buttons (`metrics.radio_look`) are flat, without Rune's gradients. Every other field keeps the value that Rune derives from the
page, text and accent colours.
{{< /callout >}}

## From the brand

| Brand values | Kit fields |
|---|---|
| Page | `c.page`, `c.bg_base`, `c.bg_deep` |
| Surface | `c.layer_01`, `c.surface_raised`, `c.surface_raised_base`, `c.surface_weak`, `c.bg_button_neutral` |
| Midnight, steps 2 to 4 | `c.layer_02`, `c.layer_03`, `c.surface_base`, `c.surface_disabled`, `c.surface_raised_hover` |
| Primary text | `c.text_base`, `c.text_strong`, `c.icon_base`, `c.std_text`, `c.std_icon_strong`; as a fill `c.bg_contrast`, `c.bg_inverse`, `c.surface_float` |
| Secondary text | `c.text_muted`, `c.text_weak`, `c.icon_muted`, `c.std_icon` |
| Muted text | `c.text_faint`, `c.icon_faint`, `c.icon_weaker` |
| Border | `c.border_base`, `c.border_muted`, `c.border_disabled`, `c.std_border` |
| Midnight 8 (Light) or Slate 10 (dark appearances), as the edge of controls | `c.border_weak`, `c.border_strong`, `c.border_hover`, `c.layer_04` |
| Accent | `c.icon_accent`, `c.border_active`; in the dark appearances also `c.bg_accent` |
| Accent-solid | `c.bg_icon_button_contrast` for submit buttons; in Light also `c.bg_accent` |
| Accent Dark | `c.submit_hover`, for a submit button under the pointer |
| White, on accent fills | `c.submit_fg`, `c.submit_icon`, `c.knob`, `c.knob_on` |
| Link text | `roles.link`, `c.text_accent`; Rune tints selected rows and text with the second |
| Surface (Light) or page (dark appearances), as text on contrast fills | `c.text_inverse`, `c.text_invert_strong`, `c.icon_contrast`, `c.icon_inverse`, `c.std_icon_invert` |
| Surface (Light) or the page of Deep Dark (both dark appearances), as text on the accent | `c.text_contrast` |
| Success, warning, danger, info | `bg`, `fg` and `icon` of `c.success`, `c.warning`, `c.danger`, `c.info` |
| Corner radii 3, 6, 9 and 13 | `radius`; `xs` and `sm` are both 3 |
| Strong focus ring | `c.border_focus`, `metrics.focus_ring`, `metrics.field` |
| Shadows 1 to 3, with an edge from the palette | `elevation` |
| Durations 100, 200 and 300 ms, ease-out | `motion` |
| Control heights 32, 40 and 48; 20 and 24 are proposals | `metrics.button`, `metrics.icon_button`, `metrics.field` |
| Spacing steps 4, 8, 12 and 16 | `metrics.accordion`, `metrics.badge`, `metrics.callout`, `metrics.checkbox_metrics`, `metrics.dialog`, `metrics.field`, `metrics.keybind`, `metrics.menu`, `metrics.segmented`, `metrics.text_area` |
| Plus Jakarta Sans, Source Sans 3, IBM Plex Mono | `ty`, with `register_fonts` and `FAMILIES` |
| Tabler icons | `glyph`, the signs in Rune's controls; the module `icons` has more |

A program generates the values from brand release v4.3.0 and compares the
brand's source file with its token export. Building the crate downloads nothing
from the brand.

## Code and terminal panels

No field of the `Kit` holds the colours of source text. `syntax_theme` and `ansi_palette` give them
to Rune's views, and `ThemeOptions::panel_theme` gives the panel its surface:

| Brand values | Where |
|---|---|
| Surface and plain text of code, dark and light | `panel_theme(Panel::Code, …)` |
| Colours of keywords, types, functions, strings, numbers, operators and comments | `syntax_theme` |
| Surface and text of a terminal, dark and light | `panel_theme(Panel::Terminal, …)` |
| 16 terminal colours, dark and light | `ansi_palette`, with the feature `terminal` |

Rune knows more kinds of source text than the brand. Attributes and headings look like
keywords, links like functions, and properties, parameters and variables like plain text.

## Values for components of your own

The brand has values for which the `Kit` has no field. The module `values` has them
as plain numbers and colours, for one appearance:

| Brand values | Field of `BrandValues` |
|---|---|
| Spacing steps 4 to 96 | `spacing` |
| Text styles, from Display to Code | `text` |
| Breakpoints 640, 768, 1024 and 1280 | `breakpoints` |
| Durations and curves | `motion` |
| Surfaces and light edges of the levels page, card, floating and dialog | `levels` |
| Accent text, for text on the page and on cards | `accent_text` |

`scales` has the brand's three colour scales `midnight`, `orange` and `slate`. Each
has twelve steps, and a step has the same purpose in every scale and appearance:

| Steps | Index | Purpose |
|---|---|---|
| 1 and 2 | 0 and 1 | Backgrounds of the page and of sections |
| 3 to 5 | 2 to 4 | Fill of an element: normal, on hover, active |
| 6 to 8 | 5 to 7 | Borders: subtle, default, strong |
| 9 and 10 | 8 and 9 | Solid fill, also on hover |
| 11 and 12 | 10 and 11 | Quiet and strong text |

Use only the steps 11 and 12 for text, and step 11 only on the page and on cards: on
the levels `floating` and `dialog` it can miss 4.5:1. For ordered data such as a heat
map, use the steps 3 to 8 of one scale.

`charts` has colours for charts. The brand's own charts have only three series;
the owner chose these five for applications. They are in `brand/charts.toml`.

| | Light | Navy Dark and Deep Dark |
|---|---|---|
| Series 1 to 5 | `#2664c2` `#928721` `#a776e7` `#10999e` `#8d1a74` | `#3073f4` `#93770a` `#9c8fe6` `#119d94` `#b745c0` |
| Gain | `#17734c` | `#6cc090` |
| Loss | `#d91e6f` | `#ee3774` |

Every colour reaches 3:1 against page and surface. Text needs 4.5:1, so do not
set text in them.
[Getting started](/docs/getting-started.md) shows how to read the values, and how
`ThemeOptions::chart_kit` gives them to Rune's own charts.

## Read the coverage list

[`docs/token-coverage.toml`](https://github.com/projectious-work/rune-theme-projectious/blob/main/docs/token-coverage.toml)
has one entry for every field of the `Kit`. Entries that start with `code.` are about panels,
and those with `values.` about the module `values`:

```toml
[[value]]
path = "c.bg_accent"
origin = "brand"
token = { light = "core[name=Accent Solid].hex", navy = "core[name=Accent].hex", deep = "core[name=Accent].hex" }

[[value]]
path = "c.black"
origin = "derived"
rule = "Kit::from_palette_focus"
```

- `origin = "brand"`: `token` is the path of the value in the brand's
  [`brand.yaml`](https://github.com/projectious-work/brand/blob/v4.3.0/src/data/brand.yaml).
  `supplement:` marks a value that the brand states only in its documentation or style sheet, and
  `tabler:` an icon.
- `origin = "derived"`: `rule` says how the value is made. It is a proposal
  until the brand owner approves it.

Each `[[deviation]]` entry is a place where the result does not follow the brand
or does not reach a contrast minimum. It states the appearances, the reason and
the effect on users, and for contrast the measured ratios. Tests compare the
list with the `Kit`, so it cannot become outdated.

The list describes the `Kit` without accessibility preferences. A preference
changes these values:

| Preference | Values | Origin |
|---|---|---|
| High contrast | Text, icons, edges, links and messages; width of the focus ring | The brand's style sheet: `supplement:contrast.*` |
| Text size | `ty.*` and the measures that hold text | Rune's `with_text_scale`, with the brand's steps `supplement:text-size.*` |
| Looser text | `ty.*`, `metrics.text_area`, `metrics.keybind` | `supplement:text-spacing.*`, times the size of the text |
| Less transparency | `c.scrim` | `supplement:transparency.*` |

## The component list

[`docs/component-ledger.toml`](https://github.com/projectious-work/rune-theme-projectious/blob/main/docs/component-ledger.toml)
names every component family of Rune Kit. `native` means that the family reads the
theme's values itself and has an example in the gallery; `pending` means that the example
is still missing. `kit_paths` lists the values that it reads.

## Known deviations

**Swiped rows.** White text on the accent action behind a list row reaches 3.87:1 in the
dark appearances; text needs 4.5:1. Rune fills it with the accent of badges but uses the
text colour of submit buttons.

**Quiet borders.** The brand's border colour reaches 1.4:1 to 1.8:1. Neutral
buttons and fields use the brand's strong border with at least 3:1.
Cards, popups, dividers and outline buttons keep the brand's border; Rune draws
outline buttons and dividers in the same colour.

**Sliders and standard switches.** The white knob of a slider on the light page,
the empty part of its track, and the thumb of a standard switch that is off stay
below 3:1.

**Text in controls.** It is 12 to 15 instead of the brand's 16, because Rune's
control layouts need smaller text.

**Levels in dark appearances.** Popups do not become lighter with each level,
because Rune has one popup surface. Their edge and shadow set them apart.

**Motion.** Hover and press follow the brand's ease-out curve. Controls, popups
and folding sections use Rune's springs with the brand's durations.

**Code panels.** An application has to apply the panel theme and the colours itself,
because the `Kit` has no field for them. Rune has no kind for macros and invalid code and no
bold or slanted text for each kind.

**Black terminal text.** The brand's black and bright black are for surfaces and rules.
A program that writes in them on a dark panel cannot be read.

**Fixed distances.** Fields, badges, checkboxes, callouts, menus, dialogs and
some more components have the brand's spacing steps. Rows of menus and lists, tabs,
tables, calendars and standard badges keep Rune's own distances, because Rune has
no setting for them.

**Chart colours.** The brand allows three series in its own colours; `values.charts`
has five others. Rune's own charts have them only where the application passes the `Kit`
of `ThemeOptions::chart_kit`. Otherwise data looks like errors and successes.

**Contrast buttons and selects.** Rune brightens the top of a contrast button and gives a
select in a form a height of 28. An application can change both, as
[Getting started](/docs/getting-started.md) shows.

**Secondary text on a selected row.** It reaches 3.9:1 to 4.3:1 in Light and on cards in
Navy Dark; text needs 4.5:1. High contrast brings it above 6:1.

## Rules

- Values come from a pinned brand release and are generated, not typed by hand.
- Map by purpose, not by matching names.
- A value the brand does not define is a proposal until the owner approves it.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/token-mapping/index.md
