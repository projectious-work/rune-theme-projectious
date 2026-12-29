---
title: Appearances
description: Light, Navy Dark and Deep Dark, and how one is selected.
weight: 30
icon: moon
---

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

## Contrast, accent and text size

- When the system asks for increased contrast, the theme applies Rune's rule for
  it: muted text and borders move towards the text colour.
- The system's accent colour does not replace the brand's.
- The theme does not follow the system's text size yet. An application can call
  `KitTheme::with_text_scale`.
- The brand's strong focus ring is always on: 2 units wide, 2 units outside the
  control.

Preferences for contrast, text size, text spacing, underlined links, motion and
transparency are planned (RM-5 in the [roadmap](/roadmap.md)).
