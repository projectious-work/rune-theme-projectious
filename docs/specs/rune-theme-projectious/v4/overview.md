# rune-theme-projectious: overview (concept, v4)

Non-normative.

## Goal

projectious.work wants native applications built with Rune to be recognisable as its own, without each application
copying colours and sizes by hand. The theme does that on Rune alone and follows the brand as far as Rune lets
it, spacing included.

## Scope and non-goals

In scope: the values for Rune's own components, and the brand's other values for everyone who draws components.

- The theme has no components, and nothing that names rune-kit-extended or another component library.
- rune-kit-extended ships a projectious theme of its own. What Rune cannot express, for example distances that are
  fixed inside its components, is solved there and not here.
- The logos stay out (`RTP-013`), and the theme is no theme builder (`RTP-012`).
- Exact names and values belong to the feature specifications, the structure to the architecture.

## Success criteria

- An application developer adds one dependency and one call, and the dependency tree has Rune and the theme only.
- The brand owner can check every value against one brand release.
- A person changes the appearance or enlarges the text without losing work.
- The theme can be released on a day on which rune-kit-extended cannot, and the other way round.

## Assumptions and dependencies

- rune-kit-extended takes over the translation of the brand's values into its token types; its specifications for that
  are frozen since 2026-12-29.
- Rune is available only as a Git repository. crates.io has no `rune-kit`; the name `rune` there belongs to another
  project (checked on 2026-12-20).
- The owner has no Windows computer to test on.

## Decisions and alternatives

1. **No support for a component library.** The alternative was the optional feature of v2. It tied two repositories
   together at every release, and an application that named the library by another tag silently lost its values.
2. **Public values instead** (`RTP-039`). A library reads them and decides itself which value fits which token.
3. **Deep Dark is never automatic** (`RTP-015`). The brand says: "Deep dark is an explicit choice."
4. **Releases are Git tags for now** (`RTP-025`), and a new Rune revision is a breaking change (`RTP-026`), because
   Cargo treats two revisions as different crates.
5. **No logos in the crate** (`RTP-013`). The brand licence makes them proprietary, while this crate is MIT.
6. **The owner approves the gaps before each release** (`RTP-007`, `RTP-031`).
7. **The strong focus ring is always on** (`RTP-030`). The brand calls its quiet ring "not conforming on its own", so
   there is nothing weaker to choose.
8. **macOS and Linux only** (`RTP-028`). Windows can return in a later version.
9. **Thin adapters only** (`RTP-009`). A missing style option is requested from Rune.
10. **No density preference.** The brand defines none; loose text spacing is its only spacing preference.
11. **Release tags are annotated, not signed** (`RTP-025`). The owner decided this on 2026-12-29. A signature would show who
   made a tag, at the cost of a step on the owner's computer for each release; the standards only recommend it.

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune changes without notice and breaks the theme | medium | Exact revision (`RTP-023`); a changed `Kit` field fails the checks |
| Some of the brand's distances cannot be set in Rune's components | medium | Listed as deviations (`RTP-017`); rune-kit-extended has its own theme for them |
| Two projectious themes drift apart | low | Both take their values from here (`RTP-039`), and these from one brand release (`RTP-006`) |
| Someone with write access sets a wrong tag | low | Published tags never move (`GIT-039`), and the release files have checksums |

## Open points

None.

## Release and rollback

Applications change nothing. To take this version back, a later one asks for signatures again; tags that exist stay as
they are.
