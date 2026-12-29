# stable-release: acceptance journeys (feature, v1)

## Q1 Depend on the stable version

1. In an empty directory, a developer copies the lines of the documentation into a manifest. The application builds with the
   tag `v1.0.0` (`STR-012`).
2. The page "Stability" tells them what stays the same and why a new Rune revision is a major version (`STR-007`,
   `STR-002`).
3. No page says that the interface can still change (`STR-009`).

## Q2 Follow a new version

1. A minor version adds a function and changes a colour. The application compiles without a change (`STR-001`, `STR-003`).
   The changelog shows the colour before and after (`STR-004`).
2. A minor version marks a function as deprecated. The compiler warns and names the replacement; the application still
   works (`STR-005`).
3. A major version has another Rune revision. Its section "Migration" says who is affected and shows the lines of the
   manifest before and after (`STR-002`, `STR-008`).

## Q3 Come from version 0.x

1. An application with v0.1.0 follows the section "Migration" of 1.0.0 from top to bottom. It compiles, and nothing outside the
   section was needed (`STR-008`).

## Q4 Release

1. One family in the component ledger is still pending: 1.0.0 is not released (`STR-010`).
2. The files of the release are downloaded again: each matches `SHA256SUMS` (`STR-011`).
3. A defect is reported for an older version: the correction goes into the newest one only (`STR-006`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `STR-001`, `STR-002`, `STR-003`, `STR-005` | inspection | Comparison of the interface catalogs with those of the previous release; Q2 |
| `STR-004`, `STR-008` | inspection | Review of the changelog; Q2, Q3 |
| `STR-006`, `STR-007`, `STR-009` | inspection | Review of the documentation; Q1, Q4 |
| `STR-010` | inspection | Release notes with the proof of each condition; Q4 |
| `STR-011` | test | Comparison of the downloaded files with their hashes; Q4 |
| `STR-012` | test | Build of a separate application with the tag; Q1 |
