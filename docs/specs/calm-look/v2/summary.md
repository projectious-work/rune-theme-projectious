# A submit button gets darker under the pointer

## In short

When the pointer is over a submit button, the button gets paler today, and its white text is hard to read in the light appearance. The
brand makes the button darker there. This version does the same. Everything else in the contract for the calmer look stays.

## What changes

| Topic | Before | After |
|---|---|---|
| Submit button under the pointer | Paler in Light, darker in the dark appearances | Darker everywhere, in the brand's colour for it |
| White text on it in Light | 3.9:1, below the minimum of 4.5:1 | 5.4:1 |
| Everything else | As in version 1 | The same |

## What it looks like

![Under the pointer the submit button is darker, as on the brand's website, in place of paler](design/controls.png)

## What you decide

| Point | What it means |
|---|---|
| Accepted gap: the pressed button | While the button is held down in Light, it is still paler, with about 3.5:1. Rune uses one colour for this and for the dark buttons, which need it pale. The list of known deviations grows from 26 to 27. |

## Promises

| Promise | Kept by |
|---|---|
| White text on a submit button is readable at rest and under the pointer. | `CLK-004`, `CLK-014` |
| Selected rows, charts, switches and radio buttons stay as approved. | `CLK-001`, `CLK-005`, `CLK-006`, `CLK-008` |

## The contract in prose

Rune lays a thin layer of white over a button when the pointer is on it. On the red-orange submit button this makes the white text harder to
read. The brand has a colour of its own for this moment, a darker red-orange. The theme now gives this colour to Rune.

For the moment in which the button is held down, Rune has only one colour for all strong buttons. In the light appearance the others are
nearly black, and need a pale layer to show that they are pressed. So the theme leaves this colour alone. The gap has been there
since the first version and is now in the list.

All earlier decisions about selected rows, charts, switches and buttons hold as before. No application has to change anything.
