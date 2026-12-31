# calm-look: requirements (feature, v2)

Normative, *EARS* style. IDs `CLK-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v4` (`RTA-NNN`) and through it `rune-theme-projectious@v4` (`RTP-NNN`). This feature adds to
`theme-foundation@v9` under its `TFN-034` and changes the values that `interfaces.toml` `[[replaces]]` names. Names, rules and
lists are in `interfaces.toml`, values in `fixtures/`; both prevail for them.

## Selected rows and text

- **CLK-001** Without increased contrast, the field `c.text_accent` in `fixtures/brand-values.toml` `[[brand]]` SHALL have the value given
  there for the appearance, in place of the entry of `TFN-014` that `replaces` names. `accessibility-preferences@v2` gives
  its value with high contrast.
- **CLK-002** Each `[[pair]]` in `fixtures/contrast.toml` SHALL reach its `minimum` and have its `ratio`, computed from the
  built `Kit`. It replaces the pair of `TFN-019` with the same fields, if there is one.
- **CLK-003** Primary text SHALL reach its minimum on the selected row of a table and a tree, as `fixtures/contrast.toml`
  `[[selected]]` gives the row, on each surface named there and in every appearance.

## Flat controls

- **CLK-004** In every `Kit` that the theme returns, `c.submit_highlight` SHALL be fully transparent, so that a submit button has one
  even colour.
- **CLK-005** In every `Kit` that the theme returns, `metrics.switch_look` SHALL equal Rune's `SwitchLook::flat` for the same `Kit`.
- **CLK-006** In every `Kit` that the theme returns, `metrics.radio_look` SHALL equal Rune's `RadioLook::kit` for the same `Kit`, with
  `sheen` and `dot_depth` set to `false`.
- **CLK-014** In every `Kit` that the theme returns, also with increased contrast, `c.submit_hover` SHALL have the value of
  `fixtures/brand-values.toml` and SHALL be opaque, so that a submit button under the pointer has the brand's darker accent.
- **CLK-007** The colours of the track and the knob of a switch SHALL stay those of `theme-foundation@v9`: a knob on a flat track
  reaches at least 3:1 in both positions (`TFN-019`).

## Charts

- **CLK-008** `ThemeOptions::chart_kit` SHALL return a copy of the given `Kit` in which the fields of `interfaces.toml` `[chart]`
  `series` have the five colours of `values::BrandValues::charts` `series`, in this order, and `c.border_weak` has the value
  that `c.border_base` has in the given `Kit`. Every other field SHALL be equal, also text size and contrast.
- **CLK-009** The series SHALL be those of the appearance that the choice of the options resolves to for `dark` of the given `Kit`. If
  that appearance and the `Kit` differ in brightness, as for a dark panel in the choice `Light`, they SHALL be those that the
  choice `System` gives for `dark` of the `Kit`. A second call on the result SHALL change nothing.
- **CLK-010** `chart_kit` SHALL NOT panic, and SHALL accept a `Kit` that this theme did not make.

## Record

- **CLK-011** The coverage list SHALL have the `[[coverage]]` entries of `interfaces.toml` in place of those of `theme-foundation@v9`
  for the same paths, and its `[[deviation]]` entries (`RTA-020`, `RTA-036`).
- **CLK-012** The documentation SHALL say how an application draws a chart, shows a contrast button without a gradient and gives a select
  the height of a text field. It SHALL name the replacement for code that used `c.text_accent` for text in the accent colour.
- **CLK-013** The kitchen sink SHALL show its charts with `chart_kit`, except in Rune's neutral look, and the selects of its form and
  settings page in the height of the text fields.

## Quality

- **Usability** (accessibility): primary text on a selected row has at least 4.5:1 in every appearance (`CLK-003`); white text on a
  submit button has at least 4.5:1 over its whole height, at rest and under the pointer (`CLK-002`, `CLK-004`, `CLK-014`).
- **Functional suitability** (functional appropriateness): 0 charts of the kitchen sink use a status colour or the accent for a series
  that has no such meaning (`CLK-008`, `CLK-013`).
- **Compatibility** (interoperability): an application that used the theme before compiles without a change (`CLK-010`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** one new function, which takes and returns a plain value. No threat applies: nothing is
stored, sent or run.

**Data and class:** design values, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
