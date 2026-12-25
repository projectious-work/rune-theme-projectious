# extended-values: requirements (feature, v2)

Normative, *EARS* style. IDs `EXV-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v2` (`RTA-NNN`) and through it `rune-theme-projectious@v2` (`RTP-NNN`). This feature adds to
`theme-foundation@v5` as its `TFN-034` allows. "Design" is
`rune_kit_extended::view::tokens::Design`. Names are in `interfaces.toml`, values in `fixtures/brand-values.toml`; both
prevail for them.

## Dependency

- **EXV-001** The theme crate SHALL have the Cargo feature `extended`, off by default. While it is off, the dependency
  tree of an application SHALL NOT contain `rune-kit-extended` because of the theme (`RTA-015`).
- **EXV-002** While the feature is on, the theme SHALL depend on `rune-kit-extended` by the tag in `interfaces.toml`
  without turning on any of its features, and the tree SHALL contain one `rune`, one `rune-kit` and one
  `rune-kit-extended` (`RTP-024`).
- **EXV-003** `compatibility.toml` SHALL name the commit of `rune-kit-extended` and the feature that were tested
  (`RTA-044`).
- **EXV-004** The documentation SHALL say how to turn on the feature, and that an application must name
  `rune-kit-extended` by the same tag, with the effect of not doing so.

## Values

- **EXV-005** While the feature is on, each `Kit` that the theme returns SHALL carry a `Design` override. Its fields
  SHALL have the values that `interfaces.toml` `[design]` assigns; every other field SHALL equal `Design::derive` of
  the same `Kit`.
- **EXV-006** While the feature is on, every field of the `Kit` other than `extensions`, which holds the layer, SHALL
  equal that of the `Kit` without the feature, for each environment.
- **EXV-007** While increased contrast is requested, `Design` SHALL be built from the `Kit` with increased contrast;
  the fields of `[design]` SHALL keep their brand values, except shadows, which SHALL be those of that `Kit`.
- **EXV-008** `Design` SHALL be built anew for each appearance and SHALL hold no value of another one (`RTA-042`).
- **EXV-009** The generator SHALL read every path that `fixtures/brand-values.toml` names, compare source and export as
  `TFN-025` says, numbers by their value, and write the constants named there to `src/brand.rs`. An invalid value SHALL
  have the causes of `theme-foundation@v5`.

## Contrast and coverage

- **EXV-010** Each pair in `fixtures/contrast.toml` SHALL reach its minimum in every appearance, computed from the
  built `Kit` (`RTP-018`, `RTA-022`).
- **EXV-011** The coverage list SHALL have one `[[value]]` entry for each group in `interfaces.toml` `[[coverage]]`,
  with the path prefix `extended.`, and the `[[deviation]]` entries of `interfaces.toml` `[[deviation]]`.

## Gallery

- **EXV-012** The kitchen sink SHALL show every story of the catalogue of `rune-kit-extended` for its features
  `patterns`, `workbench`, `data-grid`, `charts-core`, `planning`, `document-view` and `diagrams`, drawn with the
  theme's `Kit` in each appearance (`RTP-021`).

## Quality

- **Usability** (accessibility): primary and quiet text reaches at least 4.5:1 on each of the four levels of depth
  in every appearance (`EXV-010`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input. The new dependency is a repository of the same owner; a moved tag
(*Tampering*) cannot change a build with `Cargo.lock`, and `EXV-003` records the commit. The other threats do not apply.

**Data and class:** design values, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
