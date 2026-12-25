# Readable secondary text on tooltips and dialogs

## In short

Applications that use the additional components of rune-kit-extended get the values of brand release v4.1.0 too.
Secondary text is now readable on every level of depth, also on tooltips and in dialogs.

## What changes

| Topic | Before | After |
|---|---|---|
| Secondary text on tooltips in Navy Dark | 4.43:1, below the required 4.5:1 | 5.45:1 |
| Secondary text in dialogs in Navy Dark and Deep Dark | 3.70:1, below the required 4.5:1 | 4.56:1 |
| Test of this contrast | None for dialogs, a noted exception for tooltips | Every level is tested in every appearance |

## What it looks like

![On every level the contrast is now above the required 4.5:1](design/levels.svg)

## What you decide

| Point | What it means |
|---|---|
| Two deviations are gone | You no longer have to accept unreadable secondary text on these surfaces. Leaving it untested is rejected. |
| Short life of this version | The planned separation from rune-kit-extended replaces it later. It is needed until then, because the present version requires an exception that no longer exists. |

## Promises

| Promise | Kept by |
|---|---|
| Main and secondary text reach at least 4.5:1 on page, card, tooltip and dialog. | `EXV-010` |
| The remaining exceptions stand in the list of deviations. | `EXV-011` |
| All other values stay as they are. | `EXV-005`, `EXV-006` |

## The contract in prose

The theme can give rune-kit-extended the brand's type sizes, distances, motion, and the surfaces of four levels of
depth: page, card, floating surface and dialog. In the dark appearances a higher level is lighter. The brand's old
secondary text was too dark for the two highest levels. The first version of this contract recorded that for
tooltips. For dialogs it was found later.

Brand release v4.1.0 has a lighter secondary text. This version therefore drops the recorded exception and requires
the contrast on all four levels, in Light, Navy Dark and Deep Dark. If a later brand release goes below it, a
test fails.

Sizes, distances, surfaces and motion are the same in both brand releases. The way to turn the values on stays the
same as well.
