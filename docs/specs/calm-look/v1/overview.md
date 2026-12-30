# calm-look: overview (feature, v1)

Non-normative. Basis: `rune-theme-architecture@v4`. RM-14, before the stable version.

## Goal

The owner had the kitchen sink reviewed for its design. On 2026-12-30 they decided that the findings are checked and carried out before
version 1.0.0. This feature has those that concern the theme.

## Scope and non-goals

In scope: colour of selected rows, colours and grid lines of charts, gradients on controls, and the height of selects.

- **Progress bars stay in the brand's orange.** The brand's own progress bar has it (`_demo.scss`, `.pj-progress`).
- **The colour of a switch that is off stays.** The brand prescribes slate 9 in Light and slate 10 in the dark appearances
  (`components.md` of v4.3.0), so that the switch has 3:1. The flat look removes only the change from dark to pale.
- No component of Rune is copied or changed (`RTP-010`).
- Findings about the layout of the gallery are not part of this contract.

## Success criteria

- In the gallery no selected row and no chart looks like an error message.
- Buttons, switches and radio buttons are as flat as in the brand's own examples.

## Assumptions and dependencies

- Rune `6e57ad7` tints selected rows, selected text and matches in trees with `c.text_accent`, and draws charts in the
  accent and status colours. No component of it draws text in `c.text_accent` but the wheel picker and the timeline.
- `accessibility-preferences@v2` and `brand-values@v4` freeze with this version.

## Decisions and alternatives

1. **`c.text_accent` takes the colour of links.** Rune has one field for the tint of selected rows and for accent text, and takes links
   from it too by default. The brand marks the current entry of a navigation in pale midnight (`--pj-nav-active-bg`).
   Rejected: a style that each application passes to each table and tree, because most would forget it.
2. **The brand's colour for accent text moves to `values`** (`brand-values@v4`), so that applications still get it.
3. **A function for charts, not other values for the whole `Kit`.** Rejected: a blue `c.icon_accent`, which would also turn icons
   blue; and a quiet `c.border_weak`, which would take the edge of Rune's text fields below 3:1.
4. **`chart_kit` takes a finished `Kit`**, not an environment. The view has one at hand, with the person's text size and contrast.
   The `Kit` says whether it is dark, so the function needs no other input.
5. **The palette of `chart-colours@v3`,** which the owner approved, and not the brand's three chart colours, whose second is the accent.
6. **The gradient of contrast buttons and the height of selects stay in Rune.** It offers no value for them. Both are recorded, with
   the way an application can change them.

## Risks

| Risk | Level | Response |
|---|---|---|
| An application used `c.text_accent` for orange text, which becomes blue | medium | The changelog names the replacement; one known project, rune-kit-extended, is told |
| Applications build charts without `chart_kit` | medium | Listed as a deviation and shown in the documentation |
| Secondary text on a selected row stays below 4.5:1 | medium | Listed as a deviation; high contrast solves it |

## Open points

None.

## Release and rollback

Planned for v1.0.0, tried in its next candidate. Applications compile without a change. To take it back, the assignments in the mapping
and the function are removed before 1.0.0; after it, the function stays.
