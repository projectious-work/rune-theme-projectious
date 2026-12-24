# chart-colours: acceptance journeys (feature, v1)

## P1 Read a chart in the brand's colours

1. Turn on `extended`, apply the theme and draw a chart with five series in each appearance: the lines have the colours
   of the fixture in order (`CHC-001`).
2. Draw a price chart: rising candles have `gain`, falling ones `loss` (`CHC-001`).
3. Request increased contrast: the colours of the data stay, axes and labels get stronger (`CHC-002`).

## P2 Tell the colours apart

1. Compute contrast and distances from the values in the `Kit`: each meets its minimum and equals the fixture
   (`CHC-003` to `CHC-006`).

## P3 Work without charts

1. Without the feature, `cargo tree` does not show `rune-kit-extended`; with it, there is one `rune` and one `rune-kit`
   (`CHC-010`).
2. The compatibility record and the coverage list name the tested commit and the origin of each field (`CHC-011`,
   `CHC-012`).
