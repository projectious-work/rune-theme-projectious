# Changelog

Notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and releases will
follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The documentation site shows the kitchen sink, live in the browser and in pictures. A page of its own says how to
  run it on macOS, Linux and in the browser.
- A logo for the project, in the README and on the website: three surfaces for the three
  appearances. The files are in `docs-site/static/logo/`.
- The wheels of the kitchen sink roll on after a flick, as on a phone: they slow down and come to rest on a row. A
  press stops them, and with less motion they do not roll.

### Fixed

- The kitchen sink can be built for the browser again. The measuring feature, which Rune `6e57ad7` cannot
  compile for it, is left out there.
- In the browser, the kitchen sink draws its Mermaid diagrams instead of showing their source text, and colours source
  code without waiting for a click.
- The wheels to pick a value, a date and a time turn in the kitchen sink. They stood still before.
- A wheel that is turned on a trackpad in the browser comes to rest on a row, not between two.

## [1.0.0] - 2026-12-31

The first stable version. Selected rows, charts and buttons have a calmer look than in v0.3.0. Code
that uses the theme as documented compiles with every later 1.x version; the page "Stability" of the
documentation has the details. The code is the same as in v1.0.0-rc.2.

- **Use:** depend on the tag `v1.0.0` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`, with Rust 1.99.1, as before.
- **Known deviations:** `docs/token-coverage.toml` lists 27, as for v1.0.0-rc.2; v0.3.0 had 22.
- **Tested:** all checks on Linux x86_64 and macOS (Apple silicon). Windows is not supported.
- **Cost of an appearance change:** median 0.56 ms, at most 0.80 ms, without a window, on a
  cloud machine with 4 cores.

### Migration

- **You use v0.3.0:** change the tag. Your code compiles as before.

  ```toml
  rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", tag = "v0.3.0" } # before
  rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", tag = "v1.0.0" } # after
  ```

- **You use any earlier version and your code draws text in the brand's accent with `c.text_accent`:**
  this field is now the colour of links. Read the accent from the brand's values:

  ```rust
  let accent = kit.c.text_accent; // before
  let accent = BrandValues::of(appearance).accent_text; // after
  ```

- **You use v0.2.0 or v0.1.0 and your code names the type `values::ChartColours`:** change the tag and
  replace the name. Fields and values are the same.

  ```rust
  use rune_theme_projectious::values::ChartColours; // before
  use rune_theme_projectious::values::ChartColors; // after
  ```

- **You use v0.2.0 or v0.1.0 and your layouts have fixed sizes:** text now follows the system's text
  size, up to 200 %. Make room for it, or keep one size:

  ```rust
  use rune_theme_projectious::ThemeOptions; // before
  let theme = ThemeOptions::new().kit_theme();

  use rune_theme_projectious::{Preferences, TextSize, ThemeOptions}; // after
  let mut preferences = Preferences::new();
  preferences.text_size = Some(TextSize::Normal);
  let theme = ThemeOptions::new().with_preferences(preferences).kit_theme();
  ```

- **You use v0.1.0 and show code or terminal output:** nothing has to change. For the brand's dark
  panels, apply `ThemeOptions::panel_theme` around them, as *Getting started* shows. Accents of badges,
  switches, checkboxes, radio buttons and sliders are brighter in the dark appearances.

- **You use v1.0.0-rc.2:** change the tag. The code is the same.

The complete list of changes since v0.3.0 is under 1.0.0-rc.2.

## [1.0.0-rc.2] - 2026-12-31

Release candidate for testing what is to become the first stable version. Selected rows, charts and
buttons have a calmer look than in v0.3.0. From version 1.0.0 on, code that uses the theme as
documented compiles with every later 1.x version; the page "Stability" of the documentation has the
details.

- **Use:** depend on the tag `v1.0.0-rc.2` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`, with Rust 1.99.1, as before. The crate's own version
  is `1.0.0`.
