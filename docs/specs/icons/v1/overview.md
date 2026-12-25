# icons: overview (feature, v1)

Non-normative. RM-4: applications get the brand's Tabler icons, and Rune's own controls draw them too.

## What this delivers

- **Icons inside controls.** The 16 small signs that Rune draws in its controls (check marks, arrows, the magnifying
  glass and so on) come from Tabler, the icon library of the brand. Today they have another drawing style.
- **Icons for applications.** A public module `icons` with 138 Tabler icons as Rune `Icon` values, 136 outlines and two
  filled triangles: those that the kitchen sink shows, those of the controls, and those that Signalious needs for charts,
  trading, voice and approval.

The fonts of RM-4 exist already (`theme-foundation@v2`, now v3).

## Choices made here

1. **A selection, not all 5,750.** All outlines are several megabytes of source that every application would compile.
   Adding an icon is one line in the list and one run of the generator, in a new version of this specification.
2. **Outline icons with a stroke of 1.5 units** on the 24 unit grid, as the kitchen sink draws them.
3. **The two triangles are filled.** At 10 points an outlined triangle fills up; Tabler has filled ones for this.
4. **Generated like the colours** (`ADR-0002`): the snapshot is copied from the Tabler release, the generator writes the
   Rust source, and a check fails if they differ.

## Boundaries

Icons are data in the program. Rune does not register them, so none can fail to load; `RTP-020` therefore needs a
report for fonts only, which comes later in RM-4.

## Decided by the owner on 2026-12-25

1. The icons add to the public interface, the snapshot and the coverage list of the foundation. `theme-foundation@v3`
   allows that (`TFN-034`).
2. The report of fonts that could not be registered comes later; RM-4 stays open until then.
3. The selection is these 138 icons; more follow when an application needs them.
