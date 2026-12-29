# rune-theme-projectious: changes from v3 to v4

**Rationale:** the owner said on 2026-12-29 that tags of this repository are not signed. The standards ask for an annotated
tag and only recommend a signature (`GIT-039`). v0.1.0 is not signed either.

**Added requirements:** none.

**Changed requirements:** `RTP-025` (annotated tag, no signature needed) and `RTP-032` (a system setting that changes while the
application runs is followed). The sections `Security and data` on credentials and cryptography no longer name a
signing key.

**Retired requirements:** none.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `diagrams/containers.toml`, `diagrams/context.toml`,
`interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and `summary.md`.
