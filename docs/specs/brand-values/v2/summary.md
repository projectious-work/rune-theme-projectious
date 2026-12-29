# The brand's colour scales with twelve steps

## In short

The brand has three colours in twelve steps each, from pale to dark. The theme now offers all of them, so an application can
pick the right shade for a background, a border or a heat map without copying colour codes.

## What changes

| Topic | Before | After |
|---|---|---|
| Colour steps of the brand | Not readable; a few are hidden in other colours | All 36 steps for each appearance |
| Gallery | The brand page has no scales | It shows the three scales with numbers |
| Rune's components | In the brand's colours | The same, nothing changes |

## What it looks like

![The gallery shows the three scales with their twelve steps](design/values.png)

## What you decide

| Point | What it means |
|---|---|
| Only the brand's three colours | Midnight, Orange and Slate. Green, yellow or red scales as in Radix do not exist in the brand, so the theme has none. |
| Counting | The brand counts from 1, a list in Rust from 0. Step 9 is therefore `midnight[8]`. The documentation shows it. |
| Accepted limit | Step 11 is readable on pages and cards. On menus and dialogs in dark appearances it can be too weak (at lowest 3.71:1, 4.5:1 is needed). The documentation warns. |

## Terms and idea explained

A colour scale is one colour in twelve steps. Each step has a fixed purpose, whatever the colour. The idea comes from Radix
Colors, a public collection of colours for user interfaces. The brand uses its numbering with colours of its own.

| Steps | Purpose |
|---|---|
| 1 and 2 | Backgrounds |
| 3 to 5 | Fills of buttons, rows and fields: normal, under the pointer, active |
| 6 to 8 | Borders, from subtle to strong |
| 9 and 10 | Strong fills |
| 11 and 12 | Text |

Example: the border of a box takes step 7. In a dark appearance step 7 is another colour, but still right for a border.

## Status

| Step | State | Deviation |
|---|---|---|
| Scales, tests and gallery page | in progress | A trial build runs; nothing is merged |

## Promises

| Promise | Kept by |
|---|---|
| Each step equals the brand release that the theme names. | `BVA-006`, `BVA-012` |
| The two steps for text are readable on pages and cards in all three appearances. | `BVA-013` |
| Rune's components look the same as before. | `BVA-005` |

## The contract in prose

The theme already offers values of the brand that Rune has no place for: distances, text styles, page widths, motion, surfaces and
chart colours. This version adds the brand's colour scales. The rest of the contract stays as it was.

There are three scales. Midnight is the blue for structure and text, Orange is the accent, and Slate is a grey for supporting
parts. Each has twelve steps for Light, Navy Dark and Deep Dark. The brand has a special Midnight for Navy Dark; Orange and
Slate are the same in both dark appearances.

An application asks for the values of the current appearance and takes the step it needs. For data with an order, such as a heat
map, the brand recommends the steps 3 to 8 of one colour. The documentation repeats that, and the purpose of every
step.

The colours are not typed in by hand. The program that reads the brand's other values writes them, and it stops if the
brand's two files disagree. Tests compare every step with the brand's own file and measure how readable the text steps are.

The five chart colours for lines and bars stay as you chose them. The scales are an offer beside them.
