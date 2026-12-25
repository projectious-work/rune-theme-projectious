# chart-colours: requirements (feature, v2)

Normative, *EARS* style. IDs `CHC-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v2` (`RTA-NNN`) and through it `rune-theme-projectious@v2` (`RTP-NNN`). This feature adds to
`theme-foundation@v3` as its `TFN-034` allows. Names are in `interfaces.toml`, values in `fixtures/palette.toml`; both
prevail for them.

## Values

- **CHC-001** Where the Cargo feature `charts` is on, each `Kit` of the theme SHALL carry `ChartTokens` with the values
  of `chart_tokens` for its appearance. Every other field SHALL equal `ChartTokens::derive` of the same `Kit`.
- **CHC-002** With increased contrast, `series`, `gain`, `loss` and the ends of the ramps SHALL keep their values, and
  every other field SHALL equal `ChartTokens::derive` of the `Kit` with increased contrast.
- **CHC-003** Each colour of `series`, `gain` and `loss` SHALL have a contrast of at least 3:1 against the page and the
  surface of its appearance, and the ratio of the fixture (`RTP-018`, `RTA-022`).
- **CHC-004** Any two colours of `series` SHALL differ by at least 15 for normal sight and by at least 8 for protan and
  deutan sight, measured as `distance` says.
- **CHC-005** `gain` and `loss` SHALL differ by at least 15 for normal sight and 8 for protan and deutan sight.
- **CHC-006** Each colour of `series` SHALL differ from `gain` and `loss` by at least 12 for normal sight and 7 for
  protan and deutan sight, and SHALL NOT equal a status colour or the accent colour of the brand (`RTP-036`).

## Structure

- **CHC-010** `ChartTokens` SHALL be attached beside the `Design` of `extended-values@v1`. While `charts` is off,
  the feature `extended` SHALL be as `extended-values@v1` gives it. Every other value SHALL stay the same with it.
- **CHC-013** The theme crate SHALL have the Cargo feature `charts`, off by default, which turns on `extended` and the
  feature `charts-core` of `rune-kit-extended`, and no other feature of that crate. `compatibility.toml` SHALL name both.
- **CHC-011** The coverage list SHALL have the entries of `interfaces.toml` `[[coverage]]`: `derived`, with this
  specification as the rule, until a brand release contains the colours (`RTP-007`, `RTA-020`). It SHALL NOT have the
  deviation `extended.chart.series`, which this feature resolves.
- **CHC-012** `brand/charts.toml` SHALL hold the colours of `fixtures/palette.toml` as `interfaces.toml` `[source]` says,
  and the generator `brand-tokens` SHALL write them to `src/brand.rs` as the constants of `[constants]` (`RTA-012`). If
  the file is not valid, then the generator SHALL fail as `[[error]]` says and write nothing.

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input of an application; the feature adds constants. The generator
reads one more file of this repository, with the checks and the size limit of `theme-foundation@v3` (*Tampering*,
*Denial of service*). The other threats do not apply: nothing is stored, sent or run.

**Data and class:** colours, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
