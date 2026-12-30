# RM-5: accessibility preferences

Roadmap item: RM-5. Specification: `accessibility-preferences@v1` and `component-spacing@v2` (`74c2633`). Intended reader:
maintainers of the theme and the brand owner.

## 2026-12-30 Implementation for v0.3.0

### What it does

An application gives the theme a user's `Preferences`: high contrast, text size, looser text, underlined links, less motion
and less transparency. Where the user has set nothing, contrast, text size and transparency follow the system. `WindowTheme`
applies all of them to a window. The colours, sizes and distances are those of the brand's style sheet.

### Decisions

- **A window needs its own type.** A `Kit` holds neither Rune's setting for motion nor what the system says about
  transparency, so `WindowTheme::show` sets the first and reads the second at each build. It keeps two finished themes, so
  that Rune can keep what it has built.
- **The brand's colours after Rune's rule.** `Kit::increased_contrast` tells Rune's components to use their stronger
  variants; `mapping::high_contrast` then replaces the colours that Rune derives.
- **The text size comes last,** because Rune scales the measures that are set at that moment.
- **Panels follow the preferences too.** They pass through the same function as every other `Kit`, and take their surface
  and text after the contrast, because `base-components@v1` fixes these.
- **The values are entries of `brand/supplement.toml`.** They stand only in the brand's style sheet, not in `brand.yaml`,
  so compare them by hand at each brand release.
- **The system's text size is rounded to the brand's steps.** An application that wants the exact factor calls
  `KitTheme::with_text_scale`.

### Deviations

New in `docs/token-coverage.toml`: loose text spacing, reduced motion, text size and underlined links, each with what
Rune cannot do.

### Conformance

Checked by the author of the specification and the code. On commit ae9d461 a Claude agent that wrote
neither of them checked the code against `accessibility-preferences@v1` and `component-spacing@v2`: it conforms. It compared
all 31 entries of the supplement with the style sheet of brand v4.3.0, and found small mistakes in the documentation and in
comments of the tests, which are corrected.

| Requirements | Evidence |
|---|---|
| `PRE-001` | `tests/acceptance_consumer.rs` |
| `PRE-002`, `PRE-004` to `PRE-013`, `PRE-015` | `tests/acceptance/preferences.rs` |
| `PRE-003` | `tests/acceptance/preferences.rs`, for panels `tests/panels.rs` |
| `PRE-014`, `PRE-016`, `PRE-019`, `PRE-020` | `tests/preferences.rs` |
| `PRE-017`, `PRE-018` | `tests/acceptance/preferences.rs`, `tests/preferences.rs` |
| `PRE-021`, `PRE-022` | `xtask/tests/acceptance_workspace.rs`, unit tests of `xtask/src/brand_tokens/supplement.rs` |
| `PRE-023` | `tests/coverage.rs`, `tests/acceptance/coverage.rs` |
| `PRE-024` | `docs-site/content/docs/` (appearances, getting-started, token-mapping), and the compiled examples of `Preferences` and `WindowTheme` |

### Consequences

- **Compatibility:** text now follows the system's text size, up to 200 %. An application with fixed sizes checks its
  layouts or sets `text_size` to `TextSize::Normal`. When the system asks for more contrast, colours differ from v0.2.0.
- **Security, migration, operation:** none; the crate does not save the preferences.

### Follow-up

None. RM-6 added switches for the preferences to the gallery (pull request 67).
