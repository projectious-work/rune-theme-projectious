# font-registration: overview (feature, v1)

Non-normative. Basis: `rune-theme-architecture@v3`. The open rest of RM-4.

## Goal

An application learns when a font of the brand could not be loaded, instead of silently showing another one (`RTP-020`).

## Scope and non-goals

In scope: one function that registers the three brand fonts and reports the missing ones.

- **No report for icons.** They are constants in the program (`icons@v1`). Nothing registers them, so none can be
  missing; `icons::by_name` gives `None` for an unknown name.
- No fonts of the application itself. It uses `AppSpec::fonts` or Rune's own functions for them.
- No message in the interface of the application. It decides what to do with the report.

## Success criteria

- An application without Rune's feature `woff2` can show or log the names of the three fonts at its start.
- With `register_fonts`, RM-4 is complete.

## Assumptions and dependencies

- Rune's public function `rune::text::add_static_font` registers a font for the whole process, returns the family names, and
  does nothing for a file that is already registered. That holds for the pinned revision `6e57ad7`, and the tests check it.

## Decisions and alternatives

1. **Register and report in one call.** A separate check beside `AppSpec::fonts` would read each font twice.
2. **An error value, not a list.** The compiler warns an application that ignores a `Result`.
3. **Rune registers, the theme only compares names.** The theme does not read font files itself.
4. **A wrong family name counts as missing.** Rune would accept such a file, but no text would use it.
5. **`FONTS` stays.** Applications that pass it to `AppSpec::fonts` need no change, but get no report. For an SVG file with text,
   Rune takes its default fonts from `AppSpec::fonts`.

## Risks

| Risk | Level | Response |
|---|---|---|
| An application passes `FONTS` to `AppSpec::fonts` and also registers them | low | It works, but Rune holds the fonts twice; the documentation shows only the new way |
| Another Rune revision changes how fonts are registered | low | The tests with the real fonts fail before the revision is adopted |

## Open points

None.

## Release and rollback

Planned for v0.2.0. Applications change nothing unless they want the report: then they call `register_fonts` and remove
`FONTS` from `AppSpec::fonts`. To take the change back, they pass `FONTS` again.
