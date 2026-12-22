# Changelog

Notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and releases will
follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The crate `rune-theme-projectious` with the core brand colours, corner radii
  and the strong focus ring of brand v3.0.2, for Rune revision `834d403`. The
  theme is not complete: `docs/token-coverage.toml` lists the origin of every
  `Kit` field and each known deviation.
- The appearances Light, Navy Dark and Deep Dark. An application can follow the
  system or let the user choose, also while it runs.
- The examples `consumer-minimal` and `switch-cost`.
- A demo application in `demo/` for macOS, Linux and the browser. It shows the
  theme and prints a report with checks and frame times. Build it with
  `scripts/demo-macos.sh` or `scripts/demo-web.sh`.
- A generator that writes the brand values from a pinned brand release, and
  `scripts/check.sh`, which runs all local checks.
- Project documents and the MIT License.
- Company standards v4.1.0 and a machine-readable `roadmap.yaml`.
- Frozen specifications in `docs/specs/`: the concept
  (`rune-theme-projectious@v1`), the architecture (`rune-theme-architecture@v1`)
  and the first feature, the theme foundation (`theme-foundation@v1`).
- Documentation site built with the projectious.work Hugo theme.
