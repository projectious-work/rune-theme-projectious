# extended-values: changes from v1 to v2

**Rationale:** the theme no longer supports rune-kit-extended (`ADR-0004`). This is the last version; its successors are
`brand-values@v1` here and `projectious-theme@v1` in rune-kit-extended.

**Added requirements:** `EXV-013`, which states the end.

**Changed requirements:** none.

**Retired requirements:** `EXV-001` to `EXV-012`, that is all of v1.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md` and `requirements.md`. New:
`CHANGES.md`, `summary.md`. Removed: `fixtures/brand-values.toml` and `fixtures/contrast.toml`; the first lives on in
`brand-values@v1` with places instead of numbers.
