# Settings for people who see, read or move differently

## In short

Applications can offer six settings: high contrast, larger text, looser text, underlined links, less motion and less
transparency. Where it can, the theme follows what a person has already set in the operating system.

## Key figures

| Figure | What it says |
|---|---|
| 7:1 | Least contrast of texts, hints and links with high contrast; usual is 4.5:1 |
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

![Text and fields grow, and letters and lines stand further apart](design/text.png)

![In the dark appearances text and edges become white](design/contrast-navy.png)

## What you decide

| Point | What it means |
|---|---|
| Text follows the system | Whoever has larger text in the system sees larger text in every application after the update, without a setting. |
| One look for high contrast | The brand's website uses a weaker variant if only the system asks. The theme shows the full one in both cases. |
| Values from the brand's style sheet | The high-contrast colours stand only there, not in the brand's official value list. The theme notes the lines. |
| Accepted gap: links | Rune does not let a theme underline links. Each application has to pass the setting on. |
| Accepted gap: small parts | Switches and checkboxes do not grow with the text. |
| Accepted gap: words and fades | Loose text has no extra space between words, and with less motion colours still fade briefly. |

## Promises

| Promise | Kept by |
|---|---|
| Whoever sets nothing, in the application or the system, sees no change. | `PRE-004` |
| A person's own setting wins over the system. | `PRE-008`, `PRE-010`, `PRE-016`, `PRE-018` |
| Every setting works in all three appearances and together with the others. | `PRE-003` |
| With high contrast, text is clearly readable on every surface. | `PRE-009` |
| The theme does not save the settings. | `PRE-001` |

## The contract in prose

The brand already describes these settings for its website. This version brings them into applications.

High contrast makes text black on light and white on dark surfaces. Hints and secondary text come close to that. All edges
are as strong as the text, and the frame around the focused control is 3 pixels wide instead of 2. Messages get darker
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
