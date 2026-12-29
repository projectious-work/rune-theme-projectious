# RM-3: base theme, code panels and component list

Roadmap item: RM-3. Specification: `base-components@v1` (`67f0d07`). Intended reader: maintainers of the theme and the
brand owner.

## 2026-12-29 Implementation for v0.2.0

### What it does

Code and terminal output have the brand's dark panels in every appearance, with a light version on request. Text on accent
badges reaches 4.66:1 in the dark appearances. `docs/component-ledger.toml` lists Rune's 78 component families: 54 with an
example in the gallery, 24 without.

### Decisions

- **A theme around the panel instead of a request to Rune.** Rune's views draw their surface from `c.bg_base` and
  `c.layer_01`, so a second `KitTheme` with these fields is enough.
- **One place for the environment.** Every `Kit` of the crate, that of a panel too, passes through `finished` in
  `src/theme.rs`. Later preferences belong there.
- **The surface of code panels is checked against `scale.midnight.deep.2`** of the token export, because the export has no
  entry of its own for the dark surface.
- **Dim terminal text has the opacity 0.7.** Rune's 0.62 leaves it at 4.40:1 on the light panel.
- **The list is compared with Rune's source,** not with its documentation. The test searches for public `build` functions that
  take a `Kit`.
- **Tests read `theme-foundation` through `tests/common/base_components.rs`,** which applies the changes that the
  specification names. Another feature that changes a value adds its own step there.

### Deviations

New in `docs/token-coverage.toml`: white text on `c.bg_accent` (swiped rows), the terminal colours black and bright black, and
kinds of source text that Rune does not have. The entry for text on accent badges is gone; the one for code panels now says
that the application has to apply them.

### Conformance

Checked by the author of the specification and the code. On commit 01263f8 a Claude agent that wrote
neither of them checked the code against base-components@v1: it conforms. Its one finding was that
`kit_paths` in the component ledger was incomplete, first seen at `number-pad`. The list had left out
subfolders of Rune's source and values that a component reads through a method of `Kit`. All 78
families were read again. For `scroll-bar` nothing was missing: `c.border_hover` and `c.surface_hover`
stand only in comments there.

| Requirements | Evidence |
|---|---|
| `BCO-001`, `BCO-002` | `tests/contrast.rs`, `tests/acceptance/values.rs`, `tests/acceptance/contrast.rs` |
| `BCO-003` to `BCO-007`, `BCO-011` | `tests/panels.rs` |
| `BCO-008` | `tests/acceptance_consumer.rs` |
| `BCO-010` | `xtask/tests/acceptance_generator.rs`, unit tests of `xtask/src/brand_tokens/panels.rs` |
| `BCO-012` to `BCO-014` | `xtask/tests/component_ledger.rs` |
| `BCO-015` | `tests/panels.rs`, `tests/coverage.rs`, `tests/acceptance/coverage.rs` |
| `BCO-016` | `xtask/tests/acceptance_workspace.rs` |
| `BCO-017` | `docs-site/content/docs/`, and the compiled examples of `panel_theme` and `syntax_theme` |

### Consequences

- **Compatibility:** no change needed in applications. Switches, checkboxes, radio buttons and sliders are brighter in the dark
  appearances.
- **Security, migration, operation:** none; the feature assigns constants.

### Follow-up

RM-6 adds examples for the 24 families without one and changes their state in the list.
