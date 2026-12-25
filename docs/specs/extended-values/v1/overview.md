# extended-values: overview (feature, v1)

Non-normative. First part of RM-7: the theme adopts `rune-kit-extended` v0.1.0.

## What this delivers

An application that uses the grids, charts, plans, documents or forms of `rune-kit-extended` turns on the Cargo
feature `extended` of the theme. The `Kit` then also carries the design layer `Design` with the brand's type scale,
spacing, breakpoints, motion, and the surfaces of its four levels of depth. Nothing else changes in the application.

```toml
rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", tag = "v0.1.0", features = ["charts-core"] }
rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", rev = "<commit>", features = ["extended"] }
```

## Choices made here

1. **Only `Design` gets values.** The colours of grids, charts, plans, documents and diagrams derive from the `Kit`,
   which already has the brand's colours. All of them were measured: every colour with a minimum reaches it in Light,
   Navy Dark and Deep Dark.
2. **The feature turns on no component.** `Design` needs none, so the application alone decides what it compiles.
3. **The dependency is named by its tag, as the release notes of `rune-kit-extended` do.** Cargo takes the same commit
   under a tag and under a hash for two different crates. It would compile, and the brand's values would silently not
   arrive. `Cargo.lock` and `compatibility.toml` hold the commit.
4. **The `Kit` itself stays the same with and without the feature.** `Design::apply` would assign edges, corners and
   focus again and make popup edges stronger than the brand's; the theme attaches the layer without it.
5. **Purposes of distance, row heights, icon sizes and covers stay neutral.** The brand names steps, but does not say
   which step separates two groups. `rune-kit-extended` plans to rework its spacing for v0.2.0.

## Known limits

- **Chart series still have status colours.** The first two lines of a chart are orange and ochre, close to each other
  and to a warning. `RTP-036` forbids status colours there; `chart-colours@v1` (RM-11) replaces them.
- **Larger text.** `KitTheme::with_text_scale` changes the text of the `Kit`, but not an attached `Design`. Chart titles and
  document text drawn from it keep their size. RM-5 adds the text size to `ThemeOptions` and builds the layer with it.
- **Tooltips in Navy Dark.** Quiet text on the brand's floating surface reaches 4.43:1 instead of 4.5:1.

## Boundaries

Not in this version: the values for charts, and the component ledger with one entry for each component. The kitchen sink
shows the catalogue of stories of `rune-kit-extended` as pictures; interactive examples follow with the gallery (RM-6).

## Order

`theme-foundation@v3` freezes first, because v2 allows no further feature (`TFN-034`).

The roadmap lets RM-7 start after RM-3. The owner asked for the adoption on 2026-12-25, so this part comes earlier; it
touches nothing of RM-3. RM-7 stays open until charts and the ledger follow.
