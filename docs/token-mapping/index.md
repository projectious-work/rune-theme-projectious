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
| Strong focus ring | `c.border_focus`, `metrics.focus_ring`, `metrics.field` |
| Success, warning, danger, info | `c.success`, `c.warning`, `c.danger`, `c.info` |
| Type styles | `ty` |
| Corner radii | `radius` |
| Control sizes | `metrics.button`, `metrics.icon_button`, `metrics.field` |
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

**Field edges.** The brand's border colour reaches about 1.5:1 to 1.7:1 against
page and surface. The edge of a field needs 3:1.

**Text on the accent in dark appearances.** Rune uses one text colour on the
accent and on pale contrast buttons, so it cannot suit both.

**Warning on dark.** Brand v3.0.2 has two values. The theme plans to use
`#eda44a`, which the brand defines for the warning role. `#e0a92a` belongs to
the code colours.

**Chart colours.** The brand has no palette for data series. Status colours
must not be reused for ordinary series.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/token-mapping/index.md
