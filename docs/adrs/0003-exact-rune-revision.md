---
status: accepted
date: 2026-12-20
---

# ADR-0003: Depend on one exact Rune revision

## Context

Rune Kit is at version 0.0.1 and is not on crates.io. Its `Kit` type is part of this crate's
interface, so the application, the theme and `rune-kit-extended` must all use the same Rune. Cargo
treats two Git revisions as two different crates.

Options, compared on 2026-12-20:

| Option | For | Against |
|---|---|---|
| Follow Rune's main branch | Always current | Any update can break an application without a change here |
| **One full commit hash** | Repeatable; a mismatch fails at compile time | Applications must move together with the theme |
| Vendor or fork Rune | Full control | Excluded by the concept (`RTP-010`); a second `Kit` type |
| Wait for a crates.io release | Normal version ranges | No date is known |

## Decision

Name one full commit hash of `anomalyco/rune` in the root `Cargo.toml`. The documentation states it.
`rune-kit-extended` uses the same hash.

## Consequences

- An application must name the same hash. A different one gives a compile error about mismatched
  types, so the documentation explains that error.
- Changing the hash is a breaking change (`RTP-026`) and is coordinated with `rune-kit-extended`.
- This decision is reopened when Rune publishes to crates.io.

## Governance

`scripts/check.sh` fails if `rune` or `rune-kit` resolves to more than one revision, or to a revision
other than the named one (`RTA-004`). Agreement with `rune-kit-extended` is checked in the review of
each change to the hash.
