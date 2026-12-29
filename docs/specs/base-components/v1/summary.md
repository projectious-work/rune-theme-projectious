# Code panels, accent badges and the component list

## In short

Code and terminal output get the brand's dark panels, accent badges become easier to read in the dark appearances, and a
list shows which of Rune's components are styled.

## What changes

| Topic | Before | After |
|---|---|---|
| Code and terminal output in Light | Light panels in Rune's colours | Dark panels in the brand's colours |
| Light code panels | Follow the appearance | The brand's light version, if an application asks for it |
| Accent badge in Navy Dark | Contrast 3.28 | Contrast 4.66; at least 4.5 is needed |
| Accent badge in Deep Dark | Contrast 3.82 | Contrast 4.66 |
| Switches, checkboxes, radio buttons and sliders, in the dark appearances | Darker orange | The same brighter orange as the badge |
| Which components are styled | Not written down | A list of 78 groups: 54 with an example, 24 still open |

## What it looks like

![Code and terminal output are dark in the light appearance too, in the brand's colours; a light variant exists](design/code-after.png)

![The badge gets a brighter orange and darker text](design/badge-after.png)

![One new part holds the code colours; the theme and the mapping use it](diagrams/modules.toml)

## What you decide

| Point | What it means |
|---|---|
| Code is dark everywhere | As in the brand, a dark code panel also stands on a light page. An application can choose the light version. |
| Brighter orange in the dark appearances | Badges, switches, checkboxes, radio buttons, sliders and drag lines change together, because Rune has one value for them. Submit buttons stay as they are. |
| New exception: swiped rows | If a list row has an orange action behind it, its white text has contrast 3.87 instead of 4.71 in the dark appearances. |
| Accepted gaps | An application must apply the panel itself. Macros and invalid code have no colour of their own, and black terminal text is invisible on the dark panel. |

## Promises

| Promise | Kept by |
|---|---|
| Text on an accent badge is readable in all three appearances. | `BCO-002` |
| Every kind of source text is readable on its panel, dark or light. | `BCO-011` |
| A code panel looks the same whatever appearance the application has. | `BCO-004` |
| A new component in Rune cannot be forgotten: a check fails until it is in the list. | `BCO-012` |
| Applications that do not need terminal output get nothing extra. | `BCO-007` |

## The contract in prose

The brand shows source text and terminal output on dark panels, also on light pages. Rune has no setting for that. But a
theme can be applied to a part of a window, and this version uses that: the theme offers a second, small theme for
a panel. An application puts it around the code and passes on the brand's colours for keywords, text, numbers
and so on. For terminal output there are the brand's sixteen colours. They are an option, so that an application without
terminal output does not carry them.

The brand also has a light version of these colours. An application can choose it, for example for printing. A panel does
not switch by itself when the appearance changes.

On accent badges, the text was too close to the orange in the dark appearances. Now the brand's brighter orange
stands behind near-black text. Rune uses the same orange for switches, checkboxes, radio buttons, sliders and drag lines, so
they become brighter too. In Light nothing changes.

The new list names every component of Rune, the values it reads from the theme, and an example in the gallery. Where no example
exists yet, the list says so. The gallery that follows adds them.

What Rune cannot do stays written down as an exception, with what a person sees of it.
