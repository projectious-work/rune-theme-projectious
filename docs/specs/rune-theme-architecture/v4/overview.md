# rune-theme-architecture: overview (architecture, v4)

Non-normative.

## Goal

Brand values reach an application on one checked way, and the theme depends on Rune alone. Whoever draws other
components can use the same values without the theme knowing about it.

## Scope and non-goals

In scope: the parts of the repository, their dependencies, the way of a value from the brand to a `Kit` or to `values`,
and the checks that guard them.

- Function names, exact values and coverage entries belong to the feature specifications.
- The translation into token types of a component library is not part of this repository.
- `adapters`, `code` and `preferences` are added by their features (RM-3, RM-5).

## Success criteria

- `scripts/check.sh` passes without a network on macOS and Linux.
- `cargo tree` of the workspace and of the demo shows no component library.
- A new brand release that keeps its structure needs no change in `mapping`.

## Assumptions and dependencies

- rune-kit-extended at version 0.2 or later may depend on this crate. Cargo accepts that, because this crate no longer
  depends on it; a trial on 2026-12-25 resolved both without a cycle.
- All crates in an application name the same Rune revision.

## Decisions and alternatives

1. **No dependency on a component library, not even for tests** (`RTA-046`, `ADR-0004`). A development dependency alone
   would already tie the releases together again: the tests would need a version of the library that itself needs a
   version of the theme.
2. **`values` is a public module without a Cargo feature** (`RTA-047`). It adds about 230 lines and no dependency, so a
   switch would save nothing.
3. **`values` uses types of `rune`, not of its own for colours and curves.** Everyone who draws with Rune has them.
4. **The theme is a function, not an object with state.** With no state in the theme, changing the appearance cannot
   lose user input.
5. **The mapping is one module.** It holds the design judgement: which brand purpose belongs in which `Kit` field.
6. **Generated constants and a hash** make the values checkable. Typed-in colours drift without anyone noticing.
7. **The theme reads reduced motion and transparency itself** (`RTA-034`). `KitEnv` lacks both. The alternative, that each
   application passes them in, misses a change of the system setting while a `KitTheme` stays in the application's state.
8. **The gallery is an application in `demo/`** (`RTA-010`). As an example of the crate it would add Rune's window and
   optional parts to the dependencies of the workspace.
9. **No release of the brand or of Tabler in this specification.** The feature specifications name them, and each adoption
   would otherwise leave a wrong number here.

How the architecture meets the concept:

| Concept | Architecture |
|---|---|
| `RTP-001`, `RTP-004`, `RTP-010`, `RTP-012`, `RTP-034` | `RTA-001`, `RTA-013`, `RTA-016` |
| `RTP-003`, `RTP-021` | `RTA-010`, `RTA-048` |
| `RTP-005`, `RTP-014`, `RTP-015` | module `appearance`, `RTA-017` |
| `RTP-006`, `RTP-011`, `RTP-022` | `RTA-007`, `RTA-009`, `RTA-028`, `RTA-032`, `RTA-040` |
| `RTP-007`, `RTP-017`, `RTP-035`, `RTP-036` | `RTA-019`, `RTA-020`, `RTA-021`, `RTA-036`, `RTA-043` |
| `RTP-009` | `RTA-041` |
| `RTP-016` | `RTA-016`, `RTA-018`, `RTA-042` |
| `RTP-018`, `RTP-030` | `RTA-022`, `RTA-032` |
| `RTP-019`, `RTP-020`, `RTP-029`, `RTP-032` | modules `preferences`, `fonts`, `icons`, `code`; `RTA-014`, `RTA-033`, `RTA-034` |
| `RTP-023`, `RTP-024` | `RTA-004`, `RTA-044` |
| `RTP-027` | `RTA-030` |
| `RTP-028`, `RTP-031`, `RTP-037` | `RTA-031`, `RTA-045` |
| `RTP-038` | `RTA-006`, `RTA-046` |
| `RTP-039` | module `values`, `RTA-047` |
| `RTP-002`, `RTP-013`, `RTP-025`, `RTP-026`, `RTP-033` | release and content rules; no structure of their own |

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune has no stability promise, so an upgrade can break the mapping | medium | Exact revision (`RTA-004`); the coverage test finds changed fields (`RTA-021`) |
| A name in `values` turns out wrong after others use it | low | The struct types can grow; the first release is a 0.y version (`RTA-024`) |
| Rune takes long to compile for the first time | low | Without rune-kit-extended the checks compile two sets of features fewer (`RTA-026`) |
| The gallery breaks without anyone noticing, because the quick check does not cover it | low | `RTA-048` before each release and each change of the public interface |

## Open points

None.

## Release and rollback

Applications change nothing. The new way to read the system settings comes with RM-5; without it the older one still
works.
