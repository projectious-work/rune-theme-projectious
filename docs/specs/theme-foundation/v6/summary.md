# The theme follows brand release v4.2.0

## In short

The brand has published another release after v4.1.0. It makes status text and accent text in the dark appearances
easier to read, and names a blue for links. The theme goes directly to this release, so the next version does not start with an outdated brand.

## Key figures

| Figure | What it says |
|---|---|
| 7.13:1 | Lowest contrast of status text on its coloured ground in Navy Dark and Deep Dark; it was 6.04:1 |
| 6 | Colours that change; in Light only the one for links |

## What changes

| Topic | Before | After |
|---|---|---|
| Text and icon for success | Green `#6cc090` | Lighter green `#7ec89d` |
| Text and icon for a warning | Gold `#eda44a` | Lighter gold `#eeab57` |
| Text and icon for an error | Red `#f08b80` | Lighter red `#fba0a0` |
| Text and icon for information | Blue `#8aacc8` | Lighter blue `#93bfe4` |
| Accent text | Orange `#f09878` | Lighter orange `#fba37c` |
| Links | Orange, like accent text | Blue: `#3a5a82` in Light, `#93bfe4` in the dark appearances |
| Distance inside text fields | Fixed to Rune's 8 pixels | Still 8 pixels, but the coming specification of the spacing may change it to the brand's 12 |

## What it looks like

![The coloured titles and icons are slightly lighter; the rest of this picture keeps its colour](design/messages.png)

![Links are blue instead of orange](design/link.png)

## What you decide

| Point | What it means |
|---|---|
| Brand v4.2.0 instead of v4.1.0 | The fonts, licence texts and secondary text that you approved with version 5 stay part of it. Building v4.1.0 first is rejected, because it would be outdated at once. |
| Links become blue | The brand shows links in blue, and the theme so far in orange. This is the most visible change, also in Light. Keeping them orange is rejected, because it departs from the brand. |

## Promises

| Promise | Kept by |
|---|---|
| Colours, corners, shadows and motion have the values of brand release v4.2.0. | `TFN-004`, `TFN-014`, `TFN-032` |
| Status text, accent text and links reach at least 4.5:1 on the surfaces that the list names. | `TFN-019` |
| An application that uses the theme needs no change in its code. | `TFN-002`, `TFN-003` |

## The contract in prose

Version 5 of this contract moved the theme to brand release v4.1.0. A day after that release the brand published
v4.2.0. Its older status and accent colours were hard to read on raised surfaces such as dialogs, so it made them
lighter in the two dark appearances. This version adopts them.

The release also exports a colour of its own for links, a blue. The theme used the orange of accent text for them until
now. All links in Rune get the blue. Apart from that, Light looks as before.

Everything from version 5 stays: the lighter secondary text, the complete font files, the correct licence texts, and
the focus ring that is read from the brand's data. The fonts are the same files in both releases.

There is one small opening. Until now the contract fixed the distance between the edge of a text field and its text to
the value of Rune. The brand has a larger one. The distances of all components get a specification of their own, and
it may now set this value too. Until then nothing changes.
