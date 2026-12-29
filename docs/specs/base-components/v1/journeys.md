# base-components: acceptance journeys (feature, v1)

## B1 Read code in a light application

1. In Light, open the code page of the gallery: source text and terminal output stand on dark panels in the brand's
   colours, and the column of line numbers has the colour of its panel (`BCO-003`, `BCO-004`, `BCO-006`, `BCO-007`).
2. Change to Navy Dark and Deep Dark: the panels look the same (`BCO-004`).
3. Choose the light tone: panel and colours are the brand's light ones (`BCO-003`, `BCO-006`).
4. Ask for increased contrast: line numbers and lines are stronger, the colours of the source text stay (`BCO-005`, `BCO-006`).
5. Text of every kind, and every terminal colour but black and bright black, is readable (`BCO-011`).

## B2 Read an accent badge

1. In Navy Dark and Deep Dark, an accent badge has near-black text on bright orange, with at least 4.5:1
   (`BCO-001`, `BCO-002`).
2. Light and the submit buttons of all appearances look as before (`BCO-001`, `BCO-002`).

## B3 Use the colours in an application

1. Apply `panel_theme` around a difference view and give it `syntax_theme`: the example of the documentation compiles
   (`BCO-005`, `BCO-017`).
2. Without the feature `terminal`, the crate builds and has no `ansi_palette`; with it, a log view takes the palette
   (`BCO-007`, `BCO-016`).

## B4 See what is styled

1. Open `docs/component-ledger.toml`: each family of Rune's components has a state, the values it reads and its examples
   (`BCO-012`, `BCO-013`, `BCO-014`).
2. Remove a component from the list: the test names it (`BCO-012`).

## B5 Keep the record

1. A brand release changes a code colour: after the generator has run, panels follow without another change. A
   missing or different value stops the generator (`BCO-010`).
2. The coverage list names the source of each code colour and the four deviations (`BCO-015`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BCO-001`, `BCO-002` | test | Comparison of each `Kit` with the fixtures; B2 |
| `BCO-003`, `BCO-004`, `BCO-005` | test | Comparison of panel and normal `Kit` over all choices, tones and environments; B1 |
| `BCO-006`, `BCO-007`, `BCO-011` | test | Comparison of both colour sets with the fixtures, and contrast computed from them; B1 |
| `BCO-007`, `BCO-008` | test | Build without features, and comparison of the public items with the catalog; B3 |
| `BCO-010` | test | Generator run with a wrong value for each kind of entry; B5 |
| `BCO-012`, `BCO-013`, `BCO-014` | test | Comparison of the list with Rune's source, the gallery and the coverage list; B4 |
| `BCO-015`, `BCO-016` | test | Comparison of both files with the catalog; B5 |
| `BCO-017` | inspection | The pages, and the compiled example in the documentation of `panel_theme`; B3 |
