# RM-10: brand type, spacing, shapes, shadows and motion

Roadmap item: RM-10. Specifications: `theme-foundation@v7` (type, radii, shadows, control sizes, motion) and
`component-spacing@v1` (distances). Intended reader: maintainers of the theme and the brand owner.

## 2026-12-29 Conformance and release in v0.1.0

### What it does

Rune's components show the brand's text styles, corner radii, shadows, control heights, durations and distances in all
three appearances. All of it is in v0.1.0 (`7049e52`). The parts came with pull requests 14 (type, radii, shadows, sizes,
motion), 42 and 46 (brand v4.2.0 and v4.3.0) and 43 (distances).

### Decisions

- **Every distance that a theme can set is one of the brand's nine steps,** also where Rune's default already is one.
  A later change in Rune then changes nothing here.
- **Twelve units from the edge to the text of fields and text areas.** The brand's web text area has 8 above and below, but Rune
  knows one number for all sides.
- **The order inside a shadow list is the edge, then the drop.** Rune paints the first shadow on top, and the drop would
  darken the edge.
- **`increased_contrast` of Rune builds some groups again.** Distances and shadows are therefore set again after it
  (`src/theme.rs`).

### Deviations

Recorded in `docs/token-coverage.toml` and approved by the owner on 2026-12-29 for v0.1.0: distances that are fixed
numbers inside Rune's components, springs in place of the brand's curves, one popup surface for all levels, and text in
controls that is smaller than the brand's body text.

### Conformance

Checked by an agent that wrote neither specification nor code of the distances, with the tests of v0.1.0 (191 passed on Linux
and, for the same commit, `scripts/check.sh` on macOS).

| Requirements | Result | Evidence |
|---|---|---|
| `TFN-014`, `TFN-015` | satisfied | `tests/contrast.rs`, `tests/acceptance/values.rs`, `tests/acceptance/look.rs` |
| `TFN-032` | satisfied | `tests/acceptance/look.rs`: shadows, motion and checkbox against the tables of the specification |
| `TFN-033` | satisfied | `tests/acceptance/look.rs`, `tests/contrast.rs`: text styles, and the font files against their hashes |
| `SPA-001`, `SPA-002`, `SPA-004` | satisfied | `tests/spacing.rs`: every distance against the catalog, Rune's other values, and drawn components at 100 % and 200 % text |
| `SPA-003` | satisfied | `tests/spacing.rs`: scan of the mapping for numbers |
| `SPA-005`, `SPA-006` | satisfied | `tests/coverage.rs`, `tests/acceptance/coverage.rs` |
| `SPA-007` | satisfied | `tests/spacing.rs`: the known distances against the `Debug` output of a `Kit` |

The other requirements of `theme-foundation` belong to RM-1, RM-2 and RM-4.

### Consequences

- **Compatibility:** fields show 8 units less text at the same width. A distance set on a component wins.
- **Security, migration, operation:** none; the feature assigns constants.
- **Documentation:** `docs-site/content/docs/token-mapping.md` and the changelog of 0.1.0-rc.2.

### Follow-up

None in this repository. A spacing scale and a curve for transitions would have to come from Rune.
