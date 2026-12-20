# rune-theme-architecture: acceptance journeys (architecture, v1)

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

## A3 A consumer uses the crate

1. Create an application that names the same Rune hash and depends on the theme crate (`RTA-004`,
   `RTA-006`). Apply its `KitTheme` to the window and a second one to a sidebar; read the resolved
   `Kit` for an environment directly (`RTA-016`).
2. It compiles, and `cargo tree` shows one `rune` and one `rune-kit` (`RTA-004`).
3. `rune-kit-extended` and `xtask` are not in the tree (`RTA-010`, `RTA-015`).
4. The build runs no build script of this repository (`RTA-009`).

## A4 An appearance changes

1. The application holds the choice and the `KitTheme` (`RTA-017`).
2. It replaces the `KitTheme` after a new choice and sets the window's colour scheme. Scroll position
   and entered text are unchanged (`RTA-016`, `RTA-018`).
3. With an explicit choice, a change of the system setting changes nothing (`RTA-035`).
   With feature `extended`, no Extended value of the previous appearance remains (`RTA-042`).
4. In Light, code and terminal panels are dark until the application chooses the light variant
   (`RTA-033`).

## A5 A maintainer adopts a new brand release

1. Replace the snapshot, update `brand/source.toml`, and compare each supplement value with its source
   in the new release (`RTA-007`, `RTA-028`, `RTA-032`).
2. Run the generator. Only `brand.rs` changes. If `brand.yaml` and the token export disagree, it
   fails and names the value (`RTA-008`, `RTA-029`, `RTA-040`).
3. Update `compatibility.toml`; the check fails until it matches (`RTA-044`).
4. The contrast tests pass, or name the pair that is now too weak (`RTA-022`).
5. Before a release, `switch-cost` is measured (`RTA-045`), the dependency check passes (`RTA-038`), the gate passes on macOS, Linux and Windows, and the owner approves the coverage
   list (`RTA-031`).
