# component-spacing: overview (feature, v2)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-5; `v1` belongs to RM-10.

## Goal

The theme follows the brand in its distances too, as far as Rune lets a theme set them. The owner asked for this on
2026-12-25.

## Scope and non-goals

In scope: all paddings and gaps in `Kit::metrics` of the pinned Rune revision, except those of buttons, which
`theme-foundation` has.

- Distances that are fixed numbers in Rune's components. The theme may neither change Rune nor copy its code
  (`RTP-010`). The projectious theme of rune-kit-extended can offer components of its own for them.
- Distances between components. They belong to the application, which reads the steps from `values`.
- Heights, radii and icon sizes stay as they are.

## Success criteria

- In the gallery, fields, badges, checkboxes, messages and menus have the brand's distances.
- The coverage list says for each group which distances come from the brand.

## Assumptions and dependencies

- `theme-foundation@v8` leaves `padding_x` of text fields to another feature.
- `accessibility-preferences@v1` is the first feature that changes text size and spacing. It freezes with this version.

## Decisions and alternatives

`v2` changes one rule: a feature that lets a person enlarge or loosen text may change the heights and text styles of these
groups (`SPA-002`). `v1` fixed them in every environment, so that text could not grow. The decisions of `v1` stay:

1. **The brand rule "every padding is a step"** decides, not the nearest number alone. The brand gives typical uses: 4
   between icon and label, 8 for tight padding, 12 for controls.
2. **12 in text fields and text areas.** The brand names 12 as control padding, and its own web fields have it. Its web
   text area has 8 above and below; Rune has one number for all sides, so the sides decide.
3. **8 in compact badges.** The brand's web tags have 8 at the sides. Rune's standard badge has a fixed distance and stays.
4. **8 between a checkbox and its label.** Rune's 12 is a step too, but both parts belong together; the brand's web form
   has about 7.
5. **Messages 8 above and below instead of 10,** the tight step, so that they do not grow.
6. **Compact menus 4 instead of 2.** 2 is no step.
7. **Values that Rune already has on a step are set anyway.** If Rune changes its default later, the look stays.

## Risks

| Risk | Level | Response |
|---|---|---|
| A narrow column cuts off longer text in a field, because 8 units of width are gone | low | The gallery's pages are compared before and after; an application can widen the field |
| The result looks uneven, because fixed distances in Rune do not follow | medium | Listed as a deviation (`SPA-006`); a spacing scale in Rune would solve it |

## Open points

None.

## Release and rollback

Applications change nothing; the distances are those of `v1`. An application that needs an old distance sets it on
the component. To take the change back, the assignments in the mapping are removed.
