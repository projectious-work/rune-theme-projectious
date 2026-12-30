# Architecture

> What the theme owns, and how it relates to Rune, other component libraries and the brand.


The theme supplies values. It does not define components, and no component
depends on it.

{{< mermaid >}}
flowchart TD
  APP[Application] --> TH[rune-theme-projectious]
  APP -.-> LIB[another component library]
  TH --> KIT[rune-kit]
  LIB --> KIT
  LIB -. may read values .-> TH
  BRAND[(brand release)] -. generates values .-> TH
{{< /mermaid >}}

Solid arrows mean "depends on". The theme depends on Rune only. A library with
components of its own, such as
[rune-kit-extended](https://github.com/projectious-work/rune-kit-extended), can
read the brand's values from the module `values` and fill its own token types.

## Types, values and defaults

| Part | Example | Owner |
|---|---|---|
| Token type | A chart needs a grid-line colour | The component's library |
| Default value | Use the Kit's weak border colour | The component's library |
| Brand value | Use this projectious.work colour | This theme |
| Which brand value a library's token gets | Series 1 of a chart is `charts.series[0]` | The component's library, or the application |

Because every token type has a default, the components of a library also work
without this theme.

Rune Kit already has the mechanism. A library implements the `KitExt` trait on
its token type and derives defaults from any `Kit`. Whoever knows both
sides attaches other values with `Kit::with_ext` or `KitTheme::with_ext`. No
separate token crate is needed.

## One Rune revision

Every crate in an application must name the **same Rune revision**. Cargo treats
two revisions as different crates, and their `Kit` types would not be compatible.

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
| Rune | [`6e57ad7`](https://github.com/anomalyco/rune/commit/6e57ad774e94b3409cd24ba138678b43e7e9ff5a) |
| Brand | [v4.3.0](https://github.com/projectious-work/brand/releases/tag/v4.3.0) (`31e63c7`) |


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/architecture/index.md
