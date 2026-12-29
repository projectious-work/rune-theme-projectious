# RM-11: chart palette proposal

Roadmap item: RM-11. Specification: `chart-colours@v3`. Intended reader: the brand owner and maintainers.

## 2026-12-29 Conformance, answer of the brand and release in v0.1.0

### What it does

`BrandValues::of(appearance).charts` has five colours for series and one each for rising and falling values. They are in
v0.1.0. The colours came with pull request 28 and moved to the module `values` with pull request 37.

### Decisions

- **The owner chose the five hues on 2026-12-25:** blue, ochre, lilac, teal and plum, beside the status colours.
- **Correction:** v1 and v2 of the specification say that the brand has no colours for charts. That was wrong; it allows
  three series from its own scales and no fourth. v3 lists the difference as a deviation.
- **The palette was proposed to the brand on 2026-12-29.** Brand v4.3.0 publishes its three series as `--chart-1` to
  `--chart-3` and takes neither the five nor gain and loss. This answers the open point of v3. The theme keeps its
  palette, because charts with four or five series would have no colours otherwise. The owner approved the
  deviation for v0.1.0.

### Conformance

Checked by an agent that wrote neither specification nor code, with the tests of v0.1.0 (191 passed on Linux and, for the same
commit, `scripts/check.sh` on macOS).

| Requirements | Result | Evidence |
|---|---|---|
| `CHC-003` to `CHC-006` | satisfied | `tests/charts.rs`: contrast, distances for normal and red-green blind sight, no status colour |
| `CHC-011` | satisfied | `tests/values.rs`, `tests/coverage.rs` |
| `CHC-012` | satisfied | `xtask/tests/brand_tokens.rs`, `xtask/src/brand_tokens/charts.rs` |
| `CHC-014` | satisfied | `tests/charts.rs` |

**Known limit:** gain and loss are the closest important pair for red-green colour blindness (9.4 to 10.0). Whoever draws
a chart adds a second sign, such as hollow and filled candles.

### Consequences

- **Compatibility:** another palette would change how charts look, but no name.
- **Security, migration, operation:** none; the feature adds constants.
- **Documentation:** `docs-site/content/docs/token-mapping.md`.

### Follow-up

None.