- **Known deviations:** `docs/token-coverage.toml` lists 27, before 22; *Changed* names the new ones.
- **First candidate:** `1.0.0-rc.1` was prepared but not released.
- **Tested:** all checks on Linux x86_64 and macOS (Apple silicon). Windows is not supported.
- **Cost of an appearance change:** median 0.49 ms, at most 0.62 ms, without a window, on a
  cloud machine with 4 cores.

### Migration

The steps are those under 1.0.0, with the tag `v1.0.0-rc.2`.

### Added

- `ThemeOptions::chart_kit` gives Rune's charts the five colours of the theme's palette and quiet grid lines. Without
  it Rune draws data in the accent and in the colours of success, warning and danger.
- `values::BrandValues::accent_text`, the brand's accent for text on the page and on cards.

### Changed

- Selected rows of tables and trees, selected text and matches in trees are grey-blue. They were reddish and looked like an
  error. `c.text_accent`, from which Rune takes this tint, has the colour of links in place of the accent, also with
  high contrast.
- Submit buttons, switches and radio buttons are flat, like the brand's. They had a gradient, which left the text of a
  submit button only about 3.5:1 at its top; at rest it now has at least 4.5:1
  over its whole height.
- A submit button gets darker under the pointer, in the brand's colour for it. In Light it got paler, which left its
  text only 3.9:1; it now has 5.4:1.
- Kitchen sink: charts have the palette of the theme, and selects in forms are as high as text fields.
- `docs/token-coverage.toml` lists 27 known deviations, before 22. New are charts without `chart_kit`, the gradient of
  contrast buttons, the height of selects, secondary text on a selected row, and a submit button while it is
  held down in Light.
- Company standards v5.5.0 for contributors.
- Kitchen sink: the accessibility preferences fold away, so that the sidebar shows more pages. Examples stand
  on a surface without an edge, and the figures of the dashboard in one line or in pairs.

### Fixed

- `compatibility.toml` says "tested on macOS and Linux". The checks have passed on both for each
  release; the file named Linux only.
- The kitchen sink on the Mac records and writes files only after a press on "Measure", no longer at every start.

## [0.3.0] - 2026-12-30

Users can set contrast, text size, text spacing, link underlines, motion and transparency, and
applications can read the brand's colour scales. All parts planned for version 1.0 are now there.
The interface can still change before it.

- **Use:** depend on the tag `v0.3.0` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`, with Rust 1.99.1, as before.
- **From v0.2.0:** change the tag. Replace `ChartColours` with `ChartColors` if your code names
  the type, and check your layouts with 200 % text, because text now follows the system's size.
- **Known deviations:** `docs/token-coverage.toml` lists 22. New are limits of Rune with looser
  text, less motion, large text and underlined links.
- **Tested:** all checks on macOS (Apple silicon) and Linux x86_64. Windows is not supported.
- **Cost of an appearance change:** median 0.54 ms, at most 0.82 ms, without a window, on a
  cloud machine with 4 cores.

### Migration

- **Your code names the type `values::ChartColours`:** replace the name. Fields and values are
  the same.

  ```rust
  use rune_theme_projectious::values::ChartColours; // v0.2.0
  use rune_theme_projectious::values::ChartColors; // v0.3.0
  ```

- **Your layouts have fixed sizes:** text now follows the system's text size, up to 200 %. Make
  room for it. To keep one size for now, choose it:

  ```rust
  let theme = ThemeOptions::new().kit_theme(); // v0.2.0

  let mut preferences = Preferences::new(); // v0.3.0
  preferences.text_size = Some(TextSize::Normal);
  let theme = ThemeOptions::new().with_preferences(preferences).kit_theme();
  ```

### Added

- Accessibility preferences (`accessibility-preferences@v1`): `Preferences` with high
  contrast, text size, looser text, underlined links, less motion and less
  transparency, `ThemeOptions::with_preferences`, and `WindowTheme` for a whole window.
- Kitchen sink: controls for these preferences in the sidebar. They change every look
  that is shown, and the frame has room for text at 200 %.
- The brand's three colour scales with twelve steps each, in `values::BrandValues::scales`.

### Changed

- **Text follows the system's text size**, in steps from 100 to 200 %. Check layouts
  with fixed sizes, or set `text_size` to `TextSize::Normal`.
- When the system asks for more contrast, the theme shows the brand's high-contrast
  colours instead of Rune's weaker rule.
- **Breaking:** the type `values::ChartColours` is now `values::ChartColors`, as Rust and Rune
  spell it. Replace the name; fields and values stay (`brand-values@v3`).
- Company standards v5.4.0, with stricter checks for new code: no deeply nested blocks, no
  avoided libraries, and a reason for each suppressed warning.

## [0.2.0] - 2026-12-30

Code and terminal output look like the brand, accent badges are readable in the dark
appearances, and an application learns about missing fonts. The theme is not complete, and
its interface can still change before version 1.0.

- **Use:** depend on the tag `v0.2.0` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`, with Rust 1.99.1, as before.
- **From v0.1.0:** change the tag; nothing else has to change. Accents of badges, switches,
  checkboxes, radio buttons and sliders become brighter in the dark appearances. For dark code
  panels, follow "Show code and terminal output" in *Getting started*.
