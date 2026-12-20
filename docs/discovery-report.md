# Discovery report (RM-9)

State on 2026-12-20. This report records what the theme builds on, what Rune can and cannot
express, and what is still open. It is documentation, not a contract: the contracts are the frozen
specifications in `docs/specs/`.

## Sources and revisions

| Source | Revision | Evidence |
|---|---|---|
| Rune and Rune Kit (`anomalyco/rune`) | `834d403ecb1afe59c8ede55881e1de23bc844483` | Pinned in `rune-theme-architecture@v1` (`RTA-004`, ADR-0003) |
| Rust toolchain | 1.99.1 | The toolchain that this Rune revision pins |
| Brand (`projectious-work/brand`) | tag `v3.0.2`, commit `b8b6b4eb4f91df25b9c2d5231f4edce4cea1ddd6` | The brand README still says "v3.0.0"; the commit is tagged `v3.0.2` |
| `src/data/brand.yaml` | SHA-256 `aef7a42d92cbbafa47ab0cdabbc496b3b2076a3b5e9d066a18a12a65370b2fcc`, 22 309 bytes | The source of brand values (ADR-0002) |
| `src/static/downloads/tokens/tokens.json` | SHA-256 `6938a2f51ca86960bd3ebeb9683a651e13aa128352b462af96890602a607e910` | Cross-check only |
| `rune-kit-extended` | none yet | No code and no Rune pin; its concept and architecture are open pull requests 2 and 3 |

All 62 brand values that `theme-foundation@v1` uses are equal in `brand.yaml` and `tokens.json`.

## What Rune lets a theme do

Checked with a prototype at the pinned revision; five headless tests pass.

- **Theme interface.** `KitTheme::new(Fn(&KitEnv) -> Kit)` builds a `Kit` for each environment and
  caches four of them. A theme can be applied to a window or to part of a view with `with_kit`.
  Replacing it keeps element state that Rune identifies by key: a scrolled list stayed at its position
  after the theme and the system appearance changed. Entered text and selection are not yet tested.
- **Starting point.** `Kit::from_palette_focus(PaletteSeed { bg, fg, accent }, PaletteFocus::Custom(c))`
  derives a full `Kit`; the theme then assigns brand values to individual fields.
- **Environment.** `KitEnv` reports `dark`, `srgb_blend`, `increased_contrast`, `accent`,
  `text_scale`, `hour_cycle` and `touch_controls`. It does **not** report reduced motion or reduced
  transparency; an application must pass these in as preferences (`RTA-034`).
- **Appearance.** `rune::ColorScheme { System, Light, Dark }` is set with `set_color_scheme`, so
  native parts of the window match the chosen appearance.
- **Fields a theme cannot set.** Some `Metrics` fields (text scale, contrast, hour cycle, filled
  fields, touch controls) and `Elevation.input` are `pub(crate)`. Rune sets them from `KitEnv`. The
  `Debug` output of a `Kit` lists them, so the coverage check reads field names from it
  (`RTA-021`).
- **Code and terminal colours.** These are separate types, `SyntaxTheme` and `AnsiPalette` (Cargo
  feature `ansi-log`). Panel surfaces come from the `Kit`.

## Contrast

With the brand's values, every text and control pair that the first feature assigns meets
*WCAG 2.2 AA*, with these exceptions. They are listed as deviations in `theme-foundation@v1` and need
the owner's approval before a release (`RTP-031`).

| Pair | Ratio | Minimum |
|---|---|---|
| Field and divider borders on page and surface | 1.46 to 1.71 | 3:1 for a control's edge |
| Text on the accent fill, Navy Dark and Deep Dark | 3.28 and 3.82 | 4.5:1 (Light reaches 4.71) |
| Warning solid fill in Light | 2.26 to 2.51 | 3:1; status text and icons therefore use the "on tint" colour |

The strong focus ring is used in every appearance and reaches at least 3:1 (`RTP-030`).

## Licences

| Material | Licence | Notes |
|---|---|---|
| Rune | MIT | Dependency only, no copied source |
| `brand.yaml`, `tokens.json` | MIT | Brand `LICENSE.md` §3 covers `.yaml` and `.json` files. The brand README calls "normative design documentation under `src/`" proprietary; `brand.yaml` lies under `src/`. **Owner to confirm** that the MIT terms apply to the copy in `brand/`. |
| Brand fonts (Plus Jakarta Sans, Source Sans 3, IBM Plex Mono) | SIL Open Font License 1.1 | Licence texts ship beside the fonts (RM-4) |
| Tabler icons | MIT | RM-4 |
| projectious.work logos | Proprietary | Not included (`RTP-013`) |

The prototype's dependency tree has 97 crates. The licence and advisory check (`RTA-038`) runs once
the theme crate exists.

## Build cost

Measured in the development container (8 cores, aarch64 Linux) with the prototype:

| Settings | Cold build | Tests after a one-line change |
|---|---|---|
| System linker, full debug information | about 19 min | 246 s |
| `rust-lld`, little debug information | 6.4 min | 6.5 to 8 s |

RM-1 adopts the second row. Rune is always built from source: no Rune package exists on crates.io,
because the `rune` crate there is a different project. All checks run locally; there is no hosted CI.

## Rune-kit-extended

Its draft specifications already match this theme on the points that matter:

- One Rune revision, re-exported as `rune` and `rune_kit`, so that both crates resolve to one copy.
- Its token groups implement Rune's `KitExt` and derive neutral defaults from the `Kit`, so a theme
  sets them by building the `Kit` with its own values.
- A machine-readable `compatibility.toml`, a token contract and a catalogue of stories that a
  downstream gallery renders with its own `Kit`.
- Token groups and story identities freeze at the end of its milestone M1.
- No dependency on any theme, also not in examples or tests.

Consequence for the roadmap: RM-7 (brand values for Extended) can start only when Extended has
pinned its Rune revision, which must equal ours or become our next pin, and frozen its token contract
(its M1).

## Component families of Rune Kit

The ledger (`RTA-043`, from RM-3) starts with these families. Each gets a state: `native`,
`adapter`, `requested` or `pending`.

| Family | Components |
|---|---|
| Controls | actions, checkbox, colour picker, copy button, date picker, field, find bar, link, number field, radio, range slider, segmented control, shortcut recorder, slider, switch, text input, time field |
| Containers | accordion, badge, callout, card, collapsible, description list, editable grid, keybind, list, list row, rolling text, table |
| Overlays | combobox, dialog, drawer, hover card, menu, popover, popup list, popup menu, select, sheet, toast |
| Feedback | radar |
| Charts | bar, line |
| Authoring and media | code editor, diff, image zoom, markdown, math, media viewer, mermaid, node graph, notes, number pad, search, shell, sortable, swipe row, syntax, timeline, wheel picker, zoom and pan, ANSI log |

## Open points

- Brand: the strong focus ring is not in `brand.yaml` or the export (brand issue 29); the navy midnight
  steps 1 to 5 exist only in the export script (brand issue 30).
- Hugo theme: its focus ring uses the accent colour and 3px (brand-theme-hugo-vanilla issue 80).
- Licence of the `brand.yaml` copy, see above.
