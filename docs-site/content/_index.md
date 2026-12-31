---
title: rune-theme-projectious
eyebrow: Stable
tagline: The projectious.work brand as a theme for Rune, the native Rust UI toolkit. The latest version is v1.0.0.
cta:
  - label: Getting started
    href: /docs/getting-started/
  - label: Kitchen sink
    href: /kitchen-sink/
    variant: secondary
  - label: View on GitHub
    href: https://github.com/projectious-work/rune-theme-projectious
    variant: secondary
---

## What the theme provides

{{< cards >}}
  {{< card title="Brand tokens" subtitle="Colours, type, control sizes, radii, shadows and motion, taken from a pinned brand release." link="/docs/token-mapping/" icon="palette" >}}
  {{< card title="Three appearances" subtitle="Light, Navy Dark as the default dark, and Deep Dark as an explicit choice." link="/docs/appearances/" icon="moon" >}}
  {{< card title="No brand code in components" subtitle="Components stay neutral. The theme only supplies values." link="/docs/architecture/" icon="versions" >}}
{{< /cards >}}

Rune Kit components read their look from a set of semantic tokens called a
`Kit`. The theme fills that `Kit` with projectious.work values, so an
application gets the brand without hard-coding colours.

## What it looks like

{{< image src="/kitchen-sink-images/dashboard-light.webp" src-dark="/kitchen-sink-images/dashboard-navy.webp" alt="Dashboard with four figures, a line chart and a bar chart in the theme" width="2040" height="1350" caption="The [kitchen sink](/kitchen-sink.md) shows every standard component of Rune in this theme." >}}

The [roadmap](/roadmap.md) shows what is planned and in which order.
