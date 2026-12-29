# theme-foundation: changes from v7 to v8

**Rationale:** the features up to version 1.0 are built at the same time. Each of them can change a value in its own
specification now, without a new version of this one. The version of the packages is no longer fixed, so that there can be
a release after v0.1.0.

**Added requirements:** none.

**Changed requirements:** `TFN-001` (version of the packages), `TFN-027` (the notice that the theme is not complete ends
with 1.0.0) and `TFN-034` (another feature specification may also change values).

**Retired requirements:** none.

**Files that differ from v7:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md` and `summary.md`. Removed: `design/menu.png`, `design/menu-before.png`, `design/switch.png` and
`design/switch-before.png`. The fixtures are the same.
