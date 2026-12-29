# theme-foundation: changes from v5 to v6

**Rationale:** brand v4.2.0 has status text and accent text that can be read on every surface of the dark appearances.
v5 was approved before this release was considered and is not implemented on its own.

**Added requirements:** none.

**Changed requirements:** `TFN-004` (release) and `TFN-015` (another feature specification may give the distance inside
text fields).

**Retired requirements:** none.

**Files that differ from v5:** `CHANGES.md`, `SPEC.toml`, `fixtures/brand-values.toml`, `fixtures/contrast.toml`,
`interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and `summary.md`. New: `design/messages.png`,
`design/messages-before.png`, `design/link.png` and `design/link-before.png`, in place of `design/form.png` and
`design/form-before.png`.

**Values:** in Navy Dark and Deep Dark, with new contrast ratios, and for links also in Light:

- `c.success.fg` and `icon` are `#7ec89d`, `c.warning` `#eeab57`, `c.danger` `#fba0a0` and `c.info` `#93bfe4`, from
  `darkOnTint`.
- `c.text_accent` is `#fba37c`, from `--color-text-accent`. In Light the path changes, not the value.
- `roles.link` is new in the fixture, from `--color-text-link`: `#3a5a82` in Light, `#93bfe4` in the dark appearances.
  Until now it was unset, and links had `c.text_accent`. Two contrast pairs check it.
- The snapshot has the commit of v4.2.0 and the hashes of its `brand.yaml` and `tokens.json`. The fonts and licence
  texts are the same as in v4.1.0.
