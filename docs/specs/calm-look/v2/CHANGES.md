# calm-look: changes from v1 to v2

**Rationale:** Rune lays white over a submit button under the pointer. In Light its white text then has only 3.9:1. The brand
makes the button darker there, with a colour of its own (`--color-accent-dark`, "hover and pressed"), on which white has 5.45:1.

**Added requirements:** `CLK-014` (the colour of a submit button under the pointer).

**Changed requirements:** `CLK-001`, `CLK-002` and `CLK-011` through the fixtures and `interfaces.toml`: `c.submit_hover` has the brand's
value, one contrast pair checks it, and the coverage list has a deviation for the pressed button, whose colour Rune fixes.

**Retired requirements:** none.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `fixtures/brand-values.toml`, `fixtures/contrast.toml`, `interfaces.toml`,
`journeys.md`, `overview.md`, `requirements.md`, `summary.md`, `design/controls.png` and `design/controls-before.png`. Removed:
`design/charts.png`, `design/charts-before.png`, `design/selection.png` and `design/selection-before.png`, because what they show stays
as in v1.
