# rune-theme-projectious: changes from v2 to v3

**Rationale:** the owner decided on 2026-12-25 that the theme works without rune-kit-extended, and on 2026-12-29 that
the next release is built that way (`ADR-0004`).

**Added requirements:** `RTP-038` (Rune alone) and `RTP-039` (public brand values).

**Changed requirements:** `RTP-001` also names spacing. `RTP-003`, `RTP-009`, `RTP-016`, `RTP-021`, `RTP-024`, `RTP-035`
and `RTP-036` no longer speak of rune-kit-extended. `requirements.md` also has the section `Quality`, which states no new
requirement.

**Retired requirements:** `RTP-008` (values for rune-kit-extended).

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml` (surface `brand-values` in place of `extended-values`),
`journeys.md` (J6, and the section `Verification`), `overview.md` and `requirements.md`. New: `CHANGES.md`, `summary.md`,
`diagrams/context.toml`, `diagrams/containers.toml`.
