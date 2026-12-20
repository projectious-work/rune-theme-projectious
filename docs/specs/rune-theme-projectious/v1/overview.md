# rune-theme-projectious: overview (concept, v1)

Non-normative.

## The owner's goal

projectious.work wants native applications built with Rune to be recognisable as its own, without
each application copying colours and sizes by hand. The owner asked for this repository to hold the
theme and its values, separate from the reusable components in `rune-kit-extended`.

## Why a theme crate, and only that

Rune Kit components read all their styling from a `Kit`. Supplying a complete `Kit` therefore brands
the components together, except for the listed deviations. The component library must stay usable by applications with another brand, so
no component may live here and `rune-kit-extended` must never depend on this crate.

## Decisions this specification asks the owner to make

Approving this version approves these points:

1. **Deep Dark is never automatic** (`RTP-015`). The brand already says so: "Deep dark is an explicit
   choice." Following the system gives Navy Dark.
2. **Releases are Git tags for now** (`RTP-025`). crates.io does not accept a crate whose dependencies
   exist only in Git. On 2026-12-20, `rune-kit` was not on crates.io, and the name `rune` there
   belonged to an unrelated scripting language. The stable release (RM-8) therefore cannot depend on
   crates.io.
3. **A new Rune revision is a breaking change** (`RTP-026`). Cargo treats two revisions as different
   crates, so an application must move to the new revision together with the theme.
4. **No logos in the crate** (`RTP-013`). The brand licence makes them proprietary, while this crate
   is MIT. Applications that may use a logo add it themselves.
5. **You approve the gaps before each release** (`RTP-007`, `RTP-017`, `RTP-018`, `RTP-031`). Rune has
   properties the brand does not define, and the brand has rules Rune cannot express. One known
   example: the brand's light border reaches only about 1.5:1 on white, below the 3:1 that a field's
   edge needs.
6. **The strong focus ring is the default** (`RTP-030`). The brand calls its quiet ring "not
   conforming on its own" and asks new work to use the strong one. It is always on, so focus is not a user preference.
7. **macOS, Linux and Windows are supported** (`RTP-028`). Web and mobile are not promised.
8. **Extended support is off until an application turns it on** (`RTP-008`). Applications that use only
   Rune Kit then do not download the extended components.
9. **No component wrappers here** (`RTP-009`). The original briefing allowed thin style adapters where
   necessary. With two repositories, a missing style option goes to Rune or to `rune-kit-extended`.

## Success

An application developer adds one dependency and one call. The brand owner can check every value
against one brand release. A user can change the appearance or enlarge the text without losing work.

## Boundaries

Product structure, the source of values, and checks belong to the architecture specification. Exact
names, values and error cases belong to the feature specifications.
