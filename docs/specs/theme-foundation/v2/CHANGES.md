# theme-foundation: changes from v1 to v2

**Rationale:** the owner asked on 2026-12-23 for a finished theme and a kitchen sink of Rune's standard
components. `design-layer@v1` of rune-kit-extended, frozen the same day, requires control edges of at least 3 to 1
and the same edge on Rune's own controls. v1 fixed the weak brand border for them and left all other values to Rune.

**Added requirements:** `TFN-032`, `TFN-033`.

**Changed requirements:** `TFN-011`, `TFN-015`; through the catalog and fixtures also `TFN-002`, `TFN-003`, `TFN-014`,
`TFN-018`, `TFN-019`, `TFN-020`, `TFN-025` and `TFN-031`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`fixtures/brand-values.toml` and `fixtures/contrast.toml`. `FREEZE.sha256` of v1 is not copied.

**Values:** `c.border_weak` is the control edge; submit buttons are accent-solid with white text; layers,
inverse text and quiet borders come from the brand; Rune is at `24916ef`, the revision of rune-kit-extended.
