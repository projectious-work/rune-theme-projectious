# See every state of every component, in every look at once

## In short

The gallery gets one page part for each kind of Rune component that shows all of its states together. A switch in the
sidebar puts every look side by side: Rune's own next to the three appearances of projectious.work. That way you can judge the
theme before a release without clicking through hundreds of examples.

## What changes

| Topic | Before | After |
|---|---|---|
| States | Spread over many examples; hover and pressed often only with the mouse | One example for each of 78 kinds of component, all states standing still and named |
| Missing components | About 20 kinds are not in the gallery, such as the code editor, drawers and timelines | All are there |
| Comparing looks | One look at a time | One look, or all five side by side |
| Dialogs and menus while comparing | Cover the window | Open in each panel, in its own look |
| Preferences | Neutral look and less motion | Also more contrast now, and every other preference as soon as the theme has it |

## What it looks like

![Each state of the switch, in Rune's own look and in the three appearances at once](design/compare.png)

![An open dialog stands inside the panel of its look](design/dialogs.png)

## What you decide

| Point | What it means |
|---|---|
| Five looks in the comparison | Rune's light look stands beside Light, Rune's dark look beside Navy Dark, then Deep Dark. Nothing else can be put into the comparison. |
| Pictures of a state | Hover, pressed and focus are shown standing still. For some components the gallery has to look into Rune's internals for that, which must be checked at each Rune update. |
| Drawers and sheets | They cover the whole window, so they open one at a time, in the look where you press the button. |

## Status

| Step | State | Deviation |
|---|---|---|
| Comparison of all looks | done | Built and tested, but not merged; the pictures come from it |
| States of all 78 kinds of component | done | Built and tested, but not merged |
| Larger text, underlined links and the other preferences | not started | They follow the preferences of the theme, which are a specification of their own |

## Promises

| Promise | Kept by |
|---|---|
| Every kind of Rune component has one example with all of its states. | `GAL-001`, `GAL-002` |
| What you see is the real component, not a picture of it. | `GAL-003` |
| You can compare each example in all looks at once. | `GAL-005` |
| A new component in Rune cannot be forgotten: a test names it. | `GAL-009` |
| The gallery works offline and keeps nothing. | `GAL-011` |

## The contract in prose

The gallery is the kitchen sink, the application in which all of Rune's components can be tried with this theme. It keeps
all that it has.

New is one example for each family of components: a family is what a person would call one component, such as button, date
picker or table. Seventy-eight families cover all of Rune's component library. The example shows every state that the
family has, with its name beside it. States that normally need a mouse or the keyboard stand still, so that they can be
compared and photographed. Where Rune lets the caller choose a state, the gallery uses that. Where it does not, the gallery
takes the values that the component itself has prepared for that state and draws them at rest.

The comparison draws an example five times, each time in another look and on the page colour of that look: Rune's light and
dark look, Light, Navy Dark and Deep Dark. Menus and tooltips open next to their own button. Dialogs stand inside
the panel. The preferences in the sidebar apply to all five.

The names of the examples are stable, because the list of supported components points to them as evidence. A test
compares that list with the gallery and with Rune, and fails when one of them has something that the others lack.
