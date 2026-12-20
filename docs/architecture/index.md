# Architecture

> What the theme owns, and how it relates to Rune, rune-kit-extended and the brand.


The theme supplies values. It does not define components, and no component
depends on it.

{{< mermaid >}}
flowchart TD
  APP[Application] --> TH[rune-theme-projectious]
  APP --> EXT[rune-kit-extended]
  TH --> EXT
  TH --> KIT[rune-kit]
  EXT --> KIT
  BRAND[(brand release)] -. generates values .-> TH
{{< /mermaid >}}

Solid arrows mean "depends on". The theme's dependency on `rune-kit-extended`
is planned to be optional, so that an application can use the theme with
Rune Kit alone.

## Types, values and defaults

| Part | Example | Owner |
|---|---|---|
| Token type | A chart needs a grid-line colour | The component's library |
| Default value | Use the Kit's weak border colour | The component's library |
| Brand value | Use this projectious.work colour | This theme |

Because every token type has a default, extended components also work without
this theme.

Rune Kit already has the mechanism. A library implements the `KitExt` trait on
its token type and derives defaults from any `Kit`. A theme attaches its own
values with `Kit::with_ext` or `KitTheme::with_ext`. No separate token crate is
needed.

## Two repositories

The original briefing proposed one Cargo workspace for both crates. They now
live in two repositories, so both must pin the **same Rune revision**. Cargo
treats two revisions as different crates, and their `Kit` types would not be
compatible.

## Specifications

The [specifications](https://github.com/projectious-work/rune-theme-projectious/tree/main/docs/specs)
define the product, its structure and its first feature in detail. The
[decision records](https://github.com/projectious-work/rune-theme-projectious/tree/main/docs/adrs)
explain the main choices.

## Design baseline

The design was checked against these revisions. They are a starting point, not
a decision about what to ship.

| Source | Revision |
|---|---|
| Rune | [`834d403`](https://github.com/anomalyco/rune/commit/834d403ecb1afe59c8ede55881e1de23bc844483) |
| Brand | [v3.0.2](https://github.com/projectious-work/brand/releases/tag/v3.0.2) (`b8b6b4e`) |


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/architecture/index.md
