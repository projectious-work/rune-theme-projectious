# rune-theme-architecture: acceptance journeys (architecture, v4)

## A1 The gate protects brand values

1. Run `scripts/check.sh` on a clean checkout with dependencies present and no network: exit 0
   (`RTA-026`, `RTA-027`).
2. Change one colour in `brand.rs`: the check `brand-values` fails and names the file (`RTA-009`).
3. Restore it and change one byte of `brand/tokens.json`: `brand-values` fails, and `brand.rs` is unchanged
   (`RTA-028`).
4. Replace a colour in the snapshot with text that is not a colour and correct the recorded SHA-256:
   the generator fails and writes nothing (`RTA-029`).

## A2 The gate protects the structure

1. Let `brand` use `mapping`: the module test fails (`RTA-011`).
2. Write a brand colour literal in `mapping`: the literal test fails (`RTA-012`).
3. Assign a `Kit` field in `theme`: the assignment test fails (`RTA-013`).
4. Use `std::fs` in `src/` of the theme crate: the source scan fails (`RTA-030`).
5. Remove one entry from the coverage list: the coverage test fails and names the field (`RTA-020`,
   `RTA-021`). Remove a family from the component ledger: its test fails (`RTA-043`).
6. Give an adapter a pointer handler: review rejects it (`RTA-041`).
7. Add `rune-kit-extended` as a dependency for the tests or for the demo: the check `one-rune` fails and names the
   package (`RTA-046`).

## A3 A consumer uses the crate

1. Create an application that names the same Rune hash and depends on the theme crate (`RTA-004`,
   `RTA-006`). Apply its `KitTheme` to the window and a second one to a sidebar; read the resolved
   `Kit` for an environment directly (`RTA-016`).
2. It compiles, and `cargo tree` shows one `rune` and one `rune-kit` (`RTA-004`).
3. No component library and no `xtask` are in the tree (`RTA-010`, `RTA-046`).
4. The build runs no build script of this repository (`RTA-009`).
5. The application reads the brand's spacing and chart colours for its appearance. No Cargo feature is on, and its
   `Kit` stays as it was (`RTA-047`).

## A4 An appearance changes

1. The application holds the choice and the `KitTheme` (`RTA-017`).
2. It replaces the `KitTheme` after a new choice and sets the window's colour scheme. Scroll position
   and entered text are unchanged (`RTA-016`, `RTA-018`).
3. With an explicit choice, a change of the system setting changes nothing (`RTA-035`).
   No value of the previous appearance remains (`RTA-042`).
4. With the choice of motion left to the system, turn on "reduce motion" while the application runs: the next frame uses it
   (`RTA-034`).
5. In Light, code and terminal panels are dark until the application chooses the light variant
   (`RTA-033`).

## A5 A maintainer adopts a new brand release

1. Replace the snapshot, update `brand/source.toml`, and compare each supplement value with its source
   in the new release (`RTA-007`, `RTA-028`, `RTA-032`).
2. Run the generator. Only `brand.rs` changes. If `brand.yaml` and the token export disagree, it
   fails and names the value (`RTA-008`, `RTA-029`, `RTA-040`).
3. Update `compatibility.toml`; the check fails until it matches (`RTA-044`).
4. The contrast tests pass, or name the pair that is now too weak (`RTA-022`).
5. Before a release, `switch-cost` is measured (`RTA-045`), the checks of the gallery pass (`RTA-048`), the dependency check passes (`RTA-038`), the gate passes on macOS and Linux, and the owner approves the coverage
   list (`RTA-031`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RTA-001`, `RTA-006`, `RTA-007`, `RTA-019`, `RTA-032`, `RTA-036`, `RTA-037`, `RTA-039`, `RTA-041` | inspection | Pull-request review; A2, A3, A5 |
| `RTA-002`, `RTA-003`, `RTA-025` | analysis | Compiler and lints in the check `lint`; A1 |
| `RTA-004`, `RTA-005`, `RTA-010`, `RTA-046` | test | Check `one-rune`; A2, A3 |
| `RTA-008`, `RTA-009`, `RTA-028`, `RTA-029`, `RTA-040` | test | Check `brand-values` and tests of the generator; A1, A5 |
| `RTA-011` to `RTA-014`, `RTA-030` | test | Scan of the source; A2 |
| `RTA-016` to `RTA-018`, `RTA-023`, `RTA-024`, `RTA-035`, `RTA-042` | test | Tests of the theme and of a running application; A3, A4 |
| `RTA-020` to `RTA-022`, `RTA-043` | test | Tests of the coverage list, the contrast and the ledger; A2, A5 |
| `RTA-026`, `RTA-027` | test | `scripts/check.sh` without a network; A1 |
| `RTA-031`, `RTA-038`, `RTA-045` | inspection | Release evidence; A5 |
| `RTA-033`, `RTA-034` | test | Tests of their features (RM-3, RM-5); A4 |
| `RTA-044` | test | Check `compatibility`; A5 |
| `RTA-047` | test | Tests of `values`; A3 |
| `RTA-048` | test | Release check `gallery`; A5 |
