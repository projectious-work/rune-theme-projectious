# brand-values: overview (feature, v3)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-8, the stable version. Versions 1 and 2 were RM-7 and RM-13.

## Goal

Someone who writes an application finds all names of the theme spelled the way Rust and Rune spell them, and can rely on them from
version 1.0.0 on.

## Scope and non-goals

In scope: the values of version 2, and the new name `ChartColors` for the type of the chart colours.

- No change to a value, a field, a trait or the gallery.
- No change to the text of the documentation, which stays in British spelling.
- No change to `chart-colours@v3`, whose requirements do not name the type.

## Success criteria

- No public name of the theme is in British spelling.
- An application needs one replacement of a word, or none.

## Assumptions and dependencies

- The brand's release has all values in its data and in its token export. That holds for v4.3.0.
- rune-kit-extended names the type in one function. It stays on its pinned version until it changes the name.

## Decisions and alternatives

1. **Rename now.** Rejected: rename after 1.0.0, which needs version 2.0.0; and leave it, because `Color` and `Colours` side by side
   in one signature lead to typing errors.
2. **No second name for the old type.** An alias would be a public item that has to stay until version 2.0.0, for one word that the
   compiler finds.
3. **The decisions of version 2 stay:** a plain list of twelve colours for each scale, index 0 is step 1, the names of the brand, and
   text steps tested on the page and on cards.

## Risks

| Risk | Level | Response |
|---|---|---|
| An application stops compiling after the update | low | The changelog names the replacement, and the compiler the line |

## Open points

None.

## Release and rollback

Planned for v0.3.0, under "Breaking changes and migration". To take it back before 1.0.0, the type is renamed again.
