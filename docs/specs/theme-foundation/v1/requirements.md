# theme-foundation: requirements (feature, v1)

Normative, *EARS* style. IDs `TFN-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v1` (`RTA-NNN`) and through it `rune-theme-projectious@v1` (`RTP-NNN`).

This feature delivers the crate, the generator, the choice of appearance, and the core brand colours
and corner radii (RM-1, RM-2). It is not a complete theme and is not released on its own. These parts
belong to later features: remaining surfaces, type sizes, control sizes, shadows, motion, and dark
code and terminal panels (RM-3); fonts and icons (RM-4); preferences (RM-5).

## Crate

- **TFN-001** The workspace SHALL contain `rune-theme-projectious` (library `rune_theme_projectious`)
  and `brand-tokens` (program), both at version `0.1.0` with licence `MIT` and `publish = false`.
- **TFN-002** The theme crate's public interface SHALL be exactly the items in `interfaces.toml`
  `[[item]]`.
- **TFN-003** An application that names the pinned Rune revision and depends on the theme crate by path
  or by Git commit SHALL compile, and its dependency tree SHALL contain one `rune` and one `rune-kit`.
- **TFN-004** `BRAND_RELEASE` SHALL equal the `tag` in `brand/source.toml`, which is `v3.0.2`.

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

- **TFN-010** `theme(choice)` SHALL return a `KitTheme`. For a `KitEnv`, the `Kit` it builds SHALL show
  the appearance `choice.resolve(env.dark)`, and `Kit::dark` SHALL equal `is_dark` of that appearance.
- **TFN-011** Each `Kit` SHALL start from Rune's `Kit::from_palette_focus` with the page, primary text
  and identity accent colours of the appearance, and the focus colour of `fixtures/brand-values.toml`
  as `PaletteFocus::Custom`. The fields of `TFN-014` are then assigned.
- **TFN-012** While `KitEnv::increased_contrast` is `true`, the `Kit` SHALL equal, in every palette
  field, the result of Rune's `Kit::increased_contrast` applied to the `Kit` for the same environment
  without it.
- **TFN-013** The theme SHALL ignore `KitEnv::accent`, so that the system's accent colour does not
  replace the brand's, and `KitEnv::text_scale`, which RM-5 handles. An application can still call
  `KitTheme::with_text_scale`.
- **TFN-014** Without increased contrast, each field in `fixtures/brand-values.toml` SHALL have the
  value given there for the appearance, for both values of `KitEnv::srgb_blend`. Colours are compared as
  8-bit sRGB (`Color::hex`), radii exactly.
- **TFN-015** The keyboard focus ring SHALL be 2 units wide at an offset of 2 units, set in
  `metrics.focus_ring`. Where a Rune component then draws the ring differently, Rune decides.

## Changing the appearance

- **TFN-016** When a running application replaces its `KitTheme` with one for another choice, the next
  frame SHALL show the new appearance, and the scroll position of a keyed list and the keyboard focus
  of a keyed field SHALL be unchanged.
- **TFN-017** While the choice is `System`, a change of the system setting SHALL change the appearance
  in the next frame without a call to this crate, with the same state kept as in `TFN-016`.

## Coverage and contrast

- **TFN-018** `docs/token-coverage.toml` SHALL have the format in `interfaces.toml` and one entry for
  every field path, with the class that `[coverage.classes]` gives it. A test SHALL compare the paths
  with the field names in the `Debug` output of a `Kit`, which include fields that other crates cannot
  access. If they differ, the test SHALL fail and name each missing or unknown path.
- **TFN-019** Tests SHALL compute every `[[pair]]` in `fixtures/contrast.toml` from the built `Kit`.
  Each ratio SHALL be at least its `minimum` and, rounded down to two decimals, equal to `ratio`.
- **TFN-020** The coverage entry of each field in a `[[deviation]]` of `fixtures/contrast.toml` SHALL
  have class `deviation` and state the three ratios, in `effect`, for each background.

## Generator

- **TFN-021** `brand/tokens.json` and `brand/source.toml` SHALL hold the export and the source values in
  `interfaces.toml` `[snapshot]`.
- **TFN-022** When `brand-tokens` runs without options, it SHALL write
  `crates/rune-theme-projectious/src/brand.rs`. The file SHALL start with a notice that it is
  generated, the brand release, commit and SHA-256. Two runs SHALL write identical bytes.
- **TFN-023** When `brand-tokens --check` runs, it SHALL write nothing. It SHALL exit 0 if `brand.rs`
  equals what it would write, and fail with cause `stale` otherwise.
- **TFN-024** If a cause in `interfaces.toml` `[[error]]` occurs, the generator SHALL print its message
  to standard error, exit with the status given there, and leave `brand.rs` unchanged.
- **TFN-025** The generator SHALL read every token path that `fixtures/brand-values.toml` names. It SHALL
  ignore other content of the export.

## Example and documentation

- **TFN-026** `examples/appearance.rs` of the theme crate SHALL be an application with one control for
  each choice, a text field and a list that scrolls. It SHALL contain no colour value, apply the choice
  with `theme`, and pass `color_scheme` to the window.
- **TFN-027** The documentation site SHALL explain how to add the crate, apply the theme, offer the
  choice and read the coverage list. It SHALL name the Rune revision and explain the compile error that
  a different revision causes. It SHALL state that the theme is not yet complete.

## Security and data

- **Surfaces and trust boundaries:** the public functions, which take only plain values; and the
  generator, which reads two files of this repository. The *STRIDE* model is in
  `rune-theme-architecture@v1`; this feature adds no boundary. Its tampering and denial-of-service rows
  are met by `TFN-023` and `TFN-024`.
- **TFN-028** The generator SHALL take paths from the workspace root only, accept no path as an
  argument, and refuse a snapshot larger than 1 048 576 bytes before parsing it.
- **Data:** brand values, class public. The choice is held by the application. Nothing is stored or
  sent, so no retention or deletion applies.
- **Secrets, authentication, authorization:** none; there are no tenants.
- **Cryptography:** SHA-256 of the snapshot (`SDC-018`, hashing row).
- **Rule IDs that do not apply** (`PRF-036`): `SDC-017`, no network connection; `SDC-020` and `SDC-021`,
  no confidential data and no keys; `SDC-022`, no random values.
