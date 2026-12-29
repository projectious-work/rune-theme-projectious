# Text may grow inside the brand's distances

## In short

The distances in fields, badges, messages and menus stay as they are. One rule is loosened: when a person enlarges the
text, the controls around it may grow too.

## What changes

| Topic | Before | After |
|---|---|---|
| Heights of segmented controls, small badges and keyboard shortcuts, and text style in text areas | Always Rune's own values | Rune's own values at the usual text size; larger with larger or looser text |
| Paddings and gaps | The brand's steps | The same |

## What it looks like

Nothing changes on the screen by this version alone. A setting can now change a measure like this, for example:

```text
Small badge at 100 % text:  16 high, 8 at the sides
Small badge at 200 % text:  32 high, 8 at the sides
```

## What you decide

| Point | What it means |
|---|---|
| Distances do not grow with the text | At 200 % text, the space between text and edge stays 12 pixels in a field. Rune scales it that way. |

## Promises

| Promise | Kept by |
|---|---|
| Every distance that a theme can set in Rune is one of the brand's nine steps, at every text size. | `SPA-001`, `SPA-002` |
| At the usual text size and spacing nothing changes. | `SPA-002` |
| An application can still set another distance on a single component. | `SPA-004` |

## The contract in prose

The first version fixed the paddings and gaps, and with them every other measure of the same components, such as the height
of a small badge. That would forbid larger text: the letters would grow and the badge would not.

Now the other measures are fixed only for the usual text size and spacing. A feature that enlarges or loosens text says
which measures follow. The settings for people who see or read differently are the first such feature.
