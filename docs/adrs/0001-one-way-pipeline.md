---
status: proposed
date: 2026-12-20
architecture:
  catalogue: 3.4.0
  reviewed: 2026-12-20
  budget:
    team: low
    operations: low
    horizon: medium
    scale: low
    risk: default
  characteristics: [testability, evolvability, simplicity]
  style: pipeline
  add_ons: [second-language]
---

# ADR-0001: One-way pipeline from brand values to theme

## Context

The theme turns brand values into the values Rune Kit components read. Its first goal is that every
value matches the brand. Nothing in it is deployed separately: it is a library, plus a generator that
only maintainers run.

The quality goals of `rune-theme-architecture@v1` map to these characteristics (`ASD-005`):

| Goal | Characteristic | Weight |
|---|---|---|
| Brand fidelity | testability | 3 |
| Cheap upgrades | evolvability | 2 |
| One place per answer | simplicity | 1 |

Budget: (team 3 + operations 0 + horizon 3 + scale 0) × risk 1.0 = **6**. Team size (one team of up
to five) and horizon (one to three years) are assumptions for the owner to confirm.

Cost includes 2 points for Shell, the repository's second language, used by its scripts.

| Style | Cost | Fit | Fit per point | Budget |
|---|---|---|---|---|
| Layered | 2 + 2 = 4 | 2×3 + 1×2 + 5×1 = 13 | 3.3 | 2 under |
| Modular monolith | 3 + 2 = 5 | 3×3 + 4×2 + 4×1 = 21 | 4.2 | 1 under |
| **Pipeline** | 3 + 2 = 5 | 4×3 + 3×2 + 4×1 = 22 | 4.4 | 1 under |
| Microkernel | 5 + 2 = 7 | 3×3 + 3×2 + 4×1 = 19 | 2.7 | 1 over |
| Simulation core | 5 + 2 = 7 | 4×3 + 3×2 + 3×1 = 21 | 3.0 | 1 over |

Styles with several services were not scored: each costs at least 8, and a library has nothing to
distribute.

## Decision

Use a pipeline: snapshot, generator, generated constants, mapping, theme. Each stage depends only on
the output of earlier ones.

## Consequences

- Each stage can be tested alone. A wrong colour has one possible origin per stage.
- Interactive features do not belong here; they would need a flow in both directions. The concept
  already excludes components (`RTP-009`).
- The margin over a modular monolith is one point, so a change in the quality goals reopens this.

## Governance

A test compares the module dependencies with `interfaces.toml` (`RTA-011`). Two more tests allow brand
literals only in the generated module (`RTA-012`) and `Kit` assignments only in the mapping
(`RTA-013`). Review the decision after 12 months (`ASD-013`).
