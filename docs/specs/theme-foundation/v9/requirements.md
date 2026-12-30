# theme-foundation: requirements (feature, v9)

Normative, *EARS* style. IDs `TFN-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v4` (`RTA-NNN`) and through it `rune-theme-projectious@v4` (`RTP-NNN`).

This feature delivers the crate, the generator, the choice of appearance, and a theme for every Rune Kit
component: colours, corner radii, shadows, motion, control sizes and fonts (RM-1, RM-2, RM-10 without the
brand's spacing, RM-4 without icons). It may be released in a 0.y.z version (`RTP-025`) before the later work,
once `RTA-031` is met. Reporting a font that could not be registered (`RTP-020`), icons (RM-4), dark code and
terminal panels (RM-3) and preferences (RM-5) belong to other specifications.

## Additions by other features

- **TFN-034** Another feature specification of this repository MAY add public items, Cargo features,
  dependencies, constants of `src/brand.rs`, snapshot files, generator causes and entries of the
  coverage list, and MAY remove a deviation that it resolves. It MAY also give a `Kit` field another value than
  this specification, always or under a condition such as a preference, with a ratio, an origin and a rule
  of the coverage list to match, and MAY change what `TFN-012` and `TFN-013` say about contrast and text size.
  It SHALL name each addition and each change in its own catalog or fixtures, and each change with the requirement
  or fixture entry that it replaces. Where this specification says "exactly" or "no others", it means its own
  content together with these additions and changes. Two feature specifications SHALL NOT give the same field different values
  under the same condition.

## Crate

- **TFN-001** The repository root SHALL be the package `rune-theme-projectious` (library
  `rune_theme_projectious`), and the workspace's only other member SHALL be `xtask` (program). Both
  SHALL have the same version, which is that of the newest release or of the release in preparation, licence `MIT`
  and `publish = false`.
- **TFN-002** The theme crate's public interface SHALL be exactly the items in `interfaces.toml`
  `[[item]]`, all at the crate root. The modules themselves SHALL be private.
- **TFN-003** An application that names the pinned Rune revision and depends on the theme crate by path
  or by Git commit SHALL compile, and its dependency tree SHALL contain one `rune` and one `rune-kit`.
- **TFN-004** `BRAND_RELEASE` SHALL equal the `tag` in `brand/source.toml`, which is `v4.3.0`.

## Appearance and choice

- **TFN-005** `Appearance` SHALL have the variants `Light`, `NavyDark` and `DeepDark`.
  `Appearance::is_dark` SHALL return `false` for `Light` and `true` for the others.
- **TFN-006** `AppearanceChoice` SHALL have the variants `System`, `Light`, `NavyDark` and `DeepDark`.
  Its default SHALL be `System`.
- **TFN-007** `AppearanceChoice::resolve(system_dark)` SHALL return the result in this table.

  | Choice | `system_dark = false` | `system_dark = true` |
  |---|---|---|
  | `System` | `Light` | `NavyDark` |
  | `Light` | `Light` | `Light` |
  | `NavyDark` | `NavyDark` | `NavyDark` |
  | `DeepDark` | `DeepDark` | `DeepDark` |

- **TFN-008** `Appearance::all` and `AppearanceChoice::all` SHALL return every variant once, in the
  order of `TFN-005` and `TFN-006`.
- **TFN-009** `AppearanceChoice::color_scheme` SHALL return the Rune `ColorScheme` that makes the
  window's native parts, such as the title bar, match: `System` for `System`, `Light` for `Light`, and
  `Dark` for `NavyDark` and `DeepDark`.

## Theme

- **TFN-010** `ThemeOptions` SHALL hold the appearance choice, `System` by default. `kit(env)` SHALL return
  the `Kit` for the appearance `choice.resolve(env.dark)`, and `Kit::dark` SHALL equal `is_dark` of that
  appearance. `kit_theme()` SHALL return a `KitTheme` whose `Kit` for every `KitEnv` equals `kit` for
  that environment in every field that `TFN-014`, `TFN-015`, `TFN-032` and `TFN-033` name.
- **TFN-011** Each `Kit` SHALL start from Rune's `Kit::from_palette_focus`. Its seed SHALL be the
  fixture's values of `c.page`, `c.text_base` and `c.icon_accent` for the appearance, and its focus
  SHALL be `PaletteFocus::Custom` with `c.border_focus`. The fields of `TFN-014`, `TFN-015`,
  `TFN-032` and `TFN-033` are then assigned.
- **TFN-012** While `KitEnv::increased_contrast` is `true`, the `Kit` SHALL equal, in every palette field
  and in `Kit::is_increased_contrast`, the result of Rune's `Kit::increased_contrast` applied to the `Kit`
  for the same environment without it.
- **TFN-013** The theme SHALL ignore `KitEnv::accent`, so that the system's accent colour does not
  replace the brand's, and `KitEnv::text_scale`, which RM-5 handles. An application can still call
  `KitTheme::with_text_scale`.
- **TFN-014** Without increased contrast, each field in `fixtures/brand-values.toml` SHALL have the
  value given there for the appearance, for both values of `KitEnv::srgb_blend`. `Color::hex` SHALL
  return the fixture's colour followed by `ff`; radii SHALL be equal as `f32`.
- **TFN-015** The keyboard focus ring SHALL have the brand's width and offset, both 2 units
  (`FOCUS_RING_WIDTH` and `FOCUS_RING_OFFSET` of `fixtures/brand-values.toml`): in
  `metrics.focus_ring`, and in `focus_width` and `focus_offset` of `metrics.field`. The other values of
  `metrics.field` SHALL be those of Rune's `FieldMetrics::kit` for the same `Kit`, except the heights of
  `interfaces.toml` `[metrics]` and `padding_x`, which another feature specification of `TFN-034` MAY give;
  that specification then also gives the rule of `metrics.field` in the coverage list. `metrics.button` and `metrics.icon_button` SHALL have the values of
  `[metrics.button]` and `[metrics.icon_button]`.
- **TFN-032** Shadows SHALL have the geometry and opacity that the brand's shadows have for the appearance, and hover, press, control,
  overlay and disclosure motion the brand's durations, as `interfaces.toml` `[elevation]` and `[motion]` assign
  the `[[measure]]` entries of `fixtures/brand-values.toml`. Each edge SHALL have the colour that its palette
  field has in the finished `Kit`, also with increased contrast. `Kit::ring` SHALL be `None`. A checked
  checkbox SHALL have its fill and border in `c.bg_accent` and its mark in `c.submit_icon`; its other colours
  SHALL be those of Rune's `CheckboxColors::kit`. Outline buttons, which Rune draws in `c.border_muted`, are a
  recorded deviation (`TFN-020`).
- **TFN-033** `FONTS` and `FAMILIES` SHALL supply Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono from
  the pinned brand release, with their licences in the repository, byte for byte as `[[snapshot.file]]`
  records them. `Kit::ty` SHALL have the values of `interfaces.toml` `[type]`; `ty.ui_medium` and
  `ty.body_medium`, which Rune uses for the labels of most buttons and for titles, SHALL use Plus Jakarta Sans. The files are
  WOFF2, which Rune reads only if the application turns on its feature `woff2` (`RTA-005` forbids the theme
  to do so); the documentation SHALL say so. Without the fonts the theme SHALL still work, in the
  application's own fonts.

## Changing the appearance

- **TFN-029** When an application applies a `KitTheme` from `kit_theme()` with Rune's `with_kit` to one
  part of its view, elements inside that part SHALL get the theme's values and elements outside it
  Rune's neutral values.
- **TFN-016** When a running application replaces its `KitTheme` with one for another choice, the next
  frame SHALL show the new appearance, and the scroll position of a keyed list and the keyboard focus
  of a keyed field SHALL be unchanged.
- **TFN-017** While the choice is `System`, a change of the system setting SHALL change the appearance
  in the next frame without a call to this crate, with the same state kept as in `TFN-016`.

## Coverage and contrast

- **TFN-018** `docs/token-coverage.toml` SHALL have the format in `interfaces.toml` `[coverage]`: one
  `[[value]]` entry for every field path, with the origin that `[[coverage.origins]]` gives it. A test SHALL
  compare the paths with the field names in the `Debug` output of a `Kit`, which include fields that other
  crates cannot access. If they differ, the test SHALL fail and name each missing or unknown path.
- **TFN-019** Tests SHALL compute every `[[pair]]` in `fixtures/contrast.toml` from the built `Kit`.
  Each ratio SHALL be at least its `minimum` and, rounded down to two decimals, equal to `ratio`.
- **TFN-020** The coverage list SHALL have one `[[deviation]]` entry for each `[[deviation]]` in
  `fixtures/contrast.toml`, with the same target, background,
  appearances and ratios (rounded down to two decimals), and one for each
  `[[coverage.deviations]]` in `interfaces.toml`. It SHALL have no others. Tests SHALL compute the
  ratios from the built `Kit`.

## Generator

- **TFN-021** `brand/brand.yaml`, `brand/tokens.json`, `brand/fonts/`, `brand/source.toml` and
  `brand/supplement.toml` SHALL hold the brand's source, its export, its fonts with their licences, the source
  record and the supplement given in
  `interfaces.toml` `[snapshot]` and `[supplement]`.
- **TFN-022** When the generator runs without `--check`, it SHALL write `src/brand.rs`. The file SHALL start
  with a notice that it is generated, the brand release, commit and SHA-256. Two runs SHALL write identical
  bytes.
- **TFN-023** When the generator runs with `--check`, it SHALL write nothing. It SHALL exit 0 if `brand.rs`
  equals what it would write, and fail with cause `stale` if it differs or does not exist.
- **TFN-024** If a cause in `interfaces.toml` `[[error]]` occurs, the generator SHALL print its message
  to standard error, exit with the status given there, and leave `brand.rs` unchanged.
- **TFN-025** The generator SHALL read every `source` path that `fixtures/brand-values.toml` names from
  `brand.yaml`, and SHALL fail with cause `mismatch` if the value at its `export` path differs, letter
  case aside. It SHALL ignore other content of both files. It SHALL read every value of the supplement.

## Example and documentation

- **TFN-026** `examples/consumer-minimal.rs` SHALL be an application with one control for each choice, a
  text field and a list that scrolls. It SHALL contain no colour value, apply the choice with
  `ThemeOptions`, and pass `color_scheme` to the window.
- **TFN-030** `examples/switch-cost.rs` SHALL change the choice 100 times in a headless application with
  the view of `TFN-026`, measure each time from replacing the `KitTheme` to the end of the next frame,
  and print two lines: `median: <ms> ms` and `max: <ms> ms`, with two decimals.
- **TFN-031** `compatibility.toml` SHALL have the content of `interfaces.toml` `[compatibility]`. `features`
  SHALL have the value there unless a feature specification of `TFN-034` gives it another. `status` SHALL name
  the systems on which `scripts/check.sh` passed for the newest release (`RTP-024`, `RTA-031`).
- **TFN-027** The documentation site SHALL explain how to add the crate, apply the theme, offer the
  choice and read the coverage list. It SHALL name the Rune revision and explain the compile error that
  a different revision causes. Before version 1.0.0 it SHALL state that the theme is not yet complete.

## Quality

- **Usability** (accessibility): text in the pairs of `fixtures/contrast.toml` reaches at least 4.5:1, and
  icons, control edges and the focus ring at least 3:1, in every appearance, except for the recorded deviations
  (`TFN-019`, `TFN-020`).
- **Reliability** (faultlessness): two runs of the generator write identical bytes (`TFN-022`), and none of the
  snapshot's files differs from the recorded SHA-256 (`TFN-024`).

## Security and data

- **Surfaces and trust boundaries:** the public functions, which take only plain values; and the
  generator, which reads the files of `brand/` in this repository. The *STRIDE* model is in
  `rune-theme-architecture@v4`; this feature adds no boundary. Its tampering and denial-of-service rows
  are met by `TFN-023` and `TFN-024`.
- **TFN-028** The generator SHALL use the current directory as the workspace root, accept no path as an
  argument, and refuse an input file larger than 1 048 576 bytes before parsing it.
- **Data:** brand values, class public. The choice is held by the application. Nothing is stored or
  sent, so no retention or deletion applies.
- **Secrets, authentication, authorization:** none; there are no tenants.
- **Cryptography:** SHA-256 of the snapshot (`SDC-018`, hashing row).
- **Rule IDs that do not apply** (`PRF-036`): `SDC-017`, no network connection; `SDC-020` and `SDC-021`,
  no confidential data and no keys; `SDC-022`, no random values.
