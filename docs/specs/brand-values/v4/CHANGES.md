# brand-values: changes from v3 to v4

**Rationale:** `calm-look@v1` gives `c.text_accent` of the `Kit` the colour of links, because Rune tints selected rows with it. The
brand's colour for text in the accent then has no field in the `Kit` any more, and `BVA-001` of `v3` fixes the fields here.

**Added requirements:** `BVA-015` (the field `accent_text` and its contrast).

**Changed requirements:** `BVA-001` through `interfaces.toml`: `BrandValues` has the field `accent_text`, the last one. `BVA-010`: one
more entry of the coverage list.

**Retired requirements:** none.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md` and `fixtures/contrast.toml`.
