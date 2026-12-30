# accessibility-preferences: acceptance journeys (feature, v2)

## P1 See more clearly

1. A person turns on high contrast in Light: text and edges are black, hints nearly black, and the focus ring is 3 units
   wide (`PRE-005`, `PRE-006`, `PRE-007`).
2. They change to Navy Dark and Deep Dark: text and edges are white. Every pair reaches its minimum (`PRE-009`).
3. They set the choice to follow the system. The system asks for more contrast: the look is the same as in step 1
   (`PRE-005`). They refuse it with "off": the usual colours return (`PRE-008`).
4. The size of controls and all distances stay the same (`PRE-007`).

## P2 Read more easily

1. The person sets the text to 200 %: buttons, fields and lists grow, and labels are whole (`PRE-010`, `PRE-014`).
2. With "follow the system", a system scale of 1.1 gives 112.5 %, 0.8 gives 100 %, and 3 gives 200 %
   (`PRE-010`, `PRE-011`).
3. Loose spacing puts letters and lines further apart, also at 200 % (`PRE-013`, `PRE-014`).
4. An application sets a text scale of 1.3 on its `KitTheme`: that scale holds (`PRE-012`).
5. Links have a line under them, with the preference and with high contrast (`PRE-015`).

## P3 Less movement and transparency

1. The person turns on less motion: a switch jumps to its new place. With "off" it moves, although the system asks for less
   (`PRE-016`).
2. While the preference is unset, a setting that the application has given Rune stays (`PRE-016`).
3. The person turns on less transparency: the backdrop of a dialog is almost opaque (`PRE-017`).
4. The system asks for less transparency while the application runs: the next frame has that backdrop
   (`PRE-018`).

## P4 Offer the preferences in an application

1. An application keeps a `WindowTheme` and shows its view in it (`PRE-001`, `PRE-019`).
2. A person changes a preference: list and focused field keep their place (`PRE-020`).
3. Without preferences the application looks as before (`PRE-002`, `PRE-004`).
4. Two preferences together give the effect of both, in every appearance (`PRE-003`).

## P5 Keep the values current

1. The generator writes the constants. With a colour removed, misspelled or added twice, it names the entry and writes
   nothing (`PRE-021`, `PRE-022`).
2. The coverage list names the deviations (`PRE-023`), and the documentation explains them (`PRE-024`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PRE-001`, `PRE-002` | test | Comparison of the public interface with the catalog, and of the defaults; P4 |
| `PRE-003`, `PRE-004` | test | All combinations in every appearance, compared with the `Kit` without the feature; P4 |
| `PRE-005` to `PRE-009` | test | Comparison of the `Kit` with the fixtures, for preference and system; P1 |
| `PRE-010` to `PRE-013`, `PRE-015` | test | Comparison with Rune's own scaling, limits of the text scale, text styles, underline; P2 |
| `PRE-014` | test, inspection | Measured height of controls in the headless runtime; review of the gallery at 200 %; P2 |
| `PRE-016` to `PRE-020` | test | Headless runtime with changing system settings; P3, P4 |
| `PRE-021`, `PRE-022` | test, inspection | Tests of the generator with changed files; comparison of the lines with the style sheet of the release, which is not in the repository; P5 |
| `PRE-023` | test | Comparison of the coverage list with the catalog; P5 |
| `PRE-024` | inspection | Review of the documentation; P5 |
