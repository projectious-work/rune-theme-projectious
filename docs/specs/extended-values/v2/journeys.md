# extended-values: acceptance journeys (feature, v2)

## X1 Add the theme to an application with a chart

1. An application depends on `rune-kit-extended` by the tag, with `charts-core`, and on the theme with `extended`. It
   compiles; its tree has one `rune`, one `rune-kit` and one `rune-kit-extended` (`EXV-001`, `EXV-002`).
2. Without the feature, the theme brings no `rune-kit-extended` (`EXV-001`).
3. The title of a chart is in Plus Jakarta Sans at 17 units, the brand's H5 (`EXV-005`).
4. `compatibility.toml` names the commit, and the documentation the tag (`EXV-003`, `EXV-004`).

## X2 Change the appearance

1. In each appearance and environment, `Design` has the brand's values and the `Kit` is otherwise the same as without
   the feature (`EXV-005`, `EXV-006`, `EXV-008`).
2. With increased contrast, edges in shadows are stronger and the surfaces stay (`EXV-007`).

## X3 Read it easily

1. Every pair of the fixture reaches its minimum, also secondary text on a tooltip and in a dialog in Navy Dark
   (`EXV-010`).
2. The coverage list names where the values come from and the known deviations (`EXV-011`).

## X4 Keep the values current

1. The generator writes the constants of the fixture, and fails if source and export differ (`EXV-009`).

## X5 Look at it

1. The kitchen sink has pages for `rune-kit-extended` that show every story in Light, Navy Dark and Deep Dark
   (`EXV-012`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `EXV-001`, `EXV-002` | test | Dependency trees with and without the feature; X1 |
| `EXV-003` | test | Comparison with the catalog; X1 |
| `EXV-004` | inspection | Review of the documentation; X1 |
| `EXV-005` to `EXV-008` | test | Tests on the built `Kit` against the fixtures; X2 |
| `EXV-009` | test | Tests of the generator; X4 |
| `EXV-010`, `EXV-011` | test | Tests of the contrast and of the coverage list; X3 |
| `EXV-012` | test, demonstration | Every page is drawn in each appearance; X5 |
