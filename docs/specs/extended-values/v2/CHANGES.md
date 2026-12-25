# extended-values: changes from v1 to v2

**Rationale:** brand v4.1.0 has a lighter secondary text in the dark appearances, so the deviation that v1 requires no
longer exists.

**Added requirements:** none.

**Changed requirements:** `EXV-009` names `theme-foundation@v5`. `EXV-010` and `EXV-011` keep their text; their fixture
and catalog change. `requirements.md` also has the section `Quality`, which states no new requirement.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `fixtures/brand-values.toml`, `fixtures/contrast.toml`, `interfaces.toml`,
`journeys.md`, `overview.md` and `requirements.md`. New: `CHANGES.md`, `summary.md`, `design/levels.svg`,
`design/levels-before.svg`.

**Values:** no constant changes. The deviation `c.text_muted` against `extended.design.level.floating` is gone, and
`c.text_muted` and `c.text_faint` have a minimum of 4.5 on the four levels.
