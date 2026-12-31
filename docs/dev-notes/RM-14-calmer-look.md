# RM-14: calmer look

Roadmap item: RM-14. Specifications: `calm-look@v2`, `accessibility-preferences@v2`, `brand-values@v4`. Intended reader:
maintainers.

## 2026-12-30 Implementation

### What it does

A design review of the kitchen sink before 1.0 found places that look like an error although nothing is wrong. Selected rows now
have the colour of links instead of the accent, submit buttons, switches and radio buttons are flat, and
`ThemeOptions::chart_kit` gives Rune's charts the theme's palette and quiet grid lines.

### Decisions

- **`c.text_accent` is the colour of links.** Rune tints selected rows, selected text and matches in trees with this one field and
  has no other. The brand's accent for text moved to `BrandValues::accent_text`, so that nobody loses it.
- **A function for charts instead of other `Kit` values.** Rune draws series in `c.icon_accent` and the four status colours, and
  grid lines in `c.border_weak`, which is also the edge of text fields. Changing them for every view would break messages and
  fields.
- **The series follow the brightness of the given `Kit`.** A dark code panel in a light window needs the dark series.
- **Progress bars stay orange and a switch that is off keeps its colour.** The brand prescribes both. Without its gradient the
  switch looks calmer.
- **Two looks stay with the application.** Rune fixes the height of a select in a form and the gradient of contrast buttons. Both
  are in the list of deviations, and *Getting started* shows the call for each.
- **The flat looks are set after contrast and panel colours,** because Rune's `SwitchLook` holds colours of the palette.

### Conformance

On commit 2a6fe43 a Claude agent that wrote neither the specifications nor the code checked the code against them: it conforms. It
computed the contrast ratios itself, and each of ten faults that it put into a copy failed a test. It found two inexact sentences in
the changelog and this note, which are corrected.

| Requirements | Evidence |
|---|---|
| `CLK-001`, `CLK-002`, `CLK-007` | `tests/contrast.rs`, `tests/acceptance/values.rs`, `tests/acceptance/contrast.rs` |
| `CLK-003` to `CLK-006`, `CLK-008` to `CLK-010` | `tests/calm_look.rs` |
| `CLK-011` | `tests/coverage.rs`, `tests/acceptance/coverage.rs` |
| `CLK-012` | `docs-site/content/docs/getting-started.md`, `docs-site/content/docs/token-mapping.md` |
| `CLK-013` | `demo/kitchen-sink/src/looks.rs`, the stories that use `looks::chart`, and `choice` in `stories/screens.rs` |
| `PRE-005`, `PRE-009`, `PRE-021`, `PRE-022` | `tests/acceptance/preferences.rs`, `xtask/tests/acceptance_workspace.rs` |
| `BVA-001`, `BVA-010`, `BVA-015` | `tests/acceptance_consumer.rs`, `tests/values.rs` |

### Consequences

- **Compatibility:** code compiles without a change. An application that drew accent text with `c.text_accent` gets blue text; the
  changelog names the replacement.
- **Security, migration, operation:** none.

### Follow-up

At each Rune update, check whether Rune got colours for charts, a setting for the height of selects or a colour for a pressed submit
button.

## 2026-12-31 Submit button under the pointer (`calm-look@v2`)

Rune laid white over a submit button on hover and press. In Light its text then had 3.9:1 and 3.5:1, as in all earlier versions.

- **`c.submit_hover` is the brand's `--color-accent-dark`,** opaque. The brand's own accent button does the same; white on it has 5.45:1.
- **The pressed button stays paler in Light** and is in the list of deviations. Rune takes `c.contrast_pressed` for it, which contrast
  buttons and the days of a calendar need pale.

| Requirements | Evidence |
|---|---|
| `CLK-014` | `tests/calm_look.rs` for every choice, preference and environment, also for panels; without the change it fails |
| `CLK-002` | `tests/acceptance/contrast.rs`: the pair of `c.submit_fg` on `c.submit_hover` |
| `CLK-011` | `tests/coverage.rs`, `tests/acceptance/coverage.rs` |
