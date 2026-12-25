# Changelog

Notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and releases will
follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
