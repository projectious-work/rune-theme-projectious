# rune-theme-architecture: changes from v2 to v3

**Rationale:** the theme depends on Rune only (`rune-theme-projectious@v3`, `ADR-0004`).

**Added requirements:** `RTA-046` (no component library) and `RTA-047` (module `values`).

**Changed requirements:** `RTA-004` names the Rune revision in use, `6e57ad7`. `RTA-006`, `RTA-014`, `RTA-020`, `RTA-041`,
`RTA-042`, `RTA-043` and `RTA-044` no longer speak of rune-kit-extended. `requirements.md` also has the section `Quality`,
which states no new requirement.

**Retired requirements:** `RTA-015` (Cargo feature `extended`).

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml` (module `values` in place of `extended`, no external
`rune-kit-extended`, no example `full-gallery`, a stricter check `one-rune`, the key `extended` gone from the
compatibility record), `journeys.md`, `overview.md` and `requirements.md`. New: `CHANGES.md`, `summary.md`,
`diagrams/context.toml`, `diagrams/containers.toml`, `diagrams/modules.toml`. Removed: `diagrams/context.md`,
`diagrams/containers.md`, `diagrams/appearance-change.md`; the last is a paragraph in `requirements.md` now.
