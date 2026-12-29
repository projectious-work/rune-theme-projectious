# chart-colours: acceptance journeys (feature, v3)

## P1 Draw a chart in the theme's colours

1. Read `BrandValues::of(appearance).charts` in each appearance: `series`, `gain` and `loss` are those of the fixture in
   order (`CHC-014`).
2. Request increased contrast in the window: the colours of the data stay (`CHC-014`).

## P2 Tell the colours apart

1. Compute contrast and distances: each meets its minimum and equals the fixture (`CHC-003` to `CHC-006`).

## P3 Keep the record

1. The coverage list names the origin of each colour, and as a deviation that the brand has other colours and only three
   series (`CHC-011`).
2. Change a colour in `brand/charts.toml`: the check of the generator fails. Remove one: the generator names it and
   leaves `src/brand.rs` as it was (`CHC-012`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHC-003` to `CHC-006` | test | Tests of contrast and distance against the fixture; P2 |
| `CHC-011` | test | Comparison of the coverage list with the catalog; P3 |
| `CHC-012` | test | Tests of the generator; P3 |
| `CHC-014` | test | Comparison of the values with the fixture; P1 |
