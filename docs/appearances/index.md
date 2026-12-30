# Appearances

> Light, Navy Dark and Deep Dark, and how one is selected.


The theme has the three appearances of the projectious.work brand.

| Appearance | Shown |
|---|---|
| **Light** | While the system is light, or when it is chosen |
| **Navy Dark** | While the system is dark, or when it is chosen |
| **Deep Dark** | Only when the user or the application chooses it |

## Core colours

Values from brand release v4.3.0:

| Role | Light | Navy Dark | Deep Dark |
|---|---|---|---|
| Page | `#f8f9fb` | `#132440` | `#0e1720` |
| Surface | `#ffffff` | `#1a2b3e` | `#131e2b` |
| Primary text | `#142438` | `#c5daf0` | `#c5daf0` |
| Secondary text | `#546a82` | `#acbac6` | `#acbac6` |
| Border | `#cdd0d5` | `#2e4b68` | `#263f5a` |

The identity accent is `#e05232`. White text on a filled control uses the
darker accent-solid `#cc4528`, which has enough contrast. An accent badge in the dark
appearances has near-black text on the accent itself.

The [brand token file](https://github.com/projectious-work/brand/blob/v4.3.0/src/data/brand.yaml)
is the authority if a value here differs.

## Code and terminal panels

Code and terminal output stand on dark panels in every appearance, as the brand asks:
`#131e2b` for code and `#0e1720` for a terminal. The brand's light version has the
surface `#f4f5f7`. The application chooses it, for example for print; a panel does not
follow the appearance. [Getting started](/docs/getting-started.md#show-code-and-terminal-output)
shows how to use them.

## Choosing an appearance

An application passes an `AppearanceChoice` to `ThemeOptions`:

| Choice | System light | System dark | Scheme of the window |
|---|---|---|---|
| `System` (default) | Light | Navy Dark | `System` |
| `Light` | Light | Light | `Light` |
| `NavyDark` | Navy Dark | Navy Dark | `Dark` |
| `DeepDark` | Deep Dark | Deep Dark | `Dark` |

The last column is what `AppearanceChoice::color_scheme` returns. Set it on the
window, so that the title bar matches.

Rune tells a theme only whether the system is light or dark. Deep Dark can
therefore not follow a system setting; the user or the application chooses it.

A change takes effect in the next frame; by default Rune fades to the new
colours. Scroll positions and the keyboard focus stay,
if the elements have a key. See
[Getting started](/docs/getting-started.md#offer-the-choice) for the code.

## Accessibility preferences

Not in `v0.2.0`: there, text does not follow the system's size, and high contrast
only moves muted text and borders towards the text colour.

An application can offer six settings in one value, `Preferences`. Where a setting
can follow the system, that is the default, and a person's own choice wins.

| Setting | Field | Without a choice | Effect |
|---|---|---|---|
| High contrast | `high_contrast` | Follows the system | Black or white text and edges, stronger message colours, and a focus ring 3 units wide |
| Text size | `text_size` | The step nearest to the system's size | 100, 112.5, 125, 150 or 200 %; controls grow with their text |
| Looser text | `loose_text_spacing` | Off | More space between letters and lines |
| Underlined links | `underlined_links` | Off, but on with high contrast | A line under each link that uses `Preferences::link_underline` |
| Less motion | `reduced_motion` | Follows the system | Controls and panels jump to their place |
| Less transparency | `reduced_transparency` | Follows the system | An almost opaque backdrop behind dialogs |

[Getting started](/docs/getting-started.md#offer-accessibility-preferences) has the
code. What to keep in mind:

- **Leave room for text.** At 200 % a layout with fixed sizes cuts text off. Text
  follows the system without any code, so check this in every application.
- Switches, checkboxes, radio buttons and paddings do not grow with the text. Use
  Rune's labels, which can be pressed too.
- Rune has no setting for the underline of all links. Pass the result of
  `link_underline` to each `Link`. Links in Markdown always have a pale line.
- Looser text has no extra space between words. Tabs, some dialog titles, selects,
  hints and Markdown text loosen only in part.
- With less motion, colours still fade for a short moment. Spinners hold still,
  unless the application marks them as essential.
- Orange buttons and disabled controls look the same with high contrast.

The system's accent colour never replaces the brand's. The brand's strong focus ring
is always on: 2 units wide, or 3 with high contrast, and 2 units outside the control.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/appearances/index.md
