# base-components: overview (feature, v1)

Non-normative. Basis: `rune-theme-architecture@v3`. Part of RM-3, planned for v0.2.0.

## Goal

Code and terminal output look as the brand shows them, text on accent badges can be read in every appearance, and
anyone can look up which of Rune's components the theme styles.

## Scope and non-goals

In scope: panels for code and terminal output with their colours, the accent badge, and the component list.

- Examples for the components that have none yet. The gallery of RM-6 adds them, and each change there updates the list.
- States such as hover or focus of each component, one by one. They belong to the gallery as well.
- Adapters (`RTA-041`). No component needs one: the panel theme and the two colour sets are enough.
- User preferences for contrast or text size (RM-5).

## Success criteria

- In Light, the code page of the gallery shows dark panels in the brand's colours.
- The entry "accent badge" is gone from the list of deviations.
- 78 families are listed: 54 with an example, 24 marked as open.

## Assumptions and dependencies

- `theme-foundation@v8` allows another feature to give fields another value (`TFN-034`).
- The brand's release v4.3.0 has the colours for both tones in `brand.yaml` and in its token export.

## Decisions and alternatives

1. **A theme around the panel instead of a change in Rune.** Rune has no field for the surface of a code panel, but a
   theme can be applied to a part of a window. A request to Rune would take longer and is not needed.
2. **Dark is the default everywhere.** The brand shows code dark also on light pages and has the light colours only as a
   companion. The panel does not follow the appearance, so an application that wants light code says so.
3. **Brighter orange with near-black text on accent badges.** On the darker orange no dark text reaches 4.5:1; the best
   is 4.46. White text reaches it, but Rune uses the same text colour on pale fills. The brand's tinted tags would need
   fields that Rune does not have.
4. **Switches, checkboxes, radio buttons, sliders and drag lines get the brighter orange too,** in the dark appearances, because Rune reads one field for all
   of them. Their marks stay above 3:1.
5. **Submit buttons keep the darker orange,** since their text is white.
6. **Opacity 0.7 for dim terminal text.** Rune's 0.62 gives 4.40 on the light panel.
7. **Syntax colours do not change with increased contrast.** They already reach 4.5:1, and the brand has no stronger set.
8. **A list in TOML with a test against Rune's source,** so that a new component cannot be forgotten.

## Risks

| Risk | Level | Response |
|---|---|---|
| An application applies the colours without the panel theme, and dark-theme colours stand on a light surface | medium | The documentation shows both together; the documentation of each function names the other |
| A program writes black text into a dark terminal panel | low | Listed as a deviation; the brand defines these colours |
| Rune changes how it reads a panel's surface | low | The tests build the panel, and the gallery shows it |

## Open points

None.

## Release and rollback

Applications change nothing to keep working; the changelog names the brighter accent. An application shows dark code after it
applies the panel theme. To take the change back, the new functions and the two changed values are removed.
