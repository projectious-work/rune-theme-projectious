---
status: proposed
date: 2026-12-29
---

# ADR-0004: The theme depends on Rune only

## Context

Until now the theme could turn on support for `rune-kit-extended` with a Cargo feature. It then filled that library's
token types itself. The owner decided on 2026-12-25 that the theme shall work alone, and on 2026-12-29 that the next
release is built without `rune-kit-extended`. That library gets a projectious theme of its own.

Options:

| Option | For | Against |
|---|---|---|
| Keep the optional feature | One line in an application's manifest | The two repositories must release together; the application must name the library by the same tag, or the values silently do not arrive |
| Feature stays, but takes any version of the library | Looser coupling | Cargo cannot express it for Git dependencies |
| **No dependency; public values** | Each repository releases alone; any library can use the values | The translation into token types lives in the library or the application |
| A third crate for the translation | Both sides stay clean | One more crate to release, for about 170 lines |

## Decision

The theme depends on `rune` and `rune-kit` and on no other component library, not even for tests, examples or the demo.
The brand's values for which Rune's `Kit` has no field are public in the module `values`, as plain numbers and colours.
Who draws other components reads them there. A library may depend on the theme; the theme never depends on it.

## Consequences

- A release of the theme needs no release of `rune-kit-extended`, and the other way round.
- An application that used the feature `extended` or `charts` must change its manifest, and take the projectious theme of
  `rune-kit-extended` or fill the token types itself.
- `values` becomes part of the public interface: renaming a field is a breaking change.
- The gallery shows Rune's standard components only.
- The old translation stays readable in commit `79c552a`, tag `spec/theme-foundation/v4`.

## Confirmation

The check `one-rune` in `scripts/check.sh` fails if the workspace contains `rune-kit-extended` (`RTA-046`).
