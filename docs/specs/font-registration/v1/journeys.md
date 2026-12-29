# font-registration: acceptance journeys (feature, v1)

## N1 Start with the brand's fonts

1. An application turns on Rune's feature `woff2`, calls `register_fonts` in `main` and starts with `FAMILIES` and without
   `AppSpec::fonts`. The call returns `Ok` (`FRG-001`, `FRG-002`).
2. Running text appears in Source Sans 3, code in IBM Plex Mono, and titles in Plus Jakarta Sans (`FRG-005`).
3. The application calls `register_fonts` a second time: the result is `Ok` again, and Rune does not lay out its text anew
   (`FRG-004`).

## N2 Forget the feature

1. An application does not turn on `woff2` and calls `register_fonts`. It gets an error with the three names in
   the order Plus Jakarta Sans, Source Sans 3, IBM Plex Mono (`FRG-006`, `FRG-007`).
2. It prints the error: the text is that of `[message]` (`FRG-008`). If it does not, the theme prints nothing (`FRG-009`).
3. The application continues and shows its text in another font (`FRG-006`).

## N3 A damaged file

1. The second of three files is damaged: the result names only Source Sans 3, and the other two are registered
   (`FRG-003`, `FRG-007`).
2. A file has a family name other than the expected one: its font is reported (`FRG-003`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `FRG-001` | test | Comparison of the public interface with the catalog; N1 |
| `FRG-002`, `FRG-004`, `FRG-005` | test | Test with Rune's feature `woff2`; N1 |
| `FRG-003`, `FRG-007` | test | Unit test with damaged and exchanged files; N3 |
| `FRG-006`, `FRG-008` | test | An application without the feature, which prints the report; N2 |
| `FRG-009` | test | Scan of the source for output; N2 |
| `FRG-010` | test, inspection | The page names the facts, and a person reviews it |
