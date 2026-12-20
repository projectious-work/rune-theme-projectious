# rune-theme-projectious

**The projectious.work brand as a theme for [Rune](https://github.com/anomalyco/rune), the native Rust UI toolkit.**

[![Status: pre-release](https://img.shields.io/badge/status-pre--release-E05232)](#status)
[![License: MIT](https://img.shields.io/badge/license-MIT-1d3352)](LICENSE)

## Status

**Pre-release: there is no crate to install yet.** The repository currently
holds the project documents and the documentation site. The
[roadmap](roadmap.yaml) lists what comes next.

## What it is for

Rune Kit components read their colours, type, radii, spacing and motion from a
set of semantic tokens called a `Kit`. This project will supply a `Kit` with
the values of the [projectious.work brand](https://github.com/projectious-work/brand),
so that a Rune application looks like projectious.work without hard-coding
colours in the application.

Planned scope:

- **Brand token values**, generated from a pinned brand release.
- **Three appearances:** Light, Navy Dark (the default dark) and Deep Dark (opt-in).
- **Fonts and icons:** Plus Jakarta Sans, Source Sans 3, IBM Plex Mono and Tabler outline icons.
- **Accessibility preferences:** contrast, text size, spacing, motion and transparency. The strong focus ring is always on.
- **Values for extended components** such as charts, data grids and planning views.

Not in scope: components and their behaviour. Generic components and the token
types they need belong in
[rune-kit-extended](https://github.com/projectious-work/rune-kit-extended),
and brand decisions belong in the brand repository.

## How it fits together

| Repository | Owns |
|---|---|
| [rune](https://github.com/anomalyco/rune) | The UI toolkit, Rune Kit and the base tokens |
| [rune-kit-extended](https://github.com/projectious-work/rune-kit-extended) | Brand-neutral components and their token types |
| **rune-theme-projectious** (this one) | projectious.work values for both sets of tokens |
| [brand](https://github.com/projectious-work/brand) | The brand itself: the source of every value |

The theme may depend on `rune-kit-extended`, never the reverse. See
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
cover them. Fonts and icons keep their own licenses.
