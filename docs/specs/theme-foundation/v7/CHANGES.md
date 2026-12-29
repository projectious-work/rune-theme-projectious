# theme-foundation: changes from v6 to v7

**Rationale:** brand v4.3.0 has shadows for the dark appearances, a colour of its own for the edge of controls, a darker
track for a switch that is off, and the complete file of Plus Jakarta Sans.

**Added requirements:** none.

**Changed requirements:** `TFN-004` (release) and `TFN-032` (shadows depend on the appearance).

**Retired requirements:** none.

**Files that differ from v6:** `CHANGES.md`, `SPEC.toml`, `fixtures/brand-values.toml`, `fixtures/contrast.toml`,
`interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and `summary.md`. New: `design/menu.png`,
`design/menu-before.png`, `design/switch.png` and `design/switch-before.png`, in place of
`design/link.png`, `design/link-before.png`, `design/messages.png` and `design/messages-before.png`.

**Values:**

- The shadows have 40%, 50% and 60% black in Navy Dark and Deep Dark, from `elevation[...].dark`; until now they had
  the 6%, 8% and 12% of Light. Position and blur stay. In the fixture, each shadow now has a place for each appearance.
- In each shadow list the edge now comes before the drop, so that the stronger shadow does not darken the edge.
- `c.layer_04`, the track of a switch that is off, is `#546a82` in Light, slate 9, instead of `#7490b2`. Its contrast to
  the knob is 5.58:1 instead of 3.29:1. The dark appearances stay.
- `c.border_weak`, `c.border_strong` and `c.border_hover` come from the brand's `--border-strong` instead of steps of
  the scales. The values are the same.
- The snapshot has the commit of v4.3.0 and the hashes of its `brand.yaml`, `tokens.json`, Plus Jakarta Sans and the
  licence text of that font. The other fonts and licence texts are the same as in v4.2.0.

**Basis:** `rune-theme-architecture@v3` in place of v2, because the theme is separated from rune-kit-extended.
