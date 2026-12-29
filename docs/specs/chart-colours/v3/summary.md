# Chart colours without a switch

## In short

Your five chart colours and the two for rising and falling values stay as they are. An application now reads them
directly from the theme. The contract also corrects a wrong statement about the brand.

## What changes

| Topic | Before | After |
|---|---|---|
| Getting the colours | An option of the theme, only with rune-kit-extended | Always there, for every application |
| Colours of axes, ramps and labels | Filled in by the theme for rune-kit-extended | Decided by whoever draws the chart |
| Statement about the brand | "The brand has no chart colours yet" | The brand has three, and its rule is "no fourth series" |
| List of exceptions | No entry | One entry: five colours of our own instead of the brand's three |

## What it looks like

![The colours are the ones you chose on 2026-12-25; none changes](design/preview.png)

## What you decide

| Point | What it means |
|---|---|
| Exception from a brand rule | The brand allows three series in midnight, orange and slate. The theme keeps your five colours, because applications need more lines and orange marks actions. Taking the brand's three is rejected for now. |
| The switch goes away | It never was in a release. |

## Status

| Step | State | Deviation |
|---|---|---|
| Colours in the public values, with tests | done | On a branch, not merged |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that already use the switch from the main branch | Remove it and read the colours from the theme's values, or use the projectious theme of rune-kit-extended |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The seven colours are the same as before in each appearance. | `CHC-014` |
| Each is visible on page and card, and they can be told apart with red-green colour blindness. | `CHC-003`, `CHC-004`, `CHC-005` |
| The list says openly that they are not the brand's. | `CHC-011` |

## The contract in prose

A chart needs colours for its lines and bars. You chose five on 2026-12-25: blue, ochre, lilac, teal and plum, and also
green for rising and rose for falling values. They were measured. Each has enough contrast against the page and
against a card, and people with red-green colour blindness can tell them apart. None of this changes.

What changes is the way to them. So far an application had to turn on a switch, and the theme then filled in the
settings of rune-kit-extended. Now the colours stand with the brand's other values in the theme, ready for everyone.
rune-kit-extended takes them from there.

The earlier versions said that the brand has no colours for charts. That was a mistake. The brand's page about colour
describes three, taken from its own scales, and rules out a fourth. Our five are therefore an exception, and
the list of exceptions says so from now on. If the brand takes over the palette later, the entry disappears.
