# accessibility-preferences: overview (feature, v2)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-14; `v1` belongs to RM-5.

## Goal

People who need stronger contrast, larger or looser text, underlined links, less motion or less transparency get it in
every application with this theme, as the brand defines it. The owner approved the roadmap with this item on 2026-12-29.

## Scope and non-goals

In scope: the six preferences of `RTP-019`, each on its own and together, in all appearances, and following the system.

- No settings page. The gallery shows one; an application builds its own.
- No saving. The application keeps the values.
- No replacement of Windows contrast themes (forced colours); Windows is not a target of the theme at present.
- No change of the colours of code and terminal content. The specification of the panels decides them.

## Success criteria

- The gallery shows each preference with real rendering, and a form can be used at 200 % text.
- An application needs one value for the preferences and one call around its view.

## Assumptions and dependencies

- `rune-theme-architecture@v4` lets the module `theme` read motion and transparency from Rune while a view is built.
- `theme-foundation@v8` lets this feature change fixed values of a `Kit` under a condition (`TFN-034`).
- `component-spacing@v2` lets text size and loose spacing change measures that it fixes (`SPA-002`). It freezes with this
  version.
- `calm-look@v1` freezes with this version.
- The brand's high-contrast colours, text sizes and spacing stand only in its style sheet
  `input/projectious.work Design System/colors_and_type.css`, not in `brand.yaml` or the token export. They are recorded with
  their lines, as `RTA-032` asks.

## Decisions and alternatives

`v2` changes one colour: with high contrast, `c.text_accent` is that of links, as `calm-look@v1` has it without. Rejected: leave
it, which would tint selected rows red for the people who most need clear colours. The decisions of `v1` stay:

1. **The brand's high-contrast colours, also when the system asks.** Until now the theme used Rune's rule, which moves
   grey text and edges only part of the way. The brand has a weaker set for the system's request; one look
   for both is easier to test and gives the person who asks the full effect.
2. **`None` follows the system**, `Some(false)` refuses its request. A plain switch could not tell the two apart.
3. **A type `WindowTheme` beside `KitTheme`.** Rune does not tell a `KitTheme` about motion and transparency. The
   alternative, that each application reads both and rebuilds its theme, fails when the system changes while it runs.
4. **Motion through Rune's own switch, not through the durations of the `Kit`.** The switch also stops movement that no
   theme controls, such as scrolling.
5. **A function for the underline.** Rune gives a theme no setting for links. An own link component would copy Rune's.
6. **The nearest step for the system's text size.** The brand has five steps; a step between them is untested.
7. **Disabled controls keep their quiet edge** in high contrast, so that they still look disabled.
8. **The strong accent of buttons stays.** White on it has 4.71:1; the brand does not strengthen it either.
9. **The values stand in the supplement**, as `RTA-032` asks, with colours as texts beside its numbers. A colour has two
   entries, because each has a line of its own in the style sheet.
10. **`TextSize::scale` is written in the module `mapping`.** The module `preferences` may not read brand values.
11. **Text sizes below 100 % are not followed.** The brand has none, and the theme's smallest text is 12 already.

## Risks

| Risk | Level | Response |
|---|---|---|
| At 200 % text an application's fixed layout cuts text off | medium | The documentation says what grows; the gallery has a page for the check |
| Applications forget the underline, because it needs a call at each link | medium | Listed as a deviation and shown in the documentation |
| The brand changes its high-contrast colours without notice, because they are not in its export | low | The lines are recorded and compared at each brand release |

## Open points

None.

## Release and rollback

Applications change nothing. Planned for v1.0.0 with `calm-look@v1`, and taken back together with it.
