# icons: overview (feature, v1)

Non-normative. RM-4: applications get the brand's Tabler icons, and Rune's own controls draw them too.

## What this delivers

- **Icons inside controls.** The 16 small signs that Rune draws in its controls (check marks, arrows, the magnifying
  glass and so on) come from Tabler, the icon library of the brand. Today they have another drawing style.
- **Icons for applications.** A public module `icons` with 138 Tabler icons as Rune `Icon` values, 136 outlines and two filled triangles: those that
  the kitchen sink shows, those of the controls, and those that Signalious needs for charts, trading, voice and approval.

The fonts of RM-4 exist already (`theme-foundation@v2`).

## Choices made here

1. **A selection, not all 5,750.** All outlines are several megabytes of source that every application would compile.
   Adding an icon is one line in the list and one run of the generator, in a new version of this specification.
2. **Outline icons with a stroke of 1.5 units** on the 24 unit grid, as the kitchen sink draws them.
3. **The two triangles are filled.** At 10 points an outlined triangle fills up; Tabler has filled ones for this.
4. **Generated like the colours** (`ADR-0002`): the snapshot is copied from the Tabler release, the generator writes the
   Rust source, and a check fails if they differ.

## Boundaries

Icons are data in the program. Rune does not register them, so none can fail to load; `RTP-020` therefore needs a
report for fonts only, which is question I2.

## Open questions for the owner

| No. | Question | Recommendation (taken in this draft) |
|---|---|---|
| I1 | `theme-foundation@v2` says that the public interface is exactly its own items (`TFN-002`), fixes the content of the snapshot and lists the controls' signs as a deviation. May a `theme-foundation@v3` open these for later features? | Yes; it freezes together with this version |
| I2 | The owner put the report of fonts that could not be registered (`RTP-020`) into RM-4. May it come after the icons? | Yes; RM-4 stays open until then. It first needs a look at what Rune reports |
| I3 | Is the selection of 138 icons right? | Yes; more follow when an application needs them |
