# brand-values: overview (feature, v2)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-13; version 1 was RM-7.

## Goal

An application or library that draws its own components finds the right brand colour for each purpose, such as a hover fill, a
border or a level of a heat map, without typing in a brand value.

## Scope and non-goals

In scope: the values of version 1, and new the brand's three colour scales with twelve steps each.

- No change to the colours of Rune's components.
- No colours of Radix Colors. The brand follows its numbering and purposes, with colours of its own.
- No scales for success, warning, danger and info: the brand has none.
- No transparent variants of the steps. Radix has them, the brand does not.
- No mapping to the token types of any component library.
- No change to the chart colours of `chart-colours@v3`.

## Success criteria

- An application can colour ordered data, such as a heat map, from this module without a colour value of its own.
- The gallery shows all 36 steps in each appearance.

## Assumptions and dependencies

- The brand's release has all values in its data and in its token export. That holds for v4.3.0.
- The pinned release may change without a new version of this specification: it names places and no numbers.

## Decisions and alternatives

1. **A plain list of twelve colours for each scale,** like `spacing`. The steps 3 to 8 can be taken as a part of it. Rejected: a
   field for each purpose, such as `hover`, because the brand counts its steps; and a function `step(9)`, because it needs
   an answer for step 13.
2. **Index 0 is step 1.** That follows from a list. The documentation says it at the type, with a table.
3. **The names of the brand,** `midnight`, `orange` and `slate`, not `primary` or `accent`.
4. **A new version of this specification** instead of another one beside it, because `BVA-001` names every public item.
5. **Text steps are tested on the page and on cards.** On the levels above, step 11 falls below 4.5:1 in dark appearances, at
   lowest 3.71:1 on dialogs. The theme does not use it there, and the documentation warns.

## Risks

| Risk | Level | Response |
|---|---|---|
| Someone takes index 9 for step 9 | low | Table at the type, and an example in the documentation |
| Someone uses a step outside its purpose, for example 8 for text | low | The documentation names the purposes |
| The brand renames a scale or drops a step | low | The generator fails, and a new version of this specification decides |

## Open points

None.

## Release and rollback

Planned for v0.3.0. The field is an addition; nobody has to change anything. To take it back before 1.0, the field is
removed and the changelog says so.
