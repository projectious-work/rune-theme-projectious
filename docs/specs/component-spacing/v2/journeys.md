# component-spacing: acceptance journeys (feature, v2)

## S1 Fill in a form

1. Open the form of the gallery: text starts 12 units from the edge of a text field and of a text area (`SPA-001`).
2. The label of a checkbox stands 8 units from its box (`SPA-001`).
3. Set the text size to 200 %: labels and fields show their whole text, and paddings and gaps stay
   (`SPA-001`, `SPA-002`).
4. In another appearance and with increased contrast the distances are the same (`SPA-001`).

## S2 Read a message and a menu

1. A message has 8 units above and below its text, and 8 between icon and text (`SPA-001`).
2. A compact menu has 4 units around its entries and around a separator, like a standard one (`SPA-001`).
3. An application sets another padding on one menu: that menu has it, all others keep the theme's (`SPA-004`).

## S3 Keep the record

1. Each group has its rule in the coverage list, and one deviation names the fixed distances (`SPA-005`, `SPA-006`).
2. A brand release changes a step: after the generator has run, the components follow without another change (`SPA-003`).
3. Add a field with a distance to the list of known ones that Rune does not have, or remove one: the test names it
   (`SPA-007`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SPA-001`, `SPA-002` | test | Comparison of each group with the catalog and with Rune's values; S1, S2 |
| `SPA-003` | test | Scan of the mapping for numbers, and comparison with `SPACING`; S3 |
| `SPA-004` | test | A menu with a padding of its own; S2 |
| `SPA-005`, `SPA-006` | test | Comparison of the coverage list with the catalog; S3 |
| `SPA-007` | test | Comparison with the field names in the `Debug` output of the groups; S3 |
