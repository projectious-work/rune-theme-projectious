<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs-site/static/logo/rune-theme-symbol-dark.svg">
    <img src="docs-site/static/logo/rune-theme-symbol-light.svg" alt="" width="112" height="112">
  </picture>

# rune-theme-projectious

**The projectious.work brand as a theme for [Rune](https://github.com/anomalyco/rune), the native Rust UI toolkit.**

[![Status: stable](https://img.shields.io/badge/status-stable-1d3352)](#status)
[![License: MIT](https://img.shields.io/badge/license-MIT-1d3352)](LICENSE)

</div>

## Status

**Stable: the latest version is `v1.0.0`.** Code that uses the theme as documented compiles with every later
1.x version.

The theme sets the brand's
colours, fonts, icons, control heights, shadows, motion, corner radii and focus ring in
three appearances, and an application can change the appearance while it runs.
Users can set contrast, text size, motion and more. The [roadmap](roadmap.yaml) lists the work, and
[Stability](docs-site/content/docs/stability.md) says what stays the same from version 1.0.0 on.

## What it looks like

[![Dashboard with four figures, a line chart and a bar chart in the Light appearance](docs-site/static/kitchen-sink-images/dashboard-light.webp)](https://projectious-work.github.io/rune-theme-projectious/kitchen-sink/)

| Navy Dark | Deep Dark |
|---|---|
| ![Form with text fields, a select and radio buttons in Navy Dark](docs-site/static/kitchen-sink-images/form-navy.webp) | ![Buttons in every state in Deep Dark](docs-site/static/kitchen-sink-images/buttons-deep.webp) |

The pictures show the [kitchen sink](https://projectious-work.github.io/rune-theme-projectious/kitchen-sink/),
which has every standard component of Rune in this theme. You can try it in the browser.

## Use it

```rust
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

// Follows the system: Light or Navy Dark.
let theme = ThemeOptions::new().kit_theme();
// Always Deep Dark.
let theme = ThemeOptions::new().with_appearance(AppearanceChoice::DeepDark).kit_theme();
```

Apply the theme with Rune's `with_kit`. Your application must use Rune revision
`6e57ad774e94b3409cd24ba138678b43e7e9ff5a`.
[Getting started](docs-site/content/docs/getting-started.md) has the complete
steps, and `cargo run --example consumer-minimal` shows a small application.

## What it is for

Rune Kit components read their colours, type, radii, spacing and motion from a
set of semantic tokens called a `Kit`. This project supplies a `Kit` with
the values of the [projectious.work brand](https://github.com/projectious-work/brand),
so that a Rune application looks like projectious.work without hard-coding
colours in the application.

Available now:

- **Brand values**: colours, corner radii, type, control sizes, shadows and motion, from a pinned brand release:
  [which ones](docs-site/content/docs/token-mapping.md), with the known deviations. The [component list](docs/component-ledger.toml) shows how far each component is styled.
- **Fonts:** Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono.
- **Icons:** 138 [Tabler](https://tabler.io/icons) icons in the module `icons`; Rune's controls show them too.
- **Values for your own components:** the brand's spacing, text styles, breakpoints, motion and surfaces, and colours
  for charts, in the module `values`.
- **Dark code and terminal panels** in every appearance, with a light version.
- **Accessibility preferences:** high contrast, text size and spacing, underlined links, less motion and less
  transparency. The strong focus ring is always on.
- **Three appearances:** Light, Navy Dark (the default dark) and Deep Dark (opt-in).

Not in scope: components and their behaviour, and support for a component library
other than Rune Kit. A library such as
[rune-kit-extended](https://github.com/projectious-work/rune-kit-extended) reads
the module `values` itself. Brand decisions belong in the brand repository.

## How it fits together

| Repository | Owns |
|---|---|
| [rune](https://github.com/anomalyco/rune) | The UI toolkit, Rune Kit and the base tokens |
| **rune-theme-projectious** (this one) | projectious.work values for those tokens |
| [brand](https://github.com/projectious-work/brand) | The brand itself: the source of every value |

The theme depends on Rune and on nothing else. See
[Architecture](docs-site/content/docs/architecture.md).

## Documentation

The site source is in [`docs-site/`](docs-site/). Preview it with:

```sh
./scripts/serve-docs.sh    # http://localhost:1317/rune-theme-projectious/
```

Start with [Getting started](docs-site/content/docs/getting-started.md),
[Architecture](docs-site/content/docs/architecture.md) or
[Token mapping](docs-site/content/docs/token-mapping.md).

## Contributing and support

Read [CONTRIBUTING.md](CONTRIBUTING.md) before a pull request; agents also read
[AGENTS.md](AGENTS.md). The
[company standards](https://github.com/projectious-work/standards) apply, with
the settings in [standards.toml](standards.toml). Ask questions and report bugs in
[GitHub issues](https://github.com/projectious-work/rune-theme-projectious/issues).
Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
Changes are listed in [CHANGELOG.md](CHANGELOG.md), and participation follows
the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

Code, documentation and token values in this repository are under the
[MIT License](LICENSE). The projectious.work name and logos are not: the brand
repository's [license](https://github.com/projectious-work/brand/blob/main/LICENSE.md)
and [trademark guidelines](https://github.com/projectious-work/brand/blob/main/TRADEMARK.md)
cover them. Fonts and icons keep their own licenses: the SIL Open Font License
([`brand/fonts/licenses/`](brand/fonts/licenses/)) for the fonts, and the MIT License of
[Tabler Icons](brand/icons/LICENSE) for the icons.

An application that you build with this theme contains these fonts and icons, and parts of Rune.
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) says what to ship with it.
