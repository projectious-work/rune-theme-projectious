# theme-foundation: changes from v1 to v2

**Rationale:** the owner asked on 2026-12-23 for a finished theme and a kitchen sink of Rune's standard
components. `design-layer@v1` of rune-kit-extended, frozen the same day, requires control edges of at least
3 to 1 and the same edge on Rune's own controls. v1 fixed the weak brand border for them and left all other
values to Rune.

**Added requirements:** `TFN-032`, `TFN-033`.

**Changed requirements:** `TFN-010`, `TFN-011`, `TFN-015`, `TFN-021`, `TFN-024`, `TFN-025`; through the
catalog and fixtures also `TFN-002`, `TFN-003`, `TFN-014`, `TFN-018`, `TFN-019`, `TFN-020`, `TFN-028` and `TFN-031`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`fixtures/brand-values.toml` and `fixtures/contrast.toml`. `FREEZE.sha256` of v1 is not copied.

**Values:** `c.border_weak` is the control edge; submit buttons are accent-solid with white text; layers,
inverse text and quiet borders come from the brand;
Rune moves from `834d403` to `6e57ad7`, the revision agreed with rune-kit-extended (`RTP-024`). The fonts and
the control heights join the brand snapshot in `brand/`.
