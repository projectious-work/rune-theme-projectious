# Appearances

> Light, Navy Dark and Deep Dark, and how one is selected.


The theme will support the three appearances of the projectious.work brand.

| Appearance | Planned use |
|---|---|
| **Light** | When the system is in light mode |
| **Navy Dark** | When the system is in dark mode |
| **Deep Dark** | Only when the user or the application chooses it |

## Core colours

Values from brand release v3.0.2:

| Role | Light | Navy Dark | Deep Dark |
|---|---|---|---|
| Page | `#f8f9fb` | `#132440` | `#0e1720` |
| Surface | `#ffffff` | `#1a2b3e` | `#131e2b` |
| Primary text | `#142438` | `#c5daf0` | `#c5daf0` |
| Secondary text | `#546a82` | `#97a8b8` | `#97a8b8` |
| Border | `#cdd0d5` | `#2e4b68` | `#263f5a` |

The identity accent is `#e05232`. White text on a filled control uses the
darker accent-solid `#cc4528`, which has enough contrast.

The [brand token file](https://github.com/projectious-work/brand/blob/v3.0.2/src/data/brand.yaml)
is the authority if a value here differs.

## Selecting Deep Dark

Rune describes a window's environment with `KitEnv`, which only distinguishes
light from dark. Deep Dark therefore cannot come from the system setting. The
theme needs its own preference for it.

## Accessibility preferences

Appearances combine with preferences for contrast, text size up to 200%,
spacing, reduced motion and reduced transparency. The brand's strong focus ring
is always on, because its quiet ring is too faint to rely on. `KitEnv` already
reports increased contrast and text scale. How the theme receives the others is
still to be designed.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/appearances/index.md
