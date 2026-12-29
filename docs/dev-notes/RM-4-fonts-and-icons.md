# RM-4 Brand fonts and icons

Intended reader: whoever changes the fonts or icons of the theme, or adopts another Rune revision.

## 2026-12-29 Report of missing fonts, and state of RM-4

- **Scope and status:** this change is the last open part of RM-4. The fonts came with `theme-foundation` (since v2, now v8), the
  138 Tabler icons with `icons@v1` (pull request 28); both are in v0.1.0. `font-registration@v1` adds the report that
  `RTP-020` asks for. It is planned for v0.2.0.
- **Behavior:** `register_fonts` gives the three files to `rune::text::add_static_font`, which works for the whole process
  and without a window. A font counts as registered if Rune returns the family name that the theme uses. The result names the
  missing fonts. The theme prints nothing.
- **How `RTP-020` is met:** *safe to repeat* - Rune recognizes a file that it has and keeps its `font_epoch`, so no text is
  laid out again; the files are decoded again, which costs time but no memory. *Icons* - they are constants in the
  program and are never registered, so none can be missing.
- **Decisions:** an error value instead of a list, because the compiler warns if it is ignored. No check of the files
  by the theme itself: Rune's answer is what counts. `FONTS` stays public and works in `AppSpec::fonts` as before.
- **Boundaries:** an application that passes `FONTS` to `AppSpec::fonts` and also calls `register_fonts` has the fonts in
  memory twice. For text in SVG files, Rune takes its default fonts from `AppSpec::fonts` only. The kitchen sink still
  uses `AppSpec::fonts`.
- **Tests:** `tests/fonts.rs` registers the real files with Rune's feature `woff2`, which is now on for tests, and checks
  the family names; this closes the gap that the note of RM-1 names (2026-12-24, second check). `tests/consumer.rs` runs an
  application without the feature. Unit tests cover damaged and exchanged files.
- **Traceability:** FRG-001 `tests/acceptance_consumer.rs`; FRG-002, FRG-004, FRG-005 and FRG-010 `tests/fonts.rs`; FRG-003 and
  FRG-007 `src/fonts.rs`; FRG-006 and FRG-008 `tests/consumer.rs`; FRG-009 `tests/source_scan.rs`.
- **Deviation from the cycle:** one agent wrote specification, code and tests, so the information barrier of `SDD-034` was
  not kept.
- **Security, migration:** no new input, dependency or connection. Applications need no change.
- **Documentation:** *Getting started* shows the call. **Follow-up:** none.
