# accessibility-preferences: requirements (feature, v1)

Normative, *EARS* style. IDs `PRE-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v4` (`RTA-NNN`) and through it `rune-theme-projectious@v4` (`RTP-NNN`). This feature adds to and
changes `theme-foundation@v8` as its `TFN-034` allows, and scales and loosens text as `SPA-002` of
`component-spacing@v2` allows; `interfaces.toml` `[[replaces]]` lists each change. Names are in
`interfaces.toml`, colours in `fixtures/contrast.toml` and values in `fixtures/preferences.toml`; they prevail for them.

A preference is **unset** while its field is `None`. **High contrast is on** if `high_contrast` is `Some(true)`, or if it is
unset and `KitEnv::increased_contrast` is `true`.

## Interface

- **PRE-001** The types `Preferences`, `TextSize` and `WindowTheme` SHALL be public at the crate root, and they and
  `ThemeOptions` SHALL have the members of `interfaces.toml` `[[item]]`. `Preferences` and `TextSize` SHALL be plain values
  that the crate does not save (`RTA-017`).
- **PRE-002** `ThemeOptions::new` SHALL have the preferences of `Preferences::new`: every optional one unset, the others
  `false`. Each builder method of `ThemeOptions` SHALL change only its own value.
- **PRE-003** Each preference SHALL work independently of the others, in every appearance. The rules below hold for
  every `Kit` that `ThemeOptions` returns or puts into a `KitTheme`, except that another specification MAY fix the page and
  text colours of code and terminal panels.
- **PRE-004** With every preference unset or `false`, and an environment without increased contrast and with a text scale of
  1, each `Kit` SHALL be the one that it is without this feature.

## High contrast

- **PRE-005** While high contrast is on, the fields of `fixtures/contrast.toml` `[[colour]]` SHALL have the colour given there
  for the appearance, and `Kit::is_increased_contrast` SHALL be `true`. Every other palette field SHALL keep its value.
- **PRE-006** While high contrast is on, the focus ring SHALL be 3 units wide and 2 units outside, in
  `metrics.focus_ring` and in `focus_width` and `focus_offset` of `metrics.field`.
- **PRE-007** While high contrast is on, the edges in the shadow lists, the checkbox and the groups of `component-spacing@v2`
  SHALL follow the changed palette. Heights, distances, radii, shadows and motion SHALL stay.
- **PRE-008** If `high_contrast` is `Some(false)`, the `Kit` SHALL ignore `KitEnv::increased_contrast`.
- **PRE-009** While high contrast is on, each `[[pair]]` of `fixtures/contrast.toml` SHALL reach its minimum in every
  appearance, and have the ratio given there, if any, rounded down to two decimals.

## Text

- **PRE-010** The `Kit` SHALL be scaled as Rune's `Kit::with_text_scale` does, by the factor of `text_size`; while it is unset, by
  the factor of `TextSize::nearest(KitEnv::text_scale)`.
- **PRE-011** `TextSize::nearest` SHALL return the step whose factor is closest to the argument, the larger one if two are
  equally close. For negative infinity and for a value that is not a number it SHALL return `Normal`, for positive
  infinity `Double`.
- **PRE-012** If an application calls `KitTheme::with_text_scale`, its scale SHALL win over the preference and the
  system.
- **PRE-013** While `loose_text_spacing` is `true`, each style of `Kit::ty` SHALL, before scaling, have a letter spacing of 0.12
  times its size, and a line height of 1.5 times its size or its usual one if that is larger. The same SHALL hold for
  `style` of `metrics.text_area`. `label` of `metrics.keybind` SHALL have the letter spacing of `ty.small_medium` and keep
  its line height; `title` of `metrics.dialog` SHALL stay unset.
- **PRE-014** At each `TextSize`, with and without loose spacing, a `Button`, `TextInput`, `Select` and `SegmentedControl` of
  Rune Kit, each with its default size and one line of text, in a column without a set height, SHALL be at least as
  high as the line height of `ty.ui` in the same `Kit`.

## Links

- **PRE-015** `Preferences::link_underline` SHALL return `LinkUnderline::Always` if `underlined_links` is `true` or if the given
  `Kit` has increased contrast, and `LinkUnderline::Hover` otherwise.

## Motion and transparency

- **PRE-016** When `WindowTheme::show` builds a view while `reduced_motion` is set, it SHALL give Rune that value for the
  window in place of the system's. While it is unset, it SHALL leave Rune's setting as it is, so that the system's or the
  application's own holds.
- **PRE-017** While `reduced_transparency` is `Some(true)`, `c.scrim` SHALL have the colour and opacity of
  `fixtures/preferences.toml`; otherwise it SHALL be unchanged. The theme SHALL set no blur behind popups.
- **PRE-018** While `reduced_transparency` is unset, `WindowTheme::show` SHALL use the value of
  `Cx::system_reduced_transparency`, also when it changes while the application runs. A `Kit` or `KitTheme` from
  `ThemeOptions` SHALL treat an unset value as `Some(false)`, because `KitEnv` does not have it.
- **PRE-019** `WindowTheme::show` SHALL apply its theme with Rune's `with_kit`, and SHALL return what the given function
  returns. While neither a preference nor the system changes, repeated calls SHALL use the same `KitTheme`, so
  that Rune can keep what it has built.
- **PRE-020** When an application replaces its `WindowTheme` by one with other preferences, the next frame SHALL show them,
  and the focus of a keyed field SHALL be unchanged. The scroll position of a keyed list SHALL be unchanged too, or the
  largest that its new height allows.

## Values and record

- **PRE-021** `brand/supplement.toml` SHALL have the entries of `fixtures/preferences.toml` after those of
  `theme-foundation@v8`, each with the line of the brand's style sheet at the pinned release (`RTA-032`). The generator
  SHALL write them to `src/brand.rs` with the constants named in `interfaces.toml` `[constants]`.
- **PRE-022** The generator SHALL check these entries after those of `theme-foundation@v8`, in the order of the fixture, and
  unknown names last. An entry that is missing, there twice, or not in the format of `interfaces.toml` `[supplement_rules]`
  SHALL stop it with the cause `invalid-supplement` of `theme-foundation@v8`.
- **PRE-023** The coverage list SHALL have the rules of `interfaces.toml` `[[coverage]]` in place of the earlier ones, and
  one entry for each `[[deviation]]`. Every other entry SHALL stay as it is and describe the `Kit` without preferences;
  `[under_preferences]` gives the origin and rule of the values that a preference changes.
- **PRE-024** The documentation SHALL show how an application offers the preferences, what follows the system, and what
  the deviations mean for it, on the pages of `interfaces.toml` `[documentation]`.

## Quality

- **Usability** (accessibility): with high contrast, primary, secondary and link text reaches at least 7:1 on all four
  surfaces, accent text at least 4.5:1, and edges and focus ring at least 3:1 (`PRE-009`).
- **Usability** (accessibility): text can be enlarged to 200 % in 5 steps (`PRE-010`, `PRE-014`).
- **Reliability** (faultlessness): no value of a preference or of the environment makes the theme panic; 0 values
  of `f32` for the text scale lead to a size outside 100 % to 200 % (`PRE-011`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** input are the preferences of the application and the settings that Rune
reads from the system. Types and the limit of `PRE-011` keep them in range (*Tampering*, *Denial of service*). The generator
reads more entries of a file that it already reads, with its existing limits. The other threats do not apply: nothing is sent or run.

**Data and class:** design values, public. Preferences can say something about a person's health. The theme keeps them in
memory only and does not log them; an application that saves them is responsible for them. **Retention and deletion:**
nothing is stored. **Secrets, authentication, authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
