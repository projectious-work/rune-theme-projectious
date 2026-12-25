# chart-colours: overview (feature, v2)

Non-normative. RM-11: the brand has no colours for charts yet. These are the ones the owner chose, with their evidence.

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

## How to turn it on

```toml
rune-theme-projectious = { git = "https://github.com/projectious-work/rune-theme-projectious", rev = "<commit>", features = ["charts"] }
```

`ChartTokens` exists in `rune-kit-extended` only with its feature `charts-core`, and `extended` may not turn on a
component (`EXV-002`). So the colours have a feature of their own, `charts`. With `extended` alone, charts keep the
colours that `rune-kit-extended` derives.

## Boundaries

- The colours of grids, plans, documents and diagrams derive from the `Kit`; `Design` belongs to `extended-values@v1`,
  which also has the Cargo feature and the dependency.
- Text in the colour of a gain or loss needs 4.5:1 and is no matter of `ChartTokens`; an application takes the status
  text colours or its own.

## Decided by the owner on 2026-12-25

1. These are the chart colours of the theme.
2. They go into the next brand release, which is then adopted here (`RTP-011`). Until then they are listed as `derived`,
   and `brand/charts.toml` holds them.
3. RM-11 comes before the complete base theme (RM-3), because Signalious needs it; it touches no control.
