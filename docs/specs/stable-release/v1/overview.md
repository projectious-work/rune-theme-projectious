# stable-release: overview (feature, v1)

Non-normative. Basis: `rune-theme-architecture@v4`.

## Goal

An application can depend on version 1.0 and knows what will not change, what can, and what to do when it does.

## Scope and non-goals

In scope: the promise of stability, the migration notes, and the conditions for the release 1.0.0.

- No function, value or font changes through this feature.
- The theme is not published on crates.io, because Rune is not there (`RTP-025`).
- There is no line of corrections for older major versions.

## Success criteria

- An application that uses 1.0.0 as documented compiles with each later 1.y version without a change.
- An application with v0.1.0 moves to 1.0.0 with the migration notes alone.

## Assumptions and dependencies

- RM-3, RM-4, RM-5 and RM-6 are finished before 1.0.0.
- Rune stays at version 0.0.1 for now and changes without notice.
- The public items are checked against the interface catalogs by a test that exists since v0.1.0.

## Decisions and alternatives

1. **Each new Rune revision is a major version.** Rune's types are part of our functions, and Cargo treats two revisions as
   two different crates. An application therefore has to change its own manifest at the same time. Calling that a minor
   version would break applications without a warning. The price is a quickly growing major number. Staying at 0.x until Rune is
   stable was the alternative; the owner wants 1.0.
2. **Values are not part of the promise.** The brand decides them, and following the brand is the purpose of the theme. A
   changed look is still always at least a minor version and shown in the changelog.
3. **Only the newest release gets corrections.** One person maintains the theme.
4. **One earlier release with a deprecation, no fixed time.** Major versions follow Rune, so a time in months could not be kept.
5. **Migration notes in the changelog,** not on a page of their own. They belong to one release, and the release notes
   are taken from there.

## Risks

| Risk | Level | Response |
|---|---|---|
| Major versions come so often that the number says little | medium | The changelog says for each major version whether only the Rune revision changed (`STR-008`) |
| A name turns out wrong after 1.0.0 | low | The interface is reviewed before (`STR-010`), and deprecation leaves a way (`STR-005`) |
| A change in Rune's behaviour within one revision | low | The revision is one exact commit (`RTP-023`) |

## Open points

None.

## Release and rollback

The page on stability can appear earlier and says then that it applies from 1.0.0 on. A published version 1.0.0 is not taken
back; a mistake is corrected by a later version.
