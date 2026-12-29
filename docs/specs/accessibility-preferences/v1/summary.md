# Settings for people who see, read or move differently

## In short

Applications can offer six settings: high contrast, larger text, looser text, underlined links, less motion and less
transparency. Where it can, the theme follows what a person has already set in the operating system.

## Key figures

| Figure | What it says |
|---|---|
| 7:1 | Least contrast of main text, hints and links with high contrast; usual is 4.5:1, which orange text and white on orange buttons keep |
| 200 % | Largest text, in five steps from 100 % |

## What changes

| Topic | Before | After |
|---|---|---|
| High contrast | Only if the system asks, and with a small effect: grey becomes a little darker | Black or white text and edges and a wider focus frame, by setting or if the system asks |
| Text size | Always 100 %; the system's setting is ignored | 100, 112.5, 125, 150 or 200 %, by setting or like the system |
| Text spacing | One | A looser one can be chosen |
| Links | A line only under the pointer | A line always, by setting or with high contrast |
| Motion | Follows the system | Can also be set in the application |
| Transparency | A pale black behind dialogs | Can be almost opaque dark blue, by setting or if the system asks |

## What it looks like

![Text and edges become black, and grey text becomes nearly black](design/contrast.png)

![Text and fields grow, and letters stand further apart; headings with a size of their own only get looser](design/text.png)

![The frame around the focused field is wider, and links have a line](design/focus-links.png)

## What you decide

| Point | What it means |
|---|---|
| Text follows the system | Whoever has larger text in the system sees larger text in every application after the update, without a setting. A layout with fixed sizes can then cut text off. |
| Five sizes only | A size of the system between two steps is rounded to the nearer one, and sizes below 100 % are ignored. |
| One look for high contrast | The brand's website uses a weaker variant if only the system asks. The theme shows the full one in both cases. |
| Values from the brand's style sheet | The high-contrast colours stand only there, not in the brand's official value list. |
| Orange buttons stay | White on them has 4.7:1 in high contrast too. Quiet fills, such as the track of a slider, stay pale. |
| Accepted gap: links | Rune does not let a theme underline links. Each application has to pass the setting on. |
| Accepted gap: small parts | Switches and checkboxes do not grow with the text. |
| Accepted gap: loose text | No extra space between words, and some components, such as tabs, selects and Markdown text, loosen only in part. |
| Accepted gap: motion | With less motion colours still fade briefly, where the brand changes them at once. |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of applications | Check layouts at 200 % text. Give fixed sizes room, or set the text size to normal. |

## Promises

| Promise | Kept by |
|---|---|
| Whoever sets nothing, in the application or the system, sees no change. | `PRE-004` |
| A person's own setting wins over the system. | `PRE-008`, `PRE-010`, `PRE-016`, `PRE-017` |
| Every setting works in all three appearances and together with the others. | `PRE-003` |
| With high contrast, main text, hints and links have at least 7:1 on every surface, and orange text 4.5:1. | `PRE-009` |
| The theme does not save the settings. | `PRE-001` |

## The contract in prose

The brand already describes these settings for its website. This version brings them into applications.

High contrast makes text black on light and white on dark surfaces. Hints and secondary text come close to that. The edges
of cards, fields and buttons are as strong as the text, and the frame around the focused control is 3 pixels wide instead of 2. Messages get darker
or lighter text and a visible edge. Orange buttons stay as they are, because white on them is readable. Disabled controls
keep a pale edge, so that they can still be told apart.

Text grows in the brand's five steps. If the system has a size between them, the nearest one is taken. Buttons, fields
and lists grow along. An application has to leave room for that.

Loose text puts more space between letters and lines. The brand uses it to test layouts; for some people it makes
reading easier.

Contrast, text size, motion and transparency have three positions: like the system, on, and off. Loose text and underlined
links are only on or off, because no system tells the theme about them.

For developers it takes one value with the settings and one call around the view of a window. The application decides
where it shows and saves the settings.
