# AGENTS.md — rune-theme-projectious

This project uses aibox for a reproducible dev container and AI harness
configuration.

## About

The projectious.work brand theme for the Rust UI toolkit Rune: brand token
values, appearances, fonts and icons. There is no Rust code yet.

- Generic components and token types belong in `rune-kit-extended`, which must
  never depend on this repository.
- Brand values come from a pinned release of `projectious-work/brand`. Never
  invent one; label missing values as proposals for the owner.
- Contribution rules are in `CONTRIBUTING.md`; design documentation is in
  `docs-site/content/docs/`.

## Working In This Project

- Treat repository files as the source of truth.
- Keep changes scoped to the requested task.
- Preserve user changes unless explicitly asked to replace them.
- Run the relevant project checks before committing when the task changes code.

## Runtime

- The workspace is mounted at `/workspace` inside the container.
- Container, addon, theme, and harness settings live in `aibox.toml`.
- Re-run `aibox apply` after changing `aibox.toml`.

## Documentation

- `./scripts/serve-docs.sh` previews the site and `./scripts/build-docs.sh`
  builds it. Run the build after changing `docs-site/`.
- `./scripts/deploy-docs.sh` publishes the site. Run it only when asked.
