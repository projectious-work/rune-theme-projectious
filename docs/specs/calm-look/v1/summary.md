# A calmer look for selections, charts and buttons

## In short

A design review found places where the theme looks like an error message although nothing is wrong: selected rows are reddish, and charts
use the brand's red-orange. Buttons and switches also have gradients that the brand does not have. This version corrects that before 1.0.

## What changes

| Topic | Before | After |
|---|---|---|
| Selected rows in tables and trees, selected text | Reddish, like an error | Grey-blue |
| Colours of data in charts | Red-orange, green and other colours of messages | The five colours of the approved chart palette, blue first |
| Grid lines in charts | As dark as the edge of a field | As pale as the edge of a card |
| Submit buttons, switches, radio buttons | Paler at one end | One even colour |
| Selects in the gallery's forms | 28 high, 4 lower than text fields | 32 high, like text fields |

## What it looks like

![Data is blue and olive in place of red and green, and the grid lines are quiet](design/charts.png)

![A selected row is grey-blue in place of reddish](design/selection.png)

![Submit buttons and switches are flat, and the select in the form is as high as the field beside it](design/controls.png)

## What you decide

| Point | What it means |
|---|---|
| Progress bars stay orange | The brand's own progress bar has this colour. Another one would have to be decided in the brand first. |
| Switches that are off stay grey-blue | The brand prescribes this dark tone, so that people with weak eyesight see the switch. Only the gradient goes. |
| Charts need one call | Rune has no colours for charts. An application has to ask the theme for them, or its charts stay red-orange. |
| Text in accent colour | Applications that write text in the accent colour of Rune's theme get blue text and have to replace one name to keep orange. |
| Accepted gap: contrast buttons | The dark buttons keep their gradient, because Rune fixes it. An application can remove it on each button. |
| Accepted gap: selects | Rune fixes the lower height. An application sets the larger one on each select. |
| Accepted gap: grey text on a selected row | It has about 4:1 in place of 4.5:1, nearly the same as today. High contrast solves it. |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers whose application writes text in `c.text_accent` | Read `accent_text` from the theme's brand values in its place. |
| Developers whose application shows charts | Build them with `chart_kit`. |

## Promises

| Promise | Kept by |
|---|---|
| The main text on a selected row is readable in every appearance, at 4.5:1 or more. | `CLK-003` |
| White text on a submit button is readable over its whole height. | `CLK-004` |
| Text size and high contrast work in charts too. | `CLK-008` |
| The knob of a switch stands out from its track, on and off. | `CLK-007` |

## The contract in prose

Rune colours a selected row with a little of the colour for accent text. In our theme that was a red-orange, so the row looked pink. The
theme now puts the colour of links there, a grey-blue. Text that a person marks with the pointer gets the same tone.

Rune has no colours for charts. It takes the accent for the first series and then the colours for success, warning and danger. A bar in
the brand's red-orange can hardly be told from one that reports danger. The theme has had a palette for data since its first version, but
Rune's charts did not get it. A new function hands it over: the application passes the values of its window and gets those for a chart. The
same function makes the grid lines pale. With high contrast they stay strong.

The brand draws buttons and switches in one even colour. Rune puts light on their upper or lower part. The theme switches that off for
submit buttons, switches and radio buttons. White text on a submit button becomes easier to read, because the pale upper part is gone. For
the dark contrast buttons Rune has no such switch.

Two findings of the review lead to no change of colour, because the brand decides otherwise: progress bars are orange there, and a switch
that is off has a dark grey-blue track.
