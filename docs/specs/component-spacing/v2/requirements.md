# component-spacing: requirements (feature, v2)

Normative, *EARS* style. IDs `SPA-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v4` (`RTA-NNN`) and through it `rune-theme-projectious@v4` (`RTP-NNN`). This feature adds to
`theme-foundation`, from the version whose `TFN-015` leaves `padding_x` of `metrics.field` to another feature. Names and
values are in `interfaces.toml`, which prevails for them. A **step** is one of the nine distances of the brand (`SPACING`
of `brand-values@v1`).

## Values

- **SPA-001** In each `Kit` that the theme returns, every field of `interfaces.toml` `[[distance]]` SHALL have the value of
  its step, in every appearance and environment.
- **SPA-002** Every other field of the groups in `[[distance]]` SHALL have the value that Rune's function `kit` of the
  group gives for the same `Kit`, except the fields of `metrics.field` that `theme-foundation` fixes. This SHALL hold for the
  usual text size and spacing, that is, while `Kit::text_scale` is 1 and no feature loosens the text. Another feature specification MAY scale the text and the measures that hold it, and MAY
  change its spacing, if it names both; the fields of `[[distance]]` SHALL keep their value then too.
- **SPA-003** The mapping SHALL take each value from the generated constant `SPACING` and not from a number (`RTA-012`).
- **SPA-004** A distance that an application sets on a single component SHALL win over the theme's.

## Record

- **SPA-005** The coverage list SHALL give the groups in `[[distance]]` the rule of `[coverage]` in place of the one in
  `theme-foundation` (`RTA-020`).
- **SPA-006** The coverage list SHALL have the `[[deviation]]` of `interfaces.toml` for distances that Rune does not let a
  theme set (`RTA-036`). The documentation SHALL name it.
- **SPA-007** If a new Rune revision adds a field for a distance to a group of `metrics`, then a test SHALL fail until this
  specification or the coverage list names it.

## Quality

- **Functional suitability** (functional correctness): 0 distances in `Kit::metrics` that are paddings or gaps lie outside
  the brand's steps, apart from 0 (`SPA-001`).
- **Usability** (accessibility): text in a component is not cut off by the new distances at text sizes up to 200 %
  (`SPA-001`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input; the feature assigns constants. No threat applies: nothing is stored,
sent or run.

**Data and class:** design values, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
