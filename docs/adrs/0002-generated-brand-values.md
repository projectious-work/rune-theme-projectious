---
status: accepted
date: 2026-12-20
---

# ADR-0002: Generate brand values from the brand's structured source

## Context

The brand repository keeps its values in `src/data/brand.yaml` and its rules in its documentation. A
script there generates `tokens.json` and other exports from the YAML file. The owner's repository
briefing names the YAML file and the documentation as the source and the exports as a cross-check.
The theme needs the values in Rust, unchanged and traceable, and its build must work offline.

The YAML file lacks a few values that the export has: the navy steps 1 to 5 of the midnight scale
exist only as a constant in the brand's export script. The theme does not use them today.

Options, compared on 2026-12-20:

| Option | For | Against |
|---|---|---|
| Type values by hand | No tool | Drift goes unnoticed; every upgrade is manual |
| Read only the JSON export | Maintained parser (`serde_json`) | Not the brand's source; the briefing names the YAML |
| **Read the YAML file, cross-check with the export, generate Rust, commit it** | The brand's own source; a second check finds errors in either file | Needs a YAML parser |
| Generate in a build script | Nothing generated is committed | Every application runs the generator and compiles its dependencies; changes are not visible in review |

YAML parsers for Rust on that date: `serde_yaml` is marked deprecated (last release 2024-03);
`serde_yml` has an unsoundness advisory (RUSTSEC-2025-0068); `serde_yaml_ng` and `serde_norway` had
no release since 2024. `yaml-rust2` (0.13.2, 2026-11-21) is pure Rust and maintained; its successor
`saphyr` (0.4.1) is newer but much less used. **`yaml-rust2`** is chosen.

## Decision

Keep unchanged copies of `brand.yaml` and `tokens.json` in `brand/`, with the release, commit and
SHA-256 of each. The generator in `xtask` reads values from `brand.yaml` and compares each with the
export where the export has it. Values that the YAML file lacks, such as the width of the strong
focus ring, and conversions such as CSS pixels to Rune's units, are entered in
`brand/supplement.toml` with the path and line of their source. The generated `src/brand.rs` is
committed.

## Consequences

- Applications compile plain constants and need no extra dependencies.
- Adopting a brand release is one reviewed change that shows every changed colour.
- A difference between the brand's source and its export stops the generator; it is reported to the
  brand repository.
- Supplement values are copied by hand, so they are compared with their source at each brand release.
  They should move into the brand's YAML file.

## Governance

`scripts/check.sh` runs the generator in check mode. It fails if a copy does not match its SHA-256,
if the YAML file and the export differ, or if `brand.rs` is out of date (`RTA-009`, `RTA-028`,
`RTA-040`).
