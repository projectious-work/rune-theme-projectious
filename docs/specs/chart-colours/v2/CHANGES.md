# chart-colours: changes from v1 to v2

**Rationale:** v1 could not be built. It put the colours behind the feature `extended`, but `ChartTokens` exists in
`rune-kit-extended` only with `charts-core`, which `extended` does not turn on. v2 has the feature `charts` for them.

**Added requirements:** `CHC-013`.

**Changed requirements:** `CHC-001`, `CHC-010`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md` and `requirements.md`.
`FREEZE.sha256` of v1 is not copied.

**Values:** none changes.
