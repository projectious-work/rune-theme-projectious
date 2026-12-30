# brand-values: changes from v2 to v3

**Rationale:** Rust and Rune write `Color`, and every other public name of the theme follows them. Only `ChartColours` did not. From
version 1.0.0 on, a name can change only in a new major version.

**Added requirements:** none.

**Changed requirements:** `BVA-001`: the type `ChartColours` is now `ChartColors`, with the same fields and values, and public names
are in American spelling.

**Retired requirements:** none.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and `summary.md`.
Removed: `design/values.png` and `design/values-before.png`, because nothing on the screen changes.

`chart-colours@v3` still names the old type in its introduction. No requirement there depends on the name, so it stays.
