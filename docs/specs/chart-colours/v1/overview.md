# chart-colours: overview (feature, v1)

Non-normative. RM-11: the brand has no colours for charts yet. This is a proposal of them, with its evidence.

## What this delivers

`rune-kit-extended` draws charts in the colours of its `ChartTokens`. Without a theme it takes status colours for
ordinary series: the second line of a chart looks like a warning, the fourth like a failure. `RTP-036` forbids that.
This feature supplies five colours for series, one for rising and one for falling values, and the ends of colour ramps,
for Light, Navy Dark and Deep Dark. The other tokens keep their derivation from the theme's `Kit`.

## Choices made here

1. **Five hues beside the status colours:** blue, ochre, lilac, teal, plum. None is the brand's orange, which means
   "action", and none is the green, amber or red of a status.
2. **Falling values are rose, not the red of a failure.** That red is hard to tell from the brand's orange, and a price
   that falls is no error. Rising values keep the brand's green.
3. **Navy Dark and Deep Dark share their colours.** They meet the minimum on both.
4. **Measured, not judged by eye.** `fixtures/palette.toml` holds the contrast against page and surface and the distances
   for normal and for red-green colour-blind sight. The colours were searched for by a program that kept to these limits.
5. **Colour never stands alone.** For red-green colour blindness, rose and green are the closest of the pairs that matter
   most (9.4 to 10.0). `rune-kit-extended` therefore draws rising candles hollow and falling ones filled, and gives lines
   their own dash pattern; text shows ▲ and ▼.

`design/preview.png` shows the proposal in Light, Navy Dark and Deep Dark, drawn by Rune with this theme and
`rune-kit-extended` at `831fb88`; the data are made up.

## Boundaries

- The colours of grids, plans, documents and diagrams, and `Design`, belong to RM-7.
- Text in the colour of a gain or loss needs 4.5:1 and is no matter of `ChartTokens`; an application takes the status
  text colours or its own.
- The feature `extended` needs `rune-kit-extended` at a commit of its `main`. Until its work is merged there, this
  feature can be decided but not built.

## Open questions for the owner

| No. | Question | Recommendation (taken in this draft) |
|---|---|---|
| C1 | Are these the brand's chart colours? | Yes; look at them in all three appearances first |
| C2 | Where do they live? The brand repository is the authority for brand values (`RTP-011`). | Put them into the next brand release, then adopt that here. Until then they are listed as `derived` |
| C3 | RM-11 depends on RM-7, and RM-7 on the complete base theme (RM-3). May the chart colours come first? | Yes; Signalious needs them, and they touch no control. The roadmap changes with the freeze |
| C4 | The module `extended` and its Cargo feature were planned for RM-7. May they start here? | Yes, with `ChartTokens` alone |
