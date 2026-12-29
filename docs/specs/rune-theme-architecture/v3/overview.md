# rune-theme-architecture: overview (architecture, v2)

Non-normative.

## Summary

Brand values flow one way: from a pinned copy of the brand's token export, through a generator, into
committed Rust constants, through one mapping module, into the `KitTheme` an application uses. Tests
guard each step.

## Why this shape

- **Brand fidelity is the first goal.** Generated constants and a hash make it checkable. Typed-in
  colours drift without anyone noticing.
- **The theme is a function, not an object with state.** Rune asks for values when a window's
  environment changes. With no state in the theme, changing the appearance cannot lose user input.
- **The mapping is one module.** It holds the design judgement: which brand purpose belongs in which
  `Kit` field. Keeping it apart from values and from wiring makes it reviewable by the brand owner.
- **The coverage list makes gaps visible.** Rune has many more fields than the brand has rules. A
  list that must be complete stops a field from being forgotten when Rune changes.

## Tracing the concept

| Concept | Architecture |
|---|---|
| `RTP-001`, `RTP-004`, `RTP-010`, `RTP-012` | `RTA-001`, `RTA-013`, `RTA-016` |
| `RTP-003`, `RTP-021` | `RTA-010` |
| `RTP-009` | `RTA-041` |
| `RTP-034` | `RTA-016` |
| `RTP-035` | `RTA-043` |
| `RTP-036` | module `extended`, `RTA-036` |
| `RTP-037` | `RTA-045` |
| `RTP-005`, `RTP-014`, `RTP-015` | module `appearance`, `RTA-017` |
| `RTP-006`, `RTP-011`, `RTP-022` | `RTA-007`, `RTA-009`, `RTA-028`, `RTA-032`, `RTA-040` |
| `RTP-007`, `RTP-017` | `RTA-019`, `RTA-020`, `RTA-021`, `RTA-036` |
| `RTP-008` | `RTA-006`, `RTA-015` |
| `RTP-016` | `RTA-016`, `RTA-018`, `RTA-042` |
| `RTP-029` | module `code`, `RTA-033` |
| `RTP-030` | `RTA-022`, `RTA-032` |
| `RTP-018` | `RTA-022` |
| `RTP-019`, `RTP-020`, `RTP-032` | modules `preferences`, `fonts`, `icons` (`RTA-014`), `RTA-034` |
| `RTP-028`, `RTP-031` | `RTA-031` |
| `RTP-002`, `RTP-013`, `RTP-025`, `RTP-026`, `RTP-033` | release and content rules; no structure of their own |
| `RTP-023`, `RTP-024` | `RTA-004`, `RTA-044` |
| `RTP-027` | `RTA-030` |

## Boundaries

Function names, exact values, and the coverage entries belong to the feature specifications.

## Repository briefing

The owner's repository briefing of 2026-12-20 proposes a layout with one crate, an `xtask` helper and
galleries as examples; this specification follows it. It names files such as `generated_tokens.rs`
and `docs/theme-mapping-ledger.md`; here they are `src/brand.rs`, `docs/token-coverage.toml` and
`docs/component-ledger.toml`, because the coverage lists must be machine-readable and the
standards keep documentation in `docs-site/`.

## Review

Two independent review rounds, the maximum, were made. All findings of both were applied, except one
in part: the second reviewer asked that the coverage test open every optional group of the `Kit`, such
as the sizes of a button. Here such a group is one entry (`RTA-020`). The theme decides on it as a
whole today, and a feature that sets single sizes can list them.
