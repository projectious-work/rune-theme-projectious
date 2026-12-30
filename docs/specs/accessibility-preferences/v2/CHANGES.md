# accessibility-preferences: changes from v1 to v2

**Rationale:** `calm-look@v1` gives `c.text_accent`, with which Rune tints selected rows, the colour of links. With high contrast
the row would still be reddish, because `v1` fixes the brand's strong accent text for this field.

**Added requirements:** none.

**Changed requirements:** `PRE-005` and `PRE-009` through `fixtures/contrast.toml`: `c.text_accent` has the colour of
`contrast.link`, and its pairs reach 7:1. `PRE-021` and `PRE-022` through `fixtures/preferences.toml`: the entries
`contrast.accent-text.light` and `contrast.accent-text.dark` and their constant are gone, because no field has them any more.

**Retired requirements:** none.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `fixtures/contrast.toml` and `fixtures/preferences.toml`. Added: `design/selection-contrast.png` and
`design/selection-contrast-before.png`. Removed: `design/backdrop.png`, `design/backdrop-before.png`, `design/before.png`,
`design/contrast.png`, `design/contrast-navy.png`, `design/focus-links.png`, `design/focus-links-before.png` and
`design/text.png`.
