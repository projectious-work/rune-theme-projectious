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

## 2026-12-30 Conformance check on v0.3.0

The gallery came with pull request 61, its switches for the preferences of RM-5 with pull request 67.

**On the reference machine.** The owner measured commit `7a046bc` on a Mac (Apple silicon), in a window of 1183 x 783 points,
with "All looks side by side" on. The gallery of v0.3.0 differs from that commit only in its lock file. The time is that of the
first frame after the page changes:

| Page | Time | Page | Time |
|---|---|---|---|
| Buttons | 36 ms | Tables | 110 ms |
| Text fields | 39 ms | Diagrams | 400 ms |
| Cards | 47 ms | Images | 128 ms |
| Dashboard | 34 ms | Progress | 23 ms |
| Charts | 30 ms | | |

The limit is 500 ms. The page "Diagrams" is the nearest to it: with five looks it has 22,671 elements. The guided measurement
opens nine pages and the start page; the others were not measured. At rest, only the page "Progress" draws frames (29 per
second), as it should.

**Conformance.** Checked by the agent that prepares the releases, which wrote neither the contract nor the code, with the 57
tests of `demo/` on Linux.

| Requirements | Evidence |
|---|---|
| `GAL-001`, `GAL-009` | tests `every_family_has_one_example_and_leads_its_page`, `the_ledger_has_the_same_families` |
| `GAL-002`, `GAL-010` | test `every_example_names_its_states_in_every_look` |
| `GAL-005`, `GAL-006` | tests `nothing_in_the_comparison_blocks_the_page`, `a_dialog_stands_in_the_panel_of_each_look` |
| `GAL-007` | tests `the_sidebar_sets_each_preference`, `each_preference_reaches_every_look_that_has_it` |
| `GAL-008` | test `each_argument_changes_the_picture` |
| `GAL-003`, `GAL-004` | the author's review of the pictures; not repeated here |
| `GAL-011` | search of the sources: no connection. **In v0.3.0 not met on the Mac:** the app starts to record with each start, without anyone asking for a measurement. Pull request 74 corrects it after v0.3.0; test `demo/kitchen-sink/tests/writes.rs` |

### Follow-up

RM-6 is released with the next version, which has the correction. Before that, someone presses "Measure" in the app on a Mac: the
restart of an open window has been tried on Linux only.

## 2026-12-31 "Measure" on a Mac (`GAL-011`)

The owner pressed "Measure" on a Mac (Apple M2, macOS 27.3.1) with commit `c67cadb`, the code of v1.0.0-rc.2 and v1.0.0. The app
started again, went through nine pages by itself and wrote a report that begins with that restart. So `GAL-011` holds on
macOS too. The slowest page opened in 385 ms; the limit is 500 ms. At rest only the page "Progress" draws frames.

This closes the follow-up of 2026-12-30. RM-6 is released with v1.0.0.

## 2026-12-31 The wheel pickers stood still

**Causes, both in the kitchen sink.** The example `states--wheel-picker` gave its wheels no `on_edit`. Rune's wheel then takes
the scrolling but has nowhere to keep its position. Dragging had a second cause: `copying.rs` made every text of a page
selectable, and Rune gives a drag that starts on selectable text to the selection. Parts that set `claims_drag_axis` (wheels,
rows with swipe actions, sortable lists, tabs) now keep their texts as they are, so these texts cannot be selected in the kitchen sink.

**What stays, in Rune `6e57ad7`.** Browsers do not say when a movement on a trackpad ends. `WheelPicker` moves to the next row
only at that end, so in the browser a wheel can stop between two rows, also on a disabled one, and does not report the new value
through `on_change`. Seen in Chromium with small wheel steps. A mouse wheel with notches, dragging and the keyboard end on a row.
Rune has not been told; that needs the owner's consent.

## 2027-01-01 Wheels settle without the end of a movement

The kitchen sink works around the fault above: `Motion::settle` runs before each frame, and a wheel that has not moved for
0.2 seconds goes to the nearest row that can be chosen and hands on its value. It works on all systems, so on a Mac a wheel also
settles while the fingers rest on the trackpad. An application that uses these wheels in the browser needs the same.

**At the next Rune update.** Take `settle` out and run the test `a_wheel_left_between_two_rows_settles`. If it passes, leave it out.

## 2027-01-01 Wheels roll on after a flick

The owner asked for wheels that roll like those on an iPhone. Rune `6e57ad7` has `momentum_poll(true)`, but its spring brings every
flick to a stop after about half a second, and its strength cannot be set. So `stories/states/wheels.rs` takes over when a drag ends with
some speed: it computes where friction would stop the wheel, moves that place onto the nearest row, and turns the wheel there.
The two constants `DRAG` and `BRAKE` set how long it rolls. Everything else stays with Rune's spring.

This is code of the kitchen sink, not of the theme. Another application gets it only by taking over that file, or when Rune
makes its friction adjustable. Rune has not been asked; that needs the owner's consent.