- **Not included yet:** accessibility preferences. `docs/token-coverage.toml` lists 18 known
  deviations; new are white text on the accent behind a swiped row, black text in a dark
  terminal, and kinds of source text that Rune does not know.
- **Tested:** all checks on macOS (Apple silicon) and Linux x86_64. Windows is not supported.
- **Cost of an appearance change:** median 0.55 ms, at most 1.08 ms, without a window, on a
  cloud machine with 4 cores.

### Added

- Dark panels for code and terminal output, in every appearance: apply
  `ThemeOptions::panel_theme` around them and give them the colours of `syntax_theme`.
  `PanelTone::Light` gives the brand's light version (`base-components@v1`).
- The Cargo feature `terminal`, off by default, with `ansi_palette`: the brand's 16
  colours for terminal output.
- `docs/component-ledger.toml`, a list of Rune's component families with their state, the
  values that they read, and examples.
- The page "Stability" of the documentation says what stays the same from version 1.0.0 on and
  what can change (`stable-release@v1`).
- `register_fonts` gives the brand's fonts to Rune and returns the names of those that
  Rune could not register, for example because the application does not turn on Rune's
  feature `woff2`. Use it in place of `AppSpec::fonts`; `FONTS` keeps working there.
- Kitchen sink: one example for each of Rune's 78 component families that shows all of its states at once, also hover,
  pressed and focus, and a switch that draws every example in Rune's neutral look and in each appearance side by side.

### Changed

- Text on accent badges reaches 4.66:1 in the dark appearances (before: 3.28:1 in Navy
  Dark and 3.82:1 in Deep Dark). `Kit::c.bg_accent` is the brand's accent `#e05232` there, and
  `text_contrast` is `#0e1720`. Switches, checkboxes, radio buttons and sliders become
  brighter too. White text on `bg_accent`, which Rune draws behind a swiped row, now
  reaches 3.87:1; submit buttons stay as they were.

## [0.1.0] - 2026-12-29

The first release: the projectious.work brand v4.3.0 as a theme for Rune Kit, for
applications on macOS and Linux. The theme is not complete, and its interface can
still change before version 1.0. The code is the same as in v0.1.0-rc.2.

