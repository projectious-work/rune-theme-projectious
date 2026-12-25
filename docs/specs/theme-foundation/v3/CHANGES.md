# theme-foundation: changes from v2 to v3

**Rationale:** v2 fixed its public interface, its dependencies and `compatibility.toml` as complete, so no other
feature could add anything. `rune-kit-extended` v0.1.0 was released on 2026-12-25 and the owner asked to adopt it;
icons (RM-4) need the same opening. Windows left the supported systems with `rune-theme-projectious@v2`.

**Added requirements:** `TFN-034`.

**Changed requirements:** `TFN-031`; through `TFN-034` also `TFN-002`, `TFN-003`, `TFN-018`, `TFN-020`,
`TFN-021`, `TFN-024` and `TFN-025`; through the catalog `TFN-001`.

**Retired requirements:** none.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md` and
`requirements.md`. `FREEZE.sha256` of v2 is not copied.

**Values:** none changes. The theme looks as before.
