# The parts of the theme without rune-kit-extended

## In short

The theme crate depends on Rune only. The part that filled in the settings of rune-kit-extended is gone, and a small
public part with the brand's plain values takes its place.

## What changes

| Topic | Before | After |
|---|---|---|
| Dependencies | Rune, and rune-kit-extended by option | Rune |
| Translation of brand values for charts, grids and documents | In this theme | In rune-kit-extended, or in the application |
| The brand's spacing, text styles, surfaces and chart colours | Reachable only with the option | A public part of the theme, always there |
| Tests and gallery | Needed a matching release of rune-kit-extended | Need Rune only |
| Protection against a relapse | A check of the standard build | The check also covers tests, all options and the gallery |

## What it looks like

![The part for rune-kit-extended is gone; the public values are new and touch nothing else](diagrams/modules.toml)

## Options with pros and cons

### Public values, no dependency (recommended)

The theme offers plain values, and whoever draws other components translates them.

- For: both projects release on their own
- For: every library can use the values
- Against: the translation has to be written in the other project
- Effort: low, because the code exists

### Keep the option

The theme goes on filling in the settings of rune-kit-extended.

- For: an application needs one word to turn it on
- Against: each release waits for the other project
- Effort: none now, some with every release

### A third package for the translation

A small package between the two knows both sides.

- For: both sides stay clean
- Against: one more package to release and to keep in step
- Effort: medium

## What you decide

| Point | What it means |
|---|---|
| Decision record ADR-0004 | It states that the theme never depends on another component library, not even for its tests. |
| New public part of the theme | Its names stay stable from now on. Changing one later breaks applications. |
| The option goes away | An application that uses it has to change. The other two ways are rejected. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code without rune-kit-extended | done | On a branch, with all tests passing; not merged |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with rune-kit-extended | Remove the option from the theme's entry and take the projectious theme of that library |
| All other applications | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No other component library comes with the theme. | `RTA-046` |
| The brand's other values are there without an option and do not change the look of Rune's components. | `RTA-047` |
| A wrong brand value or a hidden dependency makes the checks fail. | `RTA-009`, `RTA-026` |

## The contract in prose

Brand values flow one way. A maintainer copies files from a release of the brand. A program checks them and writes the
values into the source of the theme. One part of the theme decides which value belongs to which setting of Rune's
components, and another hands the result to the application.

Until now a further part filled in the settings of rune-kit-extended. It is removed, together with its two options, its
tests, and the pages of the gallery that showed that library. The new part called "values" stands beside the others. It
gives the brand's spacing, text styles, page widths, motion, surfaces and chart colours for one appearance, as numbers
and colours. It decides nothing about any component.

The rule is strict on purpose. If only the tests used rune-kit-extended, they would need a version of that library that
itself needs a version of the theme, and the two would wait for each other again. So a check looks through all
dependencies, also those of tests and of the gallery, and fails if the library appears.

Everything else in the structure stays as it was.
