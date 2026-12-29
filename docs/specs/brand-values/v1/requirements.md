# brand-values: requirements (feature, v1)

Normative, *EARS* style. IDs `BVA-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v3` (`RTA-NNN`) and through it `rune-theme-projectious@v3` (`RTP-NNN`). This feature adds to
`theme-foundation@v5` as its `TFN-034` allows. Names are in `interfaces.toml`, the origin of the values in
`fixtures/brand-values.toml`; both prevail for them.

## Interface

- **BVA-001** The theme crate SHALL have the public module `values` with exactly the items of `interfaces.toml` `[[item]]`.
  Each struct SHALL be `#[non_exhaustive]`, SHALL have the public fields named there in their order, and SHALL implement
  the traits of `[derives]`.
- **BVA-002** `BrandValues::of` SHALL return the values for the given appearance. For the same appearance it SHALL return
  equal values.
- **BVA-003** Each field SHALL have the value that the pinned brand release has at the place of
  `fixtures/brand-values.toml`, or of `theme-foundation` for constants of that specification, as `interfaces.toml`
  `[values]` assigns it. `spacing`, `text`, `breakpoints` and `motion` SHALL be the same in every appearance.
- **BVA-004** The module SHALL need no Cargo feature, no component library and no environment of a window (`RTA-047`).
- **BVA-005** Every field of each `Kit` that the theme returns SHALL be the same with and without this feature. The theme
  SHALL attach no extension to a `Kit`.

## Generator

- **BVA-006** The generator SHALL read every path that `fixtures/brand-values.toml` names, compare source and export as
  `TFN-025` says, numbers by their value, and write the constants named there to `src/brand.rs`. An invalid value SHALL
  have the causes of `theme-foundation@v5`.

## Contrast and coverage

- **BVA-007** Each pair in `fixtures/contrast.toml` SHALL reach its minimum in every appearance, or SHALL be a deviation
  as `BVA-008` says (`RTP-018`, `RTA-022`).
- **BVA-008** Where the pinned brand release misses the minimum of a pair, the coverage list SHALL have one
  `[[deviation]]` for the text and the level, with the appearances below the minimum, the ratios of all appearances and
  the reason of `interfaces.toml` `[deviation]`. Where it reaches the minimum, there SHALL be none.
- **BVA-010** The coverage list SHALL have the `[[value]]` entries of `interfaces.toml` `[[coverage]]`, with the path prefix
  `values.`.

## Gallery and documentation

- **BVA-009** The kitchen sink SHALL show the values of the open appearance in the story of `interfaces.toml` `[gallery]`.
- **BVA-011** The documentation SHALL show how an application reads the values, and SHALL say that the theme supports no
  component library itself.

## Quality

- **Usability** (accessibility): primary and secondary text reaches at least 4.5:1 on each of the four levels of depth, or
  the exception is listed with its ratio (`BVA-007`, `BVA-008`).
- **Functional suitability** (functional correctness): 0 values differ from the pinned brand release (`BVA-003`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input of an application except the choice of an appearance; the feature
returns constants. The generator reads more places of files that it already checks, with the same limits (*Tampering*,
*Denial of service*). The other threats do not apply: nothing is stored, sent or run.

**Data and class:** design values, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
