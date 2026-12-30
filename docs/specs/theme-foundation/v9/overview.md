# theme-foundation: overview (feature, v9)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-8.

## Goal

Whoever chooses version 1.0 can read on which systems the theme has been tested, and the record is right.

## Scope and non-goals

In scope: the status in `compatibility.toml` (`TFN-031`), and the current version of the architecture as the basis.

- No value, font, public item or snapshot file changes.
- No new system. Windows stays out (`RTP-028`).
- Badges, code and terminal panels (RM-3), the report on fonts (RM-4) and preferences (RM-5) have specifications of
  their own.

## Success criteria

- `compatibility.toml` names macOS and Linux.
- Nothing else in the repository changes.

## Assumptions and dependencies

- Brand v4.3.0 is published, commit `31e63c7acd4a9b66c8ae8b24de3642efcd7bae46`.
- Rune reads the variable file of Source Sans 3 under the name `SourceSans3VF`. A trial build of the kitchen sink
  with this release drew it correctly.
- The Rune revision stays the same.
- `scripts/check.sh` has passed on macOS and Linux for the releases v0.1.0-rc.2, v0.1.0 and v0.2.0.
- The features of RM-3, RM-4 and RM-5 each have an owner who names their changes; the reviewer of a specification
  compares it with the others (`TFN-034`).

## Decisions and alternatives

1. **The original fonts instead of the reduced files.** The owner chose them on 2026-12-25, and the brand now also ships
   Plus Jakarta Sans complete. Renaming the reduced files would have saved space, but the brand would have had fonts
   under made-up names. The file names in the snapshot still say `latin`, because the brand kept its paths.
2. **Focus ring from `brand.yaml`.** The brand now names its colours, width and offset. They are the ones that the
   theme had chosen itself. The supplement is only for values that the brand's data lacks (`RTA-032`).
3. **No new architecture version.** `rune-theme-architecture@v3` named brand v3.0.2 as the release of its time; this
   specification fixes the current one, as it already does for the Rune revision.
4. **Status icons use the darker "on tint" colour.** The brand's light warning colour reaches only about 2.5:1 on white.
5. **Buttons and fields get a stronger edge** (`c.border_weak`), from `--border-strong`, as the brand
   now asks. Quiet borders keep the brand's `--color-border`, which stays below 3:1 and is a recorded deviation.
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
12. **Changed values stay with the feature that changes them.** The alternative was a new version of this specification
   for each feature. The features would have waited for each other, and each version would have repeated all values.
13. **The record names both systems.** Since the first releases the owner runs the checks on a Mac before each tag. Leaving
   the status at Linux would tell people with a Mac that nobody had tried it.

## Risks

| Risk | Level | Response |
|---|---|---|
| Two features change the same field | medium | `TFN-034` forbids it; the test of a fixture entry finds two different values |
| A reader misses a value that another specification changed | low | `docs/token-coverage.toml` has the current origin or rule of every field |

## Open points

None.

## Release and rollback

Applications change nothing. The packages keep their version until a release changes it. To take this version back, a
later one restores the status of version 8.
