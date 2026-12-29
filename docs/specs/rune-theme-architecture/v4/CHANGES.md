# rune-theme-architecture: changes from v3 to v4

**Rationale:** the features up to version 1.0 need two corrections. A `KitTheme` that an application keeps cannot notice that
the system asks for less motion, and the gallery is an application of its own, not an example of the theme crate.

**Added requirements:** `RTA-048` (checks of the gallery).

**Changed requirements:** `RTA-010` (the gallery is an application in `demo/`), `RTA-017` (preferences may use types of Rune)
and `RTA-034` (module `theme` reads reduced motion and transparency itself).

**Retired requirements:** none.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `diagrams/containers.toml`, `diagrams/context.toml`,
`diagrams/modules.toml`, `interfaces.toml` (container and release check `gallery`, no example `base-gallery`, and no fixed
release of the brand or of Tabler, because the feature specifications name them), `journeys.md`, `overview.md`,
`requirements.md` and `summary.md`.
