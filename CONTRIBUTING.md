# Contributing

Contributions are welcome. For anything larger than a small fix, open an
[issue](https://github.com/projectious-work/rune-theme-projectious/issues) first.

## Where a change belongs

| Change | Repository |
|---|---|
| How a brand value maps to a Rune token | This one |
| A new or different brand colour, size or font | [brand](https://github.com/projectious-work/brand) |
| A component that Rune Kit does not have | [rune-kit-extended](https://github.com/projectious-work/rune-kit-extended) |
| A bug in Rune or Rune Kit | [rune](https://github.com/anomalyco/rune) |

## Set up

The dev container is described by `aibox.toml` and managed with
[aibox](https://github.com/projectious-work/aibox). After changing that file,
run `aibox apply` on the host.

To work on the documentation without the container, install Hugo
0.158 or newer, Go 1.22 or newer, and Node.js 20 or newer with npm.

```sh
./scripts/serve-docs.sh    # live preview
./scripts/build-docs.sh    # production build into docs-site/public/
```

The theme needs the Rust toolchain in `rust-toolchain.toml`, which `rustup`
installs by itself. The first build compiles Rune and takes 6 to 20 minutes;
later builds take seconds. Python 3.11 or newer is needed for the checks.

```sh
cargo test                                # tests, without a window
cargo run --example consumer-minimal      # a small application
cargo run --release --example switch-cost # cost of an appearance change
```

### Demo application

`demo/kitchen-sink/` shows every standard component of Rune in this theme, and
`demo/` itself measures frame times. Both are in a separate Cargo workspace, so
`check.sh` does not build them.

```sh
./scripts/demo-macos.sh          # on macOS: build, check and open the kitchen sink
./scripts/demo-macos.sh --measure # the same, but open the measuring window
(cd demo && cargo run --release --locked -p kitchen-sink) # on Linux: build and open the kitchen sink
./scripts/demo-web.sh            # in the dev container: build for the browser
./scripts/demo-web.sh --serve    # on any machine: open the built page
```

[Run the kitchen sink](docs-site/content/docs/run-the-kitchen-sink.md) says what each
system needs and what is tested.

## Brand values

`src/brand.rs` is generated from the files in `brand/`; do not edit it. To adopt
a brand release:

1. Copy its `src/data/brand.yaml` and
   `src/static/downloads/tokens/tokens.json` to `brand/`, unchanged.
2. Update the tag, commit and SHA-256 in `brand/source.toml`.
3. Compare `brand/supplement.toml` with the documentation of the release.
4. Run `cargo run -p xtask -- brand-tokens`, and update `compatibility.toml`.

`src/mapping.rs` assigns the values to the fields of Rune's `Kit`.
`docs/token-coverage.toml` lists the origin of every field and each known
deviation; the tests fail if it does not match.

## Standards

This repository follows the projectious.work
[standards](https://github.com/projectious-work/standards), vendored in
`.standards/`. The choices made here are in `standards.toml`: the `library`
profile covers the crate, and `documentation` covers `docs-site/`.

Do not edit `.standards/`, the `s-*` skills or the marked block in `AGENTS.md`.
They are generated. To update them, run `standards.py install` from a newer
standards release.

Before a pull request, run the checks. `check.sh` needs no network once the
dependencies are present; the other commands are for shell scripts and the site:

```sh
./scripts/check.sh
python3 .standards/standards.py check-specs --base main
shellcheck scripts/*.sh
shfmt -i 2 -ci -d scripts/*.sh
./scripts/build-docs.sh
```

When dependencies change, and before every release, also run
`./scripts/check-licenses.sh`. It needs `cargo-deny` and the network, and checks the
Rust crates with `deny.toml` and the npm packages of the documentation site. A new
license outside the permissive row needs a recorded review first (`SSC-009` to
`SSC-011`). The script reads what a package declares. After an update of Rune, the
fonts or the icons, compare [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) by hand.

Look up a new crate on crates.io before you add it, and
use only versions that have been public for at least seven days, unless one fixes a
known vulnerability (`SSC-031`, `SSC-032`). Put the release date and the result of
the lookup in the pull request.

## Rules for theme changes

- Take every value from the pinned brand release. Do not pick colours from
  screenshots or derive them from an accent colour.
- If the brand has no value for something, such as a chart series palette,
  propose one in an issue. Label it as a proposal until the owner approves it.
- Keep component behaviour out of this repository.
- Describe planned behaviour as planned. Documentation must not present it as
  available.

## Pull requests

1. Branch from `main` using `feat/`, `fix/`, `chore/` or `spec/`.
2. Use [Conventional Commits](https://www.conventionalcommits.org/), for
   example `docs: explain the dark appearances`.
3. Add user-visible changes to `CHANGELOG.md` under *Unreleased*.
4. Run the checks above and put the results in the pull request. There is no hosted CI.
   Repair a failing check; a change that removes, skips or weakens one needs an
   additional approval (`GIT-076`).
5. For a new specification version, add the page for its approval to the request:
   `python3 .standards/standards.py spec-page <slug>@v<N> > review.html`.
6. For a release, add the title and the description of the GitHub release to the request,
   with the sections of `DOC-061`. The approval covers this text (`GIT-036`).

The owner approves every merge, and pull requests are squash-merged.
Contributions are licensed under the [MIT License](LICENSE) and follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Publishing the documentation

Maintainers publish from a clean, pushed `main`:

```sh
./scripts/deploy-docs.sh --dry-run    # build and commit locally, push nothing
./scripts/deploy-docs.sh              # push to gh-pages
```
