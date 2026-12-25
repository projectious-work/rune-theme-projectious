# extended-values: overview (feature, v2)

Non-normative. Basis: `rune-theme-architecture@v2`. Part of RM-7.

## Goal

People can read secondary text on every surface of the components of rune-kit-extended, in every appearance.

## Scope and non-goals

In scope: the values of brand v4.1.0 for `Design`, and the contrast of quiet text on its levels.

- The deviation of the chart series stays in the catalog; `chart-colours@v2` removes it, as before.
- Purposes of distance, row heights, icon sizes and covers stay neutral, because the brand names steps, but not
  their use.
- The separation of the theme from rune-kit-extended is a later change with its own specifications.

## Success criteria

- `docs/token-coverage.toml` has no deviation for `c.text_muted`.

## Assumptions and dependencies

- `theme-foundation@v5` is frozen with this version; it brings the colour.
- The dependency on rune-kit-extended v0.1.0 stays as it is.

## Decisions and alternatives

1. **Test all four levels** instead of only dropping the deviation. The gap on dialogs was missed because no pair
   covered it.
2. **A small version now** instead of waiting for the separation. The test of v1 requires a deviation that the new
   brand release removes, so the theme could not follow the brand before the separation.
3. **Only `Design` gets values; the feature turns on no component, and names the dependency by its tag.** Cargo takes
   the same commit under a tag and under a hash for two crates, and the values would silently not arrive.
4. **The `Kit` stays the same with and without the feature.** `Design::apply` would assign edges and corners again.

## Risks

| Risk | Level | Response |
|---|---|---|
| Dialogs reach 4.56:1, only just above the minimum, so a later brand release could miss it | low | The test fails before such a release is adopted (`EXV-010`) |
| Text drawn from `Design` does not follow Rune's text scale | medium | Recorded deviation; RM-5 solves it |

## Open points

None.

## Release and rollback

Applications change nothing. The change is released together with `theme-foundation@v5` and taken back with it.
