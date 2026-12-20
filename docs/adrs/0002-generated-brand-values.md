---
status: proposed
date: 2026-12-20
---

# ADR-0002: Generate brand values from the brand's JSON export

## Context

The brand repository keeps its values in `src/data/brand.yaml`. It generates `tokens.json` from that
file, checks that the two agree, and includes both in each release. The theme needs these values in
Rust, unchanged and traceable, and its build must work offline.

Options, compared on 2026-12-20:

| Option | For | Against |
|---|---|---|
| Type values by hand | No tool | Drift goes unnoticed; every upgrade is manual |
| Read the YAML file | The file the brand edits | Rust's widely used YAML crate, `serde_yaml`, is marked deprecated |
| **Read the JSON export, generate Rust, commit it** | Maintained parser (`serde_json`); all three appearances are spelled out; changes are visible in review | The export is one step away from the brand's source |
| Generate in a build script | Nothing generated is committed | Every application runs the generator and compiles its dependencies; changes are not visible in review |

## Decision

Keep an unchanged copy of `tokens.json` in `brand/`, with its release, commit and SHA-256. Values that
the export lacks, such as the width of the strong focus ring, are entered in `brand/supplement.toml`
with the path and line of their source. A separate
program generates `brand.rs` from both. The generated file is committed.

## Consequences

- Applications compile plain constants and need no extra dependencies.
- Adopting a brand release is one reviewed change that shows every changed colour.
- The theme relies on the brand's own check that its export matches `brand.yaml`.
- Supplement values are copied by hand, so they are compared with their source at each brand release.
  They should move into the brand's export.
- A change to the structure of the export needs a change to the generator.

## Governance

`scripts/check.sh` runs the generator in check mode. It fails if the copy does not match its SHA-256 or
if `brand.rs` is out of date (`RTA-009`, `RTA-028`).
