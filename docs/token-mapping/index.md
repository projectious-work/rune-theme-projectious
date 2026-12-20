# Token mapping

> Where each group of brand values is expected to go in Rune's Kit.


{{< callout type="info" title="Proposal" >}}
The Kit fields below exist in Rune at revision `834d403`. The mapping itself is
a proposal and has not been implemented or tested.
{{< /callout >}}

| Brand values | Candidate Kit fields |
|---|---|
| Page | `c.page`, `c.bg_base` |
| Surfaces and elevation | `c.layer_01` to `c.layer_04`, `elevation` |
| Primary, secondary and muted text | `c.text_base`, `c.text_muted`, `c.text_faint` |
| Borders | `c.border_muted`, `c.border_base`, `c.border_strong` |
| Identity accent | `c.icon_accent` |
| Accent-solid | `c.bg_accent` |
| Success, warning, danger, info | `c.success`, `c.warning`, `c.danger`, `c.info` |
| Type styles | `ty` |
| Corner radii | `radius` |
| Control sizes and focus ring | `metrics.button`, `metrics.field`, `metrics.focus_ring` |
| Motion | `motion` |
| Tabler icons | `glyph` |
| Chart, grid and planning values | `extensions` |

## Rules

- Values come from a pinned brand release and will be generated, not typed by
  hand. The build will not download anything.
- Map by purpose, not by matching names.
- A value the brand does not define is a proposal until the owner approves it.

## Open points

**Radii.** The brand defines 3, 6, 9 and 13 units plus a full radius. The Kit
has five stops, `xs` to `xl`, and none for full.

**Motion.** The brand defines durations of 100, 200, 300 and 400 ms with easing
curves. The Kit uses springs for controls, overlays and disclosures, and
accepts duration-based curves only for hover and press. Springs can only
approximate the brand values.

**Warning on dark.** Brand v3.0.2 has two values: `#eda44a` for the warning
role, and `#e0a92a` where the syntax palette refers to `warning-dark`. The
brand repository needs to say which is intended.

**Chart colours.** The brand has no palette for data series. Status colours
must not be reused for ordinary series.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/token-mapping/index.md
