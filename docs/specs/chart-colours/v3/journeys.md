# chart-colours: acceptance journeys (feature, v2)

## P1 Read a chart in the brand's colours

1. Turn on `charts`, apply the theme and draw a chart with five series in each appearance: the lines have the colours
   of the fixture in order (`CHC-001`).
2. Draw a price chart: rising candles have `gain`, falling ones `loss` (`CHC-001`).
3. Request increased contrast: the colours of the data stay, axes and labels get stronger (`CHC-002`).

## P2 Tell the colours apart

1. Compute contrast and distances from the values in the `Kit`: each meets its minimum and equals the fixture
   (`CHC-003` to `CHC-006`).

## P3 Keep the record

1. The coverage list names the origin of each field and has no deviation for the series (`CHC-011`).
2. The `Kit` still carries the brand's `Design`, and with `extended` alone nothing changes (`CHC-010`).
   The crate compiles with no feature, with `extended` alone and with `charts` (`CHC-013`).
3. Change a colour in `brand/charts.toml`: the check of the generator fails. Remove one: the generator names it and
   leaves `src/brand.rs` as it was (`CHC-012`).
