# theme-foundation: acceptance journeys (feature, v9)

## F1 Use the theme in an application

1. In an empty Cargo project, name `rune` and `rune-kit` at the pinned revision and the theme crate by
   Git commit (`TFN-001`, `TFN-003`).
2. Call `ThemeOptions::new().kit_theme()` and apply it with Rune's `with_kit` (`TFN-002`, `TFN-006`,
   `TFN-010`). Apply it a second time to one panel only: elements outside the panel keep Rune's
   neutral values (`TFN-029`).
3. It compiles; `cargo tree` shows one `rune` and one `rune-kit` (`TFN-003`).
4. In a light and a dark environment, page, text, accent and radii have the values of the fixture
   (`TFN-011`, `TFN-014`).

## F2 Change the appearance

1. In a headless application with a list of 50 rows and a text field, focus the field and scroll the
   list (`TFN-016`).
2. With the choice `System`, switch the system from light to dark: the next frame is Navy Dark
   (`TFN-005`, `TFN-007`, `TFN-017`).
3. Replace the theme with
   `ThemeOptions::new().with_appearance(AppearanceChoice::DeepDark).kit_theme()`: the next frame is Deep Dark
   (`TFN-007`, `TFN-016`).
4. After each step the scroll position and the focused field are unchanged (`TFN-016`, `TFN-017`).
5. Switch the system to light: the application stays Deep Dark (`TFN-007`).
6. `color_scheme` returns `System`, `Light`, `Dark`, `Dark` for `AppearanceChoice::all()` in order
   (`TFN-008`, `TFN-009`).

## F3 Read it easily

1. Every contrast pair meets its minimum and has the recorded ratio (`TFN-019`).
2. With increased contrast requested, muted text and borders move towards the text colour as Rune
   defines (`TFN-012`).
3. Another system accent colour or text size changes no brand value (`TFN-013`).
4. Tab to a button and to a Rune `TextInput`: a ring 2 units wide, 2 units outside, is visible in all
   appearances (`TFN-015`, `TFN-019`).
5. Neutral buttons and text fields have an edge of at least 3:1, also with increased contrast; a checked
   checkbox is filled with the accent (`TFN-032`).
6. With `FONTS`, `FAMILIES` and Rune's feature `woff2`, titles and the labels of buttons of regular size and
   larger are in Plus Jakarta Sans, except muted ghost buttons. Running text is in Source Sans 3 and code in
   IBM Plex Mono. Without them the application works in its own fonts (`TFN-033`).

## F4 Keep brand values right

1. `cargo run -p xtask -- brand-tokens --check` prints `brand values: ok` and exits 0 (`TFN-004`, `TFN-021`,
   `TFN-023`).
2. Change a value in `brand.rs`, or delete the file: cause `stale`, status 1; running without options
   restores the file byte for byte (`TFN-022`, `TFN-023`).
3. Trigger every other `[[error]]`: message and status match, and `brand.rs` is unchanged (`TFN-024`,
   `TFN-028`).
4. Change a colour in `brand.yaml` that the fixture names and correct the hash: cause `mismatch` names both
   paths (`TFN-025`). Remove a token that the fixture names and correct the hash: cause `invalid-token`
   names its path. Remove a token it does not name instead: the generator succeeds (`TFN-025`).

## F5 See what is missing

1. The coverage test passes. Delete an entry: it fails and names the path (`TFN-018`).
2. The list has a deviation for `c.border_base` against page and surface, and for `c.text_contrast`
   against the accent fill in the dark appearances, each with its ratios (`TFN-020`).
3. Before version 1.0.0 the documentation site says that the theme is not complete, and it links to the coverage list
   (`TFN-027`).
4. A feature specification gives a field another value: it names the field and the entry that it replaces, and the tests
   expect the new value (`TFN-034`).
5. Set another version in one of the two packages: the test of the workspace fails (`TFN-001`).

## F6 Try the example

1. Run `consumer-minimal`. Each control changes the appearance and the title bar follows where the platform
   supports it; the text and scroll position stay (`TFN-026`, `TFN-009`, `TFN-016`).
2. Run `switch-cost`: it prints a median and a maximum time in milliseconds (`TFN-030`).
3. `compatibility.toml` names Rune `6e57ad7`, brand `v4.3.0` and Rust 1.99.1, tested on macOS and Linux (`TFN-031`).

## F7 Follow the brand release

1. In Navy Dark and Deep Dark, secondary text and quiet captions have the brand's new colour, `#acbac6`; in
   Light they are unchanged. Status text and accent text are lighter there too. Links have the brand's blue in
   every appearance (`TFN-014`).
2. Show Cyrillic letters in the running font and in the code font: both are drawn from the fonts that the
   theme supplies (`TFN-033`).
3. Change the width of the focus ring in `brand.yaml`, or give it the unit `em`, and correct the hash: the
   causes `mismatch` and `invalid-token` name it (`TFN-024`, `TFN-025`).
4. Open a menu in each appearance: in Navy Dark and Deep Dark its shadow has 50% black, in Light 8% (`TFN-032`).
   A switch that is off has a track of at least 3:1 against its knob (`TFN-019`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `TFN-001`, `TFN-002` | test, inspection | Tests of the workspace and of the public items |
| `TFN-003` | test | Build of a separate application; F1 |
| `TFN-004` | test | Comparison with the source record; F4 |
| `TFN-005` to `TFN-009` | test | Unit tests; F2 |
| `TFN-010` to `TFN-015` | test | Tests on the built `Kit` against the fixtures; F1, F3, F7 |
| `TFN-016`, `TFN-017`, `TFN-029` | test | Headless application; F1, F2 |
| `TFN-018` to `TFN-020` | test | Tests of the coverage list and of the contrast; F3, F5 |
| `TFN-021` to `TFN-025`, `TFN-028` | test | Tests of the generator, with one case for each cause; F4, F7 |
| `TFN-026`, `TFN-030` | test, demonstration | Headless run; F6 |
| `TFN-027` | inspection | Review of the documentation; F5 |
| `TFN-031` | test | Comparison with the catalog; F6 |
| `TFN-032` | test | Tests on the built `Kit`; F3 |
| `TFN-033` | test, demonstration | Comparison of the files with their hashes, and pictures of the kitchen sink; F3, F7 |
| `TFN-034` | inspection | Review of the other feature specifications |
