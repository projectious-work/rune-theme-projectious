# RM-6: theme gallery

Roadmap item RM-6, specification `theme-gallery@v1`. Intended reader: whoever changes the gallery or updates Rune.

## 2026-12-29 A debug check of Rune stops the demo

**What happens.** In debug builds Rune `6e57ad7` compares two of its records before it draws, in
`crates/rune-runtime-paint/src/runtime/paint/keep_scan.rs`, function `finish_clean_span_fast`. Sometimes they differ after a
change of the page, and the application stops: "clean span own mismatch" (line 526) or "clean span prev.own mismatch"
(line 529). The comparison is compiled with `debug_assertions` only; a release build does not have it.

**It is not caused by the theme or by the gallery.** Seen on 2026-12-29 on Linux, headless, in a window of 1280 x 820 points
at scale 2:

| Code | Look | Pages opened one after another | Result |
|---|---|---|---|
| With the gallery | theme | the third part of the test `switching_stories_keeps_running`; stops at `page-selects` | line 526 |
| `main` at `630868d`, without the gallery | Rune's neutral theme | the 19 pages below | line 529 |
| `main` at `630868d`, without the gallery | theme | 33 random orders of 25 pages | no stop |
| `main` at `630868d`, without the gallery | Rune's neutral theme | 33 random orders of 25 pages | the one stop above |

The order that stopped on `main`: `rune-diff--localized`, `ui-select--disabled`, `components-progress--indeterminate`,
`page-markdown`, `ui-radio--controlled`, `page-svg`, `page-numbers`, `page-menus`, `page-scrolling`, `page-brand`,
`page-brand`, `page-tables`, `page-text-fields`, `rune-icon--catalog`, `rune-keybind--keep-case`,
`ui-field--text-input-example`, `page-dialogs`, `rune-file-icon--catalog`, `rune-markdown--mermaid-plan-zoomed`.

It depends on the whole order. The first one could be reduced to eleven pages; without any one of them the demo did
not stop. An older comment in the demo's tests already mentions such a stop.

**What we do.** `demo/Cargo.toml` turns `debug-assertions` off for the package `rune-runtime-paint` only. All other checks of Rune
and of the demo stay on, and the test that changes pages runs as before: it found a real fault in Rune `24916ef`, an index
out of bounds, which stops release builds too.

**What we do not know.** Whether a wrong record can leave an old picture on the screen in a release build. None was seen.

**At the next Rune update.** Remove the setting and run the demo's tests. Rune has not been told; that needs the owner's consent.
