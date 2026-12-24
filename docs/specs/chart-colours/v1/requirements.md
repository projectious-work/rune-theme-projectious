# chart-colours: requirements (feature, v1)

Normative, *EARS* style. IDs `CHC-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v1` (`RTA-NNN`) and through it `rune-theme-projectious@v1` (`RTP-NNN`). Names are in
`interfaces.toml`, values in `fixtures/palette.toml`; both prevail for them.

## Values

- **CHC-001** Where the Cargo feature `extended` is on, each `Kit` of the theme SHALL carry `ChartTokens` with the values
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

- **CHC-010** While the feature `extended` is off, `rune-kit-extended` SHALL NOT be in the dependency tree
  (`RTA-015`). While it is on, the tree SHALL contain one `rune` and one `rune-kit` (`RTP-024`).
- **CHC-011** `compatibility.toml` SHALL name the commit of `rune-kit-extended` that was tested (`RTA-044`).
- **CHC-012** The coverage list SHALL give each field of `ChartTokens` its origin: `derived`, with this specification
  as the rule, for the values of `chart_tokens`, until a brand release contains them (`RTP-007`, `RTA-020`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input; the feature adds constants. The new dependency
`rune-kit-extended` is a repository of the same owner, pinned by its full commit hash (*Tampering*). The other threats
do not apply: nothing is read, stored, sent or run.

**Data and class:** colours, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
