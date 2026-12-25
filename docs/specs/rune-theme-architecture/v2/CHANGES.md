# rune-theme-architecture: changes from v1 to v2

**Rationale:** the owner decided on 2026-12-24 to leave Windows out for now, because there is no Windows computer
to test on. The code does not change, and Windows can return in a later version.

**Changed requirements:** `RTA-031`: before a release, the local gate passes on macOS and Linux. The basis is
`rune-theme-projectious@v2`.

**Added requirements:** none. **Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `journeys.md` and `requirements.md`; `interfaces.toml` and `overview.md` in
their title only. `FREEZE.sha256` of v1 is not copied.
