# brand-values: overview (feature, v4)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-14. Versions 1 to 3 were RM-7, RM-13 and RM-8.

## Goal

An application can still write text in the brand's accent colour after `calm-look@v1` has taken it out of the `Kit`.

## Scope and non-goals

In scope: the values of version 3, and the new field `accent_text`.

- No change to another value, field, trait or the gallery.
- No variant for high contrast. None of the values follows it; `Kit` colours do.

## Success criteria

- An application that used `c.text_accent` for text gets its old colour back by changing one expression.

## Assumptions and dependencies

- The brand's release has all values in its data and in its token export. That holds for v4.3.0.
- `calm-look@v1` freezes with this version. rune-kit-extended reads `c.text_accent` in four places and stays on its pinned version
  until it changes them.

## Decisions and alternatives

1. **A field of its own.** Rejected: step 11 of the scale Orange, because in the dark appearances the brand has another colour
   for text (`#fba37c` in place of `#f09878`); and no replacement at all, because then an application would copy the number.
2. **The last field,** so that the order of the others stays. The struct is `#[non_exhaustive]`, so no program breaks.
3. **The decisions of versions 2 and 3 stay:** a plain list of twelve colours for each scale, index 0 is step 1, the names of the
   brand, text steps tested on the page and on cards, and public names in American spelling.

## Risks

| Risk | Level | Response |
|---|---|---|
| Accent text is used on dialogs, where it can miss 4.5:1 | low | The documentation of the field names the surfaces it is for |

## Open points

None.

## Release and rollback

Planned for v1.0.0. Applications change nothing. To take it back before 1.0.0, the field is removed together with `calm-look@v1`.
