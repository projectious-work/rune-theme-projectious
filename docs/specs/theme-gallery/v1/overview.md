# theme-gallery: overview (feature, v1)

Non-normative. Basis: `rune-theme-architecture@v4`. Part of RM-6.

## Goal

The owner wants to inspect every state of every component, beside Rune's neutral theme and in each appearance and
preference (roadmap item RM-6, approved for implementation on 2026-12-29).

## Scope and non-goals

In scope: the components of Rune Kit in the pinned revision, the comparison of looks, and the controls for preferences.

- No components of rune-kit-extended or another library (`RTP-021`).
- No automatic comparison of pictures. The gallery makes pictures; a person judges them.
- No new values and no change to the theme crate. If the gallery shows a mistake, the theme gets its own change.
- No published website of the gallery.

## Success criteria

- The owner can review the theme for a release with the gallery alone, page by page.
- The component ledger points to an example `states--…` for each family that a theme can style.

## Assumptions and dependencies

- The component ledger comes with RM-3. Until it is there, the gallery's test compares with the families of
  `interfaces.toml` only, and no test names a new component of Rune.
- The preferences come with RM-5. Until then the gallery has increased contrast and less motion, which exist today.
- Some states are read from fields that Rune hides from its documentation. The exact revision is pinned.

## Decisions and alternatives

1. **The existing gallery grows.** Rejected: the example `base-gallery` in the theme crate, which the architecture
   named until v3. It would repeat the existing application, and would bring its extra Rune packages into the theme's workspace.
2. **One example with all states for each family,** in place of one example for each state. States can only be judged
   beside each other, and the ledger needs one name for each family.
3. **States stand still.** Rejected: only the real mouse and keyboard. Two hovered elements cannot be seen at once, and
   a picture could not show them.
4. **Five looks in the comparison.** Each neutral look stands beside an appearance of the same brightness.
5. **Dialogs inside their panel while comparing.** Outside the comparison they cover the window as in an application.
6. **Drawers and sheets open one at a time,** in the look of the button that was pressed.
   Rune measures them against the whole window.

## Risks

| Risk | Level | Response |
|---|---|---|
| A Rune update changes the hidden fields, and the gallery no longer builds or shows a state wrongly | medium | The code that reads them stands in two files; a test fails when a state cannot be drawn |
| A state that stands still differs from the real one | low | The gallery uses the component's own values; the review of the pictures checks samples with the mouse |
| Five looks at once are slow on large pages | low | Only the examples of one page are drawn; the time to open is measured |

## Open points

None.

## Release and rollback

Nobody has to do anything: the gallery is not part of the crate that applications use. To take the change back, the
examples and the comparison are removed; the theme does not depend on them.