- **Use:** depend on the tag `v0.1.0` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`, with Rust 1.99.1.
- **From v0.1.0-rc.2:** change the tag. From v0.1.0-rc.1, also read "Removed" and
  "Changed" under 0.1.0-rc.2.
- **Not included yet:** the brand's dark code and terminal panels, and accessibility
  preferences. `docs/token-coverage.toml` lists 16 known deviations; the main one is
  text on accent fills, which is too pale in the dark appearances.
- **Tested:** all checks on macOS (Apple silicon) and Linux x86_64 with v0.1.0-rc.2.
  Windows is not supported.

### Highlights

- Three appearances: Light, Navy Dark and Deep Dark. An application can follow the
  system or let the user choose, also while it runs.
- The brand's colours, type, control sizes, distances, corner radii, shadows, motion
  and focus ring in Rune's components, with edges of neutral buttons and fields that have a
  contrast of at least 3 to 1.
- The brand's fonts, and 138 Tabler icons, which Rune's controls show too.
- The module `values` with the brand's values for components of your own, and colours
  for charts.
- The theme depends only on Rune. `THIRD_PARTY_NOTICES.md` says what an application
  has to ship with it.

The complete list of changes is under 0.1.0-rc.2 and 0.1.0-rc.1.

## [0.1.0-rc.2] - 2026-12-29

Second release candidate, for testing what is to become v0.1.0. The theme now
depends only on Rune. It adds the brand's icons, chart colours and distances, and
follows brand v4.3.0. The colours of code panels and accessibility preferences are
still missing.

- **Use:** depend on the tag `v0.1.0-rc.2` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`. The crate's own version is `0.1.0`.
- **From v0.1.0-rc.1:** change the tag. If you use rune-kit-extended, also remove the
  feature `extended`, which no longer exists; "Removed" below says what to do instead.
- **Tested:** all checks on Linux x86_64. On macOS (Apple silicon) they passed for an
  earlier commit, with rune-kit-extended. Windows is not supported.
- **Cost of an appearance change:** median 0.54 ms, at most 0.83 ms, without a window,
  on a cloud machine with 4 cores of an Intel Xeon at 2.10 GHz.

### Added

- The module `values` with the brand's spacing, text styles, breakpoints, motion,
  surfaces and chart colours for one appearance (`brand-values@v1`). Applications
  and libraries with components of their own read it.
- The module `icons` with 138 icons of Tabler v3.62.0, the brand's icon library.
  Rune's controls show them too, for example as check marks and arrows
  (`icons@v1`).
- Colours for charts in `values`: five for series, and one each for gains and
  losses, in every appearance (`chart-colours@v3`). They meet
  3 to 1 against page and surface and can be told apart with red-green colour
  blindness.
- The kitchen sink shows the values of the module `values` on the page "Brand".
- In the kitchen sink, the texts of a page can be selected together and copied as text,
  HTML or Markdown.
- The measurement of the kitchen sink also puts its files into one ZIP file.
- `THIRD_PARTY_NOTICES.md` lists the fonts, the icons and the parts of Rune that an application
  built with the theme contains, and the notices that it has to ship.
- `scripts/check-licenses.sh` checks the licenses of all Rust crates and of the npm packages of
  the documentation site.

### Removed

- **Breaking:** the Cargo feature `extended` and the dependency on rune-kit-extended.
  The theme depends only on Rune (`rune-theme-architecture@v3`). If your application uses
  rune-kit-extended with this theme, take its projectious theme, or fill its token types
  from `values::BrandValues::of(appearance)` yourself.
- The pages for rune-kit-extended in the kitchen sink. They are in that project's own gallery.

### Changed

- The brand's values come from brand v4.3.0. In Navy Dark and Deep Dark, secondary text, status text and accent
  text are lighter and easier to read. Links are blue in every appearance, as in the brand; until now they
  were orange (`theme-foundation@v7`).
- Shadows are stronger in Navy Dark and Deep Dark, and the track of a switch that is off is darker in Light.
- Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono are the complete original files, with their correct license
  texts. An application that includes `FONTS` grows by 209 KB. `FAMILIES` names the new files.
- Components have the brand's distances where Rune lets a theme set them (`component-spacing@v1`):
  12 from the edge to the text in fields and text areas, 8 at the sides of compact badges and
  between a checkbox and its label, 8 above and below the text of callouts, and 4 around the
  entries of compact menus. A distance that you set on a component stays.
