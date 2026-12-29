# brand-values: overview (feature, v1)

Non-normative. Basis: `rune-theme-architecture@v3`. Part of RM-7.

## Goal

An application or library that draws its own components can look like projectious.work, down to spacing and chart
colours, without typing in a brand value.

## Scope and non-goals

In scope: the brand's nine distances, eleven text styles, four page widths, four durations and two curves, the surfaces and
light edges of four levels of depth, and the chart colours of `chart-colours@v3`.

- No mapping to the token types of any component library.
- No purposes for distances, such as "inside a card": the brand names steps and gives examples, but no fixed purposes.
- The inner distances of Rune's own components are not part of this feature. They follow with RM-10.

## Success criteria

- rune-kit-extended builds its projectious theme from this module alone.
- The coverage list has no entry about rune-kit-extended.

## Assumptions and dependencies

- The brand's release has all values in its data and in its token export. That holds for v3.0.2 and v4.1.0.
- The pinned release may change without a new version of this specification: it names places and no numbers.

## Decisions and alternatives

1. **Places instead of numbers in the fixture.** `extended-values@v1` repeated every number, so each brand release needed a
   new version of the specification. The test now compares with the brand's own export.
2. **Plain values by appearance** instead of an extension of the `Kit`. An extension would be a token type, and everyone who
   reads it would have to know this crate at the place where the `Kit` is used.
3. **Line height as a multiple of the size,** as the brand states it.
4. **Names from the brand** (`floating`, `ease_out`), not from a component library.
5. **Shadows are not repeated.** They are in the `Kit` already.
6. **Test secondary text on all levels.** The gap on dialogs was missed earlier because no test covered it.

## Risks

| Risk | Level | Response |
|---|---|---|
| Secondary text on raised surfaces is hard to read with brand v3.0.2 | medium | Listed with its ratios (`BVA-008`); brand v4.1.0 has a lighter text and comes before the release |
| Rune's text scale does not reach the text styles | low | The values are the brand's base sizes; who draws text multiplies them |

## Open points

None.

## Release and rollback

The module is an addition; nobody has to change anything. To take it back, an application stops reading it.
