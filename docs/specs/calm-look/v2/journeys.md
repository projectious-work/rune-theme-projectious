# calm-look: acceptance journeys (feature, v2)

## K1 Select a row

1. In Light, select a row of a table and an entry of a tree: the row is grey-blue, and its main text has at least 4.5:1
   (`CLK-001`, `CLK-003`).
2. Change to Navy Dark and Deep Dark: the row is a lighter blue than its surface, and the text stays readable (`CLK-003`).
3. Turn on high contrast: the row is still not reddish (`CLK-001`).
4. Read text in the colour of `c.text_accent` on the page and on a card: at least 4.5:1 (`CLK-002`).

## K2 Use flat controls

1. A submit button, a switch and a selected radio button have one even colour, in every appearance and with high contrast
   (`CLK-004`, `CLK-005`, `CLK-006`).
2. A switch that is off has its knob at the left on a grey-blue track, one that is on at the right on orange. The knob stands out with at
   least 3:1 in both (`CLK-007`).

3. The pointer goes over a submit button: it gets darker, and its white text is easier to read than before (`CLK-014`).

## K3 Draw a chart

1. An application passes `options.chart_kit(&cx.kit())` to a chart with five series: they have the five colours of the theme's
   chart palette, and the grid lines the colour of a card's edge (`CLK-008`).
2. With the choice `System`, the system changes from light to dark: the chart gets the dark series (`CLK-009`).
3. A chart stands in a dark code panel of a light window: it has the dark series (`CLK-009`).
4. The person sets the text to 200 % and turns on high contrast: labels are large, and grid lines are black or white like
   the edges (`CLK-008`).
5. The application passes Rune's neutral `Kit`: it gets the theme's series and no panic (`CLK-010`).

## K4 Know the limits

1. The coverage list names the origin of the five changed fields and the five new deviations (`CLK-011`).
2. A developer finds in the documentation how to draw a chart, remove the gradient of a contrast button, set the height of a
   select, and get the brand's accent colour for text (`CLK-012`).
3. The gallery shows blue bars on the dashboard and equal heights in the form. In Rune's neutral look the charts keep
   Rune's colours (`CLK-013`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CLK-001`, `CLK-002`, `CLK-003` | test | Comparison of each `Kit` with the fixtures, and contrast computed from them; K1 |
| `CLK-004`, `CLK-005`, `CLK-006` | test | Comparison with Rune's own looks over all choices, preferences and environments; K2 |
| `CLK-014` | test | Comparison with the fixture over all choices, preferences and environments, and the contrast pair; K2 |
| `CLK-007` | test | The contrast pairs of `theme-foundation@v9` for knob and track; K2 |
| `CLK-008`, `CLK-009`, `CLK-010` | test | Field by field comparison of both `Kit` values for every choice, brightness, panel, text size and high contrast, and for Rune's neutral `Kit`; K3 |
| `CLK-011` | test | Comparison of the coverage list with the catalog; K4 |
| `CLK-012` | inspection | Review of the pages; K4 |
| `CLK-013` | test, demonstration | The examples are drawn in every look; K4 |
