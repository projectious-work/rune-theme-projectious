# chart-colours: changes from v2 to v3

**Rationale:** the theme no longer supports rune-kit-extended (`ADR-0004`), so the colours are public values. v2 also said
wrongly that the brand has no colours for charts.

**Added requirements:** `CHC-014` (colours in `BrandValues::charts`).

**Changed requirements:** `CHC-011` demands other paths and a deviation from the brand's rule of three series.
`requirements.md` also has the section `Quality`, which states no new requirement. `CHC-012` names
`theme-foundation@v5` for its limits.

**Retired requirements:** `CHC-001`, `CHC-002` (`ChartTokens`), `CHC-010` (place beside `Design`) and `CHC-013` (Cargo
feature `charts`).

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md` and `requirements.md`. New:
`summary.md`. The palette, its measured values and the picture are the same.
