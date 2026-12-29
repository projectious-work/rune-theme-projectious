# theme-foundation: overview (feature, v6)

Non-normative. Basis: `rune-theme-architecture@v2`.

## Goal

The theme shows the brand as it is published today, with quiet text that can be read on every surface, and with
fonts that may be passed on under their names.

## Scope and non-goals

In scope: the adoption of brand v4.2.0 for everything that this feature already covers.

- The brand's new colours for tags have no field in Rune's `Kit`; badges keep the status colours.
- Plus Jakarta Sans stays the Latin subset that the brand ships.
- The control heights stay in the supplement, because `brand.yaml` still lacks them.
- The brand's spacing (RM-10), code and terminal panels (RM-3) and preferences (RM-5) stay open.
- The values for rune-kit-extended are not part of this version. The theme is to be separated from it before the
  next release, with specifications of its own.

## Success criteria

- In the kitchen sink, secondary text in both dark appearances has the new colour.
- `docs/token-coverage.toml` names `focusRing` as the origin of the focus ring, and its deviations are exactly those
  that the specifications name.
- `THIRD_PARTY_NOTICES.md` needs no correction to a licence text any more.

## Assumptions and dependencies

- Brand v4.2.0 is published, commit `6bf08e50b51aa3a643848b442e837d2b7dcba1dc`.
- Rune reads the variable file of Source Sans 3 under the name `SourceSans3VF`. A trial build of the kitchen sink
  with this release drew it correctly.
- The Rune revision stays the same.
- `extended-values@v1` requires a deviation of secondary text that brand v4.1.0 and later remove. The implementation is therefore
  merged together with the separation from rune-kit-extended or after it.

## Decisions and alternatives

1. **The original fonts instead of the reduced files.** The owner chose them on 2026-12-25. Renaming the reduced files
   would have saved 176 KB, but the brand would have had fonts under made-up names. The file names in the
   snapshot still say `latin`, because the brand kept its paths.
2. **Focus ring from `brand.yaml`.** The brand now names its colours, width and offset. They are the ones that the
   theme had chosen itself. The supplement is only for values that the brand's data lacks (`RTA-032`).
3. **No new architecture version.** `rune-theme-architecture@v2` names brand v3.0.2 as the release of its time; this
   specification fixes the current one, as it already does for the Rune revision.
4. **Status icons use the darker "on tint" colour.** The brand's light warning colour reaches only about 2.5:1 on white.
5. **Buttons and fields get a stronger edge** (`c.border_weak`), because the brand's border colour stays below the 3:1
   that the edge of a control needs. Quiet borders keep the brand's colour. Both are recorded deviations.
6. **Dark warning colour.** The brand has two. The theme uses `#eeab57`, the status text of the warning role.
7. **White on accent works only in Light.** Rune uses one text colour on the accent and on pale contrast buttons. The
   theme keeps the buttons readable; accent badges in the dark appearances are a recorded deviation.
8. **Rune's regular control is the brand's compact one,** 32 units high; the brand's 40 is Rune's `Large`.
9. **The distance inside text fields may come from another specification.** The brand gives 12 units and Rune 8. The
   specification of the spacing decides it together with the other components.
10. **Links are blue.** The brand has always shown links in midnight and now exports the colour. Rune has a place for
   it, `roles.link`, which all its links use. Until now the theme left it empty, and links took the accent text.
   The other option was to keep them orange, against the brand.
11. **The system's accent colour is ignored,** and Rune's smallest radius is the brand's 3 units.

## Risks

| Risk | Level | Response |
|---|---|---|
| Text breaks or stands slightly differently with the original fonts | low | Pictures of the kitchen sink before the merge; the sizes and line heights are fixed (`TFN-033`) |
| An application names the internal font family itself and loses the font | low | The documentation and the example use `FAMILIES` |
| Larger fonts slow down the start | low | The measurement of the kitchen sink is repeated for the release candidate |

## Open points

None. Whether this goes into v0.1.0 is a question of the release and changes no requirement.

## Release and rollback

Applications change nothing. The change goes into a 0.y.z version with an entry in the changelog. To take it back,
an application names the previous commit of the theme.
