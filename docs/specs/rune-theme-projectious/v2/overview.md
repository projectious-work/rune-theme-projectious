# rune-theme-projectious: overview (concept, v2)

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
7. **macOS and Linux are supported** (`RTP-028`). Windows, web and mobile are not promised. The owner has no
   Windows computer to test on; Windows can return in a later version.
8. **Extended support is off until an application turns it on** (`RTP-008`). Applications that use only
   Rune Kit then do not download the extended components.
9. **Thin adapters only** (`RTP-009`). A named brand variant may configure a Rune or Extended component,
   but never implement behaviour. A missing style option is requested from Rune or Extended.
10. **The focus ring is not a preference** (`RTP-019`, `RTP-030`). The repository briefing lists strong
    focus as a profile. The brand calls its quiet ring non-conforming, so the strong ring is always on
    and there is nothing weaker to choose. The gallery shows it in every view.
11. **No density preference.** The repository briefing mentions density, but the brand defines none.
    Loose text spacing is the brand's only spacing preference.

## Sources

The owner's repository briefing of 2026-12-20 is the mandate; it replaces the earlier combined
briefing where they differ. It names the brand as v3.0.0, as the brand's README does. The pinned
commit, `b8b6b4e`, is tagged `v3.0.2`, which this product uses.

## Success

An application developer adds one dependency and one call. The brand owner can check every value
against one brand release. A user can change the appearance or enlarge the text without losing work.

## Boundaries

Product structure, the source of values, and checks belong to the architecture specification. Exact
names, values and error cases belong to the feature specifications.
