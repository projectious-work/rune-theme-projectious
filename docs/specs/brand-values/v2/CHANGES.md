# brand-values: changes from v1 to v2

**Rationale:** the brand has three colour scales with twelve steps each, and an application could not read them from the theme.

**Added requirements:** `BVA-012` (the scales), `BVA-013` (contrast of the steps for text), `BVA-014` (documentation of the
steps).

**Changed requirements:** `BVA-001`, `BVA-003`, `BVA-006`, `BVA-009` and `BVA-010` demand more, because their catalog and fixture
have more entries: the type `Scales`, the field `BrandValues::scales`, `[[scale]]`, the coverage entry `values.scales`, and the
scales in the gallery. `BVA-006` names `theme-foundation@v8` for its causes.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `design/values.png`, `fixtures/brand-values.toml`, `fixtures/contrast.toml`,
`interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and `summary.md`. New: `design/values-before.png`.
