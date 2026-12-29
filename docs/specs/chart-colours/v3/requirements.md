# chart-colours: requirements (feature, v3)

Normative, *EARS* style. IDs `CHC-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v3` (`RTA-NNN`) and through it `rune-theme-projectious@v3` (`RTP-NNN`). This feature adds to
`theme-foundation@v5` as its `TFN-034` allows, and gives the colours of `ChartColours` in `brand-values@v1`. Names are in
`interfaces.toml`, values in `fixtures/palette.toml`; both prevail for them.

## Values

- **CHC-014** `BrandValues::of` of `brand-values@v1` SHALL give in `charts` the colours of `fixtures/palette.toml` for the
  appearance: `series`, `gain` and `loss`. They SHALL NOT depend on increased contrast or on a Cargo feature.
- **CHC-003** Each colour of `series`, `gain` and `loss` SHALL have a contrast of at least 3:1 against the page and the
  surface of its appearance, and the ratio of the fixture (`RTP-018`, `RTA-022`).
- **CHC-004** Any two colours of `series` SHALL differ by at least 15 for normal sight and by at least 8 for protan and
  deutan sight, measured as `distance` says.
- **CHC-005** `gain` and `loss` SHALL differ by at least 15 for normal sight and 8 for protan and deutan sight.
- **CHC-006** Each colour of `series` SHALL differ from `gain` and `loss` by at least 12 for normal sight and 7 for
  protan and deutan sight, and SHALL NOT equal a status colour or the accent colour of the brand (`RTP-036`).

## Structure

- **CHC-011** The coverage list SHALL have the entries of `interfaces.toml` `[[coverage]]`: `derived`, with this
  specification as the rule, until a brand release contains the colours (`RTP-007`, `RTA-020`). It SHALL have the
  `[[deviation]]` of `interfaces.toml`, because the brand allows three series and no colours of a chart's own
  (`RTA-036`).
- **CHC-012** `brand/charts.toml` SHALL hold the colours of `fixtures/palette.toml` as `interfaces.toml` `[source]` says,
  and the generator `brand-tokens` SHALL write them to `src/brand.rs` as the constants of `[constants]` (`RTA-012`). If
  the file is not valid, then the generator SHALL fail as `[[error]]` says and write nothing.

## Quality

- **Usability** (accessibility): each colour has at least 3:1 against page and card (`CHC-003`), and the colours of series
  differ by at least 8 for people with red-green colour blindness (`CHC-004`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input of an application; the feature adds constants. The generator
reads one more file of this repository, with the checks and the size limit of `theme-foundation@v5` (*Tampering*,
*Denial of service*). The other threats do not apply: nothing is stored, sent or run.

**Data and class:** colours, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
