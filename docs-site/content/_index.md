---
title: rune-theme-projectious
eyebrow: Pre-release
tagline: The projectious.work brand as a theme for Rune, the native Rust UI toolkit. There is no crate to install yet; these pages describe the design and the plan.
cta:
  - label: Getting started
    href: /docs/getting-started/
  - label: View on GitHub
    href: https://github.com/projectious-work/rune-theme-projectious
    variant: secondary
---

## What the theme will provide

{{< cards >}}
  {{< card title="Brand tokens" subtitle="Colours, type, spacing, radii and motion, taken from a pinned brand release." link="/docs/token-mapping/" icon="palette" >}}
  {{< card title="Three appearances" subtitle="Light, Navy Dark as the default dark, and Deep Dark as an explicit choice." link="/docs/appearances/" icon="moon" >}}
  {{< card title="No brand code in components" subtitle="Components stay neutral. The theme only supplies values." link="/docs/architecture/" icon="versions" >}}
{{< /cards >}}

Rune Kit components read their look from a set of semantic tokens called a
`Kit`. The theme fills that `Kit` with projectious.work values, so an
application gets the brand without hard-coding colours.

The [roadmap](/roadmap.md) shows what is planned and in which order.
