# base-components: requirements (feature, v1)

Normative, *EARS* style. IDs `BCO-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v3` (`RTA-NNN`) and through it `rune-theme-projectious@v3` (`RTP-NNN`). This feature adds to
`theme-foundation@v8` under its `TFN-034` and changes the values that it names. Names, texts and lists are in
`interfaces.toml`, values in `fixtures/`; both prevail for them. A **panel** is a surface with source text or terminal
output. Its **tone** is dark or light.

## Accent badges

- **BCO-001** Without increased contrast, the fields in `fixtures/brand-values.toml` `[[brand]]` SHALL have the value given
  there for the appearance, in place of the entry of `TFN-014` that `replaces` names.
- **BCO-002** Each `[[pair]]` in `fixtures/contrast.toml` SHALL reach its `minimum` and have its `ratio`, computed from the
  built `Kit`. It replaces the entry of `TFN-019` or `TFN-020` that `replaces` names. `[[deviation]]` replaces the
  pair of `TFN-019` with the same fields.

## Panels

- **BCO-003** `ThemeOptions::panel_kit` SHALL return a `Kit` in which the fields of `interfaces.toml` `[panel]` have the
  panel's surface or text colour in the chosen tone. Without increased contrast, every other field SHALL have the value
  that `kit` returns for the same `KitEnv` and the appearance that `[panel]` names for the tone.
- **BCO-004** The result of `panel_kit` SHALL NOT depend on the appearance choice or on `KitEnv::dark`. Without a choice of
  the application, `PanelTone::default()`, it is dark (`RTP-029`).
- **BCO-005** `panel_theme` SHALL return a `KitTheme` whose `Kit` for every `KitEnv` equals `panel_kit` for it. `TFN-012` and
  `TFN-013` SHALL apply to panels too.
- **BCO-006** `syntax_theme` SHALL give each kind of source text the colour of `interfaces.toml` `[syntax]` in the tone.
  These colours SHALL be the same with increased contrast.
- **BCO-007** Where the Cargo feature `terminal` is on, `ansi_palette` SHALL give Rune's log views the 16 colours, the text,
  the surface and the opacity of dim text of `interfaces.toml` `[terminal]`. The feature SHALL be off by default and SHALL turn on
  `ansi-log` of `rune-kit`. Without it the crate SHALL offer everything else.
- **BCO-008** No function of this feature SHALL panic, and the new public types SHALL be `#[non_exhaustive]`.

## Values and contrast

- **BCO-010** The generator SHALL read each `[[brand]]` and `[[tones]]` entry of `fixtures/brand-values.toml` from
  `brand.yaml`, compare it with the token export, and write it as the constant named there. The causes of `TFN-024`
  and `TFN-025` SHALL apply; the entries come after those of `theme-foundation`, in the order of the fixture, dark before light.
- **BCO-011** Each `[[text]]` in `fixtures/contrast.toml` SHALL reach its `minimum` on the surface of its panel in both
  tones and have its `ratio`; each `[[quiet]]` SHALL have its `ratio`, and `[dim]` its opacity and `ratio`.

## Component list

- **BCO-012** `docs/component-ledger.toml` SHALL name each public type of the pinned Rune revision that builds an element
  from a `Kit` in exactly one family, or in `internal` with other parts that Rune uses only inside a component. If
  Rune adds such a type, a test SHALL fail until the list names it.
- **BCO-013** Each family SHALL have the keys of `interfaces.toml` `[ledger]`. A family in the state `native` SHALL name at least
  one example of the kitchen sink that exists. A family without an example SHALL be `pending` and say what is open.
- **BCO-014** Each entry of `kit_paths` SHALL be a path of the coverage list. A family that reads no `Kit` value SHALL say so in
  `gap`.

## Record

- **BCO-015** The coverage list SHALL have the `[[coverage]]` entries of `interfaces.toml` in place of those of
  `theme-foundation` for the same paths, and its `[[deviation]]` entries in place of the one for "code and terminal panels".
- **BCO-016** `compatibility.toml` SHALL list the feature `terminal` (`TFN-031`).
- **BCO-017** The documentation SHALL explain how to show a code view, a difference view, terminal output and code blocks in
  Markdown with the brand's colours, how to choose the light tone, and where the component list is.

## Quality

- **Usability** (accessibility): 0 kinds of source text and 0 terminal colours apart from "black" and "bright black" are below
  4.5:1 on their panel; text on an accent badge has at least 4.5:1 in every appearance (`BCO-002`, `BCO-011`).
- **Compatibility** (co-existence): with default features, the crate turns on no feature of `rune-kit` (`BCO-007`).
- **Maintainability** (analysability): 100 % of Rune's component types are in the list (`BCO-012`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** the new functions take two closed choices and `KitEnv`. Terminal output and
source text go from the application to Rune and never through this crate. The generator reads more paths from the same
checked files (`TFN-024`). No new threat.

**Data and class:** design values, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
