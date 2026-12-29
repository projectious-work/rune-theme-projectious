# The brand's other values, open to everyone

## In short

The theme offers the brand's spacing, text styles, page widths, motion, surfaces and chart colours as plain values.
rune-kit-extended builds its own projectious theme from them, and any application can read them too.

## What changes

| Topic | Before | After |
|---|---|---|
| Reading a brand value that Rune has no setting for | Only through rune-kit-extended | Directly from the theme |
| Secondary text on dialogs | The poor contrast was in no list | Tested, and listed while the brand misses the minimum |
| New brand release | Needs a new version of this contract | The contract stays; the test compares with the brand's own file |
| Gallery | Showed the values inside rune-kit-extended | One page shows all values |

## What it looks like

![The gallery shows every value: spacing, text styles, surfaces and chart colours](design/values.png)

## What you decide

| Point | What it means |
|---|---|
| Two exceptions for the moment | Secondary text on the brand's surface for floating parts reaches 4.43:1 in Navy Dark, and 3.70:1 on the one for dialogs in both dark appearances; 4.5:1 is required. Rune's own dialogs are not affected. Both exceptions end with the new brand release. |
| Names are public | Libraries build on them, so they stay. |

## Status

| Step | State | Deviation |
|---|---|---|
| Module, tests and gallery page | done | On a branch, not merged |

## Promises

| Promise | Kept by |
|---|---|
| Each value equals the brand release that the theme names. | `BVA-003`, `BVA-006` |
| The values are there without an option, and Rune's components look the same. | `BVA-004`, `BVA-005` |
| Text that is hard to read on a surface is listed. | `BVA-007`, `BVA-008` |

## The contract in prose

Rune's components take their colours and sizes from a set of values called a Kit, and the theme fills it. The brand has
more values than the Kit has places: nine steps of distance, eleven text styles, the widths at which a page changes its
layout, durations and curves for motion, and the surfaces of four levels of depth. Charts have colours, too.

The theme offers these values in one place, for Light, Navy Dark and Deep Dark. Whoever draws a chart or a plan asks for
the values of the current appearance and uses what fits. The theme does not say which value belongs to which part of a
chart. That is up to the one who draws it, for example to rune-kit-extended.

The values are not typed in by hand. The same program that reads the brand's other values writes them, and tests
compare them with the brand's own file.

Tests also measure how readable text is on the four surfaces. With the brand release in use today, secondary text is too
dark on the two highest ones. The list of exceptions says so with the measured numbers. The next brand release has a
lighter text; then the test demands that the entries go.
