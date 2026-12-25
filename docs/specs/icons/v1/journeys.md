# icons: acceptance journeys (feature, v1)

## C1 Use an icon in an application

1. Draw `icons::CHART_CANDLE` at 16 points in the text colour of each appearance: the drawing is visible and has that
   colour (`ICO-001`, `ICO-002`).
2. `icons::all` has 138 entries with different names; `by_name` finds each and gives `None` for `no-such-icon`
   (`ICO-004`).
3. `CARET_DOWN_FILLED` is a filled triangle (`ICO-003`).

## C2 See the brand's icons in controls

1. In each appearance, show a checked checkbox, a search field, a select and a folding section: their signs are those of
   `glyph` (`ICO-010`).
2. The coverage list has no deviation for `glyph.*` (`ICO-011`).

## C3 Adopt another Tabler release

1. Change one byte of a copied file: the generator fails, names the file and leaves `src/icons.rs` as it was
   (`ICO-005`, `ICO-006`).
2. Change `src/icons.rs` by hand: the check fails and names the command (`ICO-005`).
3. Add a `<script>` element to a file and its new hash to `brand/source.toml`: the generator refuses it (`ICO-006`).
4. Build the crate with `brand/icons` moved away: it compiles (`ICO-008`). The licence is beside the icons (`ICO-007`).
