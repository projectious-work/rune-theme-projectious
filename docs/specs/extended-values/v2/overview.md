# extended-values: overview (feature, v2)

Non-normative. Basis: `rune-theme-architecture@v3`.

## Goal

End this specification in an orderly way, because the theme no longer supports rune-kit-extended (`ADR-0004`).

## Scope and non-goals

In scope: the end of the features `extended` and `charts`. Two successors take over:

- `brand-values@v1` in this repository has the values.
- `projectious-theme@v1` in rune-kit-extended has their translation into that library's settings.

## Success criteria

- No current specification of this repository demands anything of rune-kit-extended.

## Assumptions and dependencies

- The old translation stays readable for the other project in commit `79c552a`, tag `spec/theme-foundation/v4`.
- That project's specification for the successor is frozen since 2026-12-29.

## Decisions and alternatives

1. **A last version instead of silence.** Without it, v1 would still count as current and demand the feature.
2. **One requirement for the end.** It makes the removal testable and carries the promise of the summary.

## Risks

| Risk | Level | Response |
|---|---|---|
| An application updates the theme before rune-kit-extended has its own projectious theme | medium | Only the release candidate had the feature; the application stays on that tag until then |

## Open points

None.

## Release and rollback

Applications remove the feature from the entry of the theme. To go back, they name the tag `v0.1.0-rc.1`.