- Company standards v5.0.0. `scripts/check.sh` prints how much each check covered and
  fails if it found nothing to check.

## [0.1.0-rc.1] - 2026-12-25

First release candidate, for trying the theme on real machines. It is not for
production: icons, the colours of code panels and charts, and accessibility
preferences are still missing.

- **Use:** depend on the tag `v0.1.0-rc.1` and on Rune revision
  `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`. The crate's own version is `0.1.0`.
- **With rune-kit-extended:** turn on the feature `extended` and name that crate
  by `tag = "v0.1.0"`, never by a commit hash.
- **Tested:** all checks on Linux x86_64. For macOS (Apple silicon) the crate only
  passed `cargo check` from Linux. Windows is not supported.
- **Cost of an appearance change:** median 0.55 ms, at most 0.83 ms, with the
  feature `extended` and without a window, on a cloud machine with 4 cores of an Intel Xeon at 2.10 GHz.

### Added

- The crate `rune-theme-projectious` with the core brand colours, corner radii
  and the strong focus ring of brand v3.0.2, for Rune revision `6e57ad7`, the one that
  rune-kit-extended moves to. The theme is not complete: `docs/token-coverage.toml` lists the origin of every
  `Kit` field and each known deviation.
- The appearances Light, Navy Dark and Deep Dark. An application can follow the
  system or let the user choose, also while it runs.
- The brand fonts as `FONTS` and `FAMILIES`, for the `AppSpec` of an application.
- The brand's shadows, motion, control heights and text families, an accent
  `Submit` button, and edges of neutral buttons and fields with a contrast of at
  least 3 to 1 (`theme-foundation@v2`). Outline buttons keep the brand's quiet
  border.
- A kitchen sink in `demo/kitchen-sink/`: Rune's own component gallery and more
  components in this theme, on pages with subpages. Whole screens show the
  components together: a form, settings, a dashboard and an article. A colour
  choice works like the one of office programs: a palette, a honeycomb and exact
  values as RGB, HSL and HSB.
  `scripts/demo-macos.sh` builds it as a Mac app, which records frames, GPU, CPU
  and memory for a report.
- The Cargo feature `extended`, off by default: the brand's type scale, spacing,
  breakpoints, motion and levels of depth for the components of
  rune-kit-extended v0.1.0 (`extended-values@v1`). Charts still show ordinary
  series in status colours. The kitchen sink has pages for these components.
- The examples `consumer-minimal` and `switch-cost`.
- A demo application in `demo/` for macOS, Linux and the browser. It shows the
  theme and prints a report with checks and frame times. Build it with
  `scripts/demo-macos.sh --measure`.
- A generator that writes the brand values from a pinned brand release, and
  `scripts/check.sh`, which runs all local checks.
- Project documents and the MIT License.
- Company standards v4.2.0 and a machine-readable `roadmap.yaml`.
- Frozen specifications in `docs/specs/`: the concept
  (`rune-theme-projectious@v2`), the architecture (`rune-theme-architecture@v2`),
  the theme foundation (`theme-foundation@v3`) and the values for
  rune-kit-extended (`extended-values@v1`), with their earlier versions. They
  promise macOS and Linux; Windows is not claimed until it is tested.
- Documentation site built with the projectious.work Hugo theme.

[Unreleased]: https://github.com/projectious-work/rune-theme-projectious/compare/v1.0.0...main
[1.0.0]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v1.0.0
[1.0.0-rc.2]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v1.0.0-rc.2
[0.3.0]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v0.3.0
[0.2.0]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v0.2.0
[0.1.0]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v0.1.0
[0.1.0-rc.2]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v0.1.0-rc.2
[0.1.0-rc.1]: https://github.com/projectious-work/rune-theme-projectious/releases/tag/v0.1.0-rc.1
