# brand-values: acceptance journeys (feature, v4)

## B1 Draw something in the brand's look

1. An application depends on the theme without any Cargo feature. It reads `BrandValues::of(Appearance::NavyDark)` and
   gets distances, text styles and chart colours (`BVA-001`, `BVA-002`, `BVA-004`).
2. The fourth distance is 16, and the title style H5 has 17 units (`BVA-003`).
3. For another appearance only `levels`, `charts`, `scales` and `accent_text` differ (`BVA-003`).
4. The `Kit` of the application is the one it had before (`BVA-005`).

## B2 Use a component library

1. A library that depends on the theme fills its own token types from the values. The theme's dependency tree does not
   contain the library (`BVA-004`).
2. The documentation shows how to read the values, and names no option for a library (`BVA-011`).

## B3 Read it easily

1. Primary text on every level reaches 4.5:1 in every appearance (`BVA-007`).
2. With brand v3.0.2, secondary text on the floating surface in Navy Dark and on the dialog surface in both dark
   appearances does not. The coverage list has both cases with their ratios (`BVA-008`).
3. A brand release with a lighter secondary text is adopted: the test fails until the two entries are removed
   (`BVA-008`).
4. The coverage list names the origin of each group of values (`BVA-010`).

## B4 Keep the values current

1. The generator writes the constants of the fixture. If source and export of a value differ, or one is missing, it fails
   and writes nothing (`BVA-006`).
2. The brand's export lacks a step of a scale, or has another colour there than the source: the generator fails, names the
   path and writes nothing (`BVA-006`).

## B5 Look at it

1. The gallery's page "Brand" has a story with all values; it changes with the appearance (`BVA-009`).

## B6 Colour a heat map

1. An application reads `BrandValues::of(Appearance::NavyDark).scales.midnight` and gets twelve colours. The first is that of
   `scale.midnight.navy.1` in the brand's token export, the last that of `scale.midnight.navy.12` (`BVA-012`).
2. It takes the steps 3 to 8, `midnight[2..8]`, as the documentation says (`BVA-014`).
3. In Deep Dark the first five steps of Midnight differ from those of Navy Dark. Orange and Slate are the same in both
   (`BVA-012`).
4. It writes the values beside the map in step 12, which is readable on the page and on a card; so is step 11 (`BVA-013`).

## B7 Move to the new name

1. An application that names the type `values::ChartColours` moves from v0.2.0 to v0.3.0. The compiler says that the type does
   not exist and names the line. After the change to `ChartColors` it compiles (`BVA-001`).
2. An application that only reads `BrandValues::charts` compiles without a change (`BVA-001`).

## B8 Write in the accent colour

1. An application that wrote text in `c.text_accent` of the `Kit` reads `BrandValues::of(appearance).accent_text` in its place, and
   the text has its old colour (`BVA-015`).
2. The text has at least 4.5:1 on the page and on a card in every appearance (`BVA-015`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `BVA-001` | test | Comparison of the public interface with the catalog; B1, B7 |
| `BVA-002`, `BVA-003` | test | Comparison with the brand's token export; B1 |
| `BVA-004` | test | Dependency tree and build without features; B1, B2 |
| `BVA-005` | test | Comparison of the `Kit` with Rune's and the brand's values; B1 |
| `BVA-006` | test | Tests of the generator; B4 |
| `BVA-007`, `BVA-008`, `BVA-010` | test | Tests of contrast and coverage list; B3 |
| `BVA-009` | test, demonstration | The story is drawn in each appearance; B5 |
| `BVA-011`, `BVA-014` | inspection | Review of the documentation; B2, B6 |
| `BVA-012` | test | Comparison of each step with the brand's token export; B6 |
| `BVA-013` | test | Test of contrast; B6 |
| `BVA-015` | test, inspection | Comparison with the brand's token export, and test of contrast; review of the field's documentation; B8 |
