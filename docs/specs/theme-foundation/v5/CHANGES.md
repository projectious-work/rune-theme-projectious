# theme-foundation: changes from v4 to v5

**Rationale:** brand v4.1.0 has a readable secondary text in the dark appearances, the unmodified font files that the
reserved names Source and Plex require, correct licence texts, and the focus ring as data (`RTA-040`).

**Added requirements:** none.

**Changed requirements:** `TFN-004` (release), `TFN-015` (the focus ring's numbers come from the brand's data) and
`TFN-031` (without the key `extended`, because the theme is separated from rune-kit-extended).
`requirements.md` also has the section `Quality`, which states no new requirement.

**Retired requirements:** none.

**Files that differ from v4:** `SPEC.toml`, `fixtures/brand-values.toml`, `fixtures/contrast.toml`, `interfaces.toml`,
`journeys.md`, `overview.md` and `requirements.md`. New: `summary.md`, `design/form.png`, `design/form-before.png`.

**Values:**

- `c.text_muted`, `c.text_weak`, `c.icon_muted`, `c.std_icon`, `c.text_faint`, `c.icon_faint` and `c.icon_weaker` are
  `#acbac6` in Navy Dark and Deep Dark, with new contrast ratios. Behind `TFN-014` and `TFN-019`.
- `c.border_focus` keeps its colours and has the paths `focusRing`.
- The first name in `FAMILIES` is `SourceSans3VF`.
- The snapshot has the commit and hashes of v4.1.0. The supplement holds only the three control heights, and the
  generator knows the format `length`.
