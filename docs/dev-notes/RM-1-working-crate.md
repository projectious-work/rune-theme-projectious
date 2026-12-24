# RM-1 and RM-2: working crate and appearance switching

Roadmap items: RM-1 (working crate on pinned revisions) and RM-2 (appearance switching). Both are
defined by one feature specification, so this note is the cycle record for both; RM-2 has no
note of its own. Intended reader: the owner, reviewers and the agents of the two tracks.

## 2026-12-20 Plan (revision 1, for review)

### Baseline (SDD-032)

| Specification | Tag | Commit |
|---|---|---|
| `rune-theme-projectious@v1` (concept) | `spec/rune-theme-projectious/v1` | `9fa42de` |
| `rune-theme-architecture@v1` (architecture) | `spec/rune-theme-architecture/v1` | `5b8afa6` |
| `theme-foundation@v1` (feature) | `spec/theme-foundation/v1` | `0ee23a7` |

Both tracks start from `main` at `c374fc3`, which carries all three tags. Pins: Rune `834d403`,
Rust 1.99.1, brand `v3.0.2` (`b8b6b4e`).

### Scope

All of `theme-foundation@v1`: the root crate and `xtask`, the generator, `Appearance`,
`AppearanceChoice`, `ThemeOptions`, the core brand colours and radii, the focus ring, increased
contrast, appearance switching with kept state, coverage and contrast tests, `compatibility.toml`,
`scripts/check.sh`, two examples and the documentation page. Not in scope: everything the feature
assigns to RM-3, RM-4 and RM-5; any release (`TFN` scope note: "not released on its own").

Build settings from the measurements in `docs/discovery-report.md` are part of the skeleton:
`.cargo/config.toml` links aarch64 Linux through `scripts/cc-lld` (the toolchain's `rust-lld`), and
the `dev` profile builds dependencies without debug information and the crate with line tables
only. No specification rule covers or forbids them; `RKA-077` and `RKA-078` of rune-kit-extended
make the same choice.

### Cross-cutting invariants (SDD-021)

1. Brand colour literals appear only in `src/brand.rs`, which only the generator writes (`RTA-012`).
2. Only module `mapping` assigns `Kit` fields (`RTA-013`); `theme` only composes.
3. The public interface is exactly `interfaces.toml` `[[item]]` (`TFN-002`); nothing else is `pub`
   at the root, modules are private.
4. No `unsafe`, no panic path in the public interface, `missing_docs` is an error
   (`RTA-003`, `RTA-023`, `RTA-025`).
5. `src/` never uses `std::net`, `std::fs` or `std::process` (`RTA-030`); the generator in `xtask`
   may read and write only the four snapshot files and `src/brand.rs`, resolved from the current
   directory (`TFN-028`).
6. One Rune commit, defined once in the root `Cargo.toml`; default features off (`RTA-004`,
   `RTA-005`).
7. The theme holds no state; equal inputs give equal `Kit` values (`RTA-016`).

### Work packages and task graph (SDD-022, SDD-023)

```text
WP1 skeleton ──> WP2 generator ──> WP3 theme ──> WP4 coverage/contrast ──> WP6 checks, docs
                                       └──────> WP5 examples ──────────────┘
AT  acceptance tests (parallel to WP1–WP6, barrier until the integration loop passes)
```

| WP | Owner | Files (exclusive) | Requirements |
|---|---|---|---|
| WP1 Skeleton | implementation track | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, `scripts/cc-lld`, `.gitattributes`, `src/lib.rs`, `xtask/Cargo.toml` | TFN-001, TFN-003, RTA-001–006, RTA-010, RTA-011, RTA-037, RTA-039 |
| WP2 Generator | implementation track | `xtask/src/**`, `brand/**`, `src/brand.rs` | TFN-004, TFN-021–025, TFN-028, RTA-007–009, RTA-028, RTA-029, RTA-032, RTA-040 |
| WP3 Theme | implementation track | `src/appearance.rs`, `src/mapping.rs`, `src/theme.rs` | TFN-002, TFN-005–017, TFN-029, RTA-016–019, RTA-023–025, RTA-034, RTA-035, RTA-042 |
| WP4 Coverage and contrast | implementation track | `docs/token-coverage.toml`, `tests/coverage.rs`, `tests/contrast.rs`, `tests/source_scan.rs` | TFN-018–020, RTA-020–022, RTA-030, RTA-036 |
| WP5 Examples | implementation track | `examples/consumer-minimal.rs`, `examples/switch-cost.rs` | TFN-026, TFN-030 |
| WP6 Checks and docs | implementation track | `scripts/check.sh`, `compatibility.toml`, `docs-site/content/docs/getting-started.md`, `docs-site/content/docs/token-mapping.md`, `CHANGELOG.md`, `README.md` | TFN-027, TFN-031, RTA-026, RTA-027, RTA-044 |
| AT Acceptance tests | acceptance-test track | `tests/acceptance_*.rs`, `tests/acceptance/**` | TFN-003, TFN-005–020, TFN-022–026, TFN-028–031; journeys F1–F6 |
| INT Integration | primary session | phase branch, this note | all; SDD-037 loop |

Unit and component tests of WP1–WP6 are written test-first inside each package's files
(`SDD-036`). WP4's files are component tests of the implementation track; the acceptance-test track
writes its own, independent checks of the same requirements.

Branches (`GIT-007`): phase `feat/theme-foundation`; tracks `feat/theme-foundation-impl` and
`feat/theme-foundation-tests`, each in its own worktree. The acceptance-test track may build a
private signature-only stub from `interfaces.toml` to compile its tests; the stub is never committed.

### Agents and models (SDD-024, BUD-005, BUD-015)

| Role | Agent | Model | Why |
|---|---|---|---|
| Plan review | fresh sub-agent, no author reasoning | `claude-opus-5-5` (review model in `standards.toml`) | SDD-026, SDD-027 |
| Implementation track | one sub-agent for WP1–WP6, in sequence | `claude-opus-5-5` | One evolving model of the crate (BUD-017); `standards.toml` declares no cheaper model |
| Acceptance-test track | one fresh sub-agent | `claude-opus-5-5` | SDD-035 |
| Integration owner | primary session | `claude-opus-5-5` | SDD-034: sees both tracks, implements nothing |
| Conformance verification | fresh sub-agent after the loop | `claude-opus-5-5` | SDD section 8 |

At most two tracks run at once, plus the primary (BUD-005). Each worktree has its own target
directory (about 1.4 GB, cold build about 6 minutes).

### Integration checkpoints and rollback

1. After WP1: `cargo build` and `cargo tree` show one `rune` and one `rune-kit`.
2. After WP2: `cargo run -p xtask -- brand-tokens --check` passes; `brand.rs` is reproducible.
3. After WP3–WP5: the implementation track's own suite passes.
4. Integration loop (SDD-037): merge both tracks onto `feat/theme-foundation`, run the acceptance
   tests, classify each failure, repeat until all pass without skips.
5. `scripts/check.sh` passes on Linux in the container. macOS and Windows runs are a release
   gate (`RTA-031`), not a merge gate; the feature is not released.
6. The phase branch merges into `main` as one squash merge after owner approval (SDD-039, GIT-051).

Rollback: nothing on `main` changes before step 6; after it, one revert of the squash commit.

### Security, compatibility, documentation, roadmap

- Security: the generator is the only reader of files; size limit, no path arguments and the fixed
  error order cover the architecture's tampering and denial-of-service rows (`TFN-023`, `TFN-024`,
  `TFN-028`). The source scan enforces `RTA-030`. `cargo deny` runs once, because WP1 adds the first
  dependencies (`RTA-038`); the tool is installed locally into the container.
- Compatibility: version 0.1.0, `publish = false`, not released.
- Documentation: getting-started page (`TFN-027`), token-mapping page, `CHANGELOG.md`, this note.
- Roadmap: after plan approval a `chore/` PR sets RM-1 and RM-2 to `in_progress`; after the merge
  is verified another sets them to `done` (RMP-029).

### Traceability (SDD-020, SDD-030)

Verification methods: **AT** acceptance test (black box), **CT** component test of the
implementation track, **CHK** a check in `scripts/check.sh`, **REV** review, **VIS** visual check.

#### Feature `theme-foundation@v1`

| Requirement | WP | Verification | Class |
|---|---|---|---|
| TFN-001 | WP1 | CHK (metadata), REV | covered |
| TFN-002 | WP3 | AT (public items compile), CT, REV | covered |
| TFN-003 | WP1 | AT (consumer outside the workspace, `cargo tree -d`), CHK one-rune | covered |
| TFN-004 | WP2 | AT, CT | covered |
| TFN-005–009 | WP3 | AT, CT | covered |
| TFN-010–015 | WP3 | AT (fixture values, both `srgb_blend`, contrast, focus), CT | covered |
| TFN-016, TFN-017, TFN-029 | WP3 | AT (headless runtime: scroll, focus, scoped `with_kit`), CT | covered |
| TFN-018–020 | WP4 | AT, CT | covered |
| TFN-021–025, TFN-028 | WP2 | AT (generator command: every `[[error]]` cause, exit status, unchanged `brand.rs`), CT | covered |
| TFN-026 | WP5 | AT (compiles, contains no colour), VIS (run once with a window) | covered |
| TFN-027 | WP6 | REV, docs build | covered |
| TFN-030 | WP5 | AT (output format) | covered |
| TFN-031 | WP6 | AT, CHK compatibility | covered |

#### Architecture `rune-theme-architecture@v1`

| Requirement | WP | Verification | Class |
|---|---|---|---|
| RTA-001–006, RTA-010, RTA-011 | WP1, WP3 | CHK, REV | covered |
| RTA-007–009, RTA-028, RTA-029, RTA-032, RTA-040 | WP2 | CT, CHK brand-values | covered |
| RTA-012, RTA-013, RTA-019 | WP2, WP3 | CT (colour literal scan), REV | covered |
| RTA-016–018, RTA-023–025, RTA-034 (contrast part), RTA-035, RTA-042 | WP3 | AT, CT, CHK lint | covered |
| RTA-020–022, RTA-030, RTA-036 | WP4 | CT, AT | covered |
| RTA-026, RTA-027, RTA-037, RTA-039, RTA-044 | WP1, WP6 | CHK, REV | covered |
| RTA-038 | WP1 | `cargo deny` run, recorded here | covered |
| RTA-014 | all | REV: no placeholder modules | covered |
| RTA-015, RTA-041, RTA-043, RTA-033 | – | – | not applicable: Extended (RM-7), adapters and ledger (RM-3), code panels (RM-3) |
| RTA-034 (text size and preferences part) | – | – | not applicable: RM-5 |
| RTA-031, RTA-045 | – | – | not applicable: release gates; this feature is not released |

#### Concept `rune-theme-projectious@v1`

| Requirement | Class |
|---|---|
| RTP-001, RTP-003, RTP-004, RTP-005, RTP-006, RTP-010–012, RTP-014–016, RTP-018, RTP-022, RTP-023, RTP-027, RTP-030, RTP-034 | covered through the TFN and RTA rows above |
| RTP-007, RTP-017, RTP-031 | covered in part: the coverage list records origins and deviations for the fields this feature sets; completeness and owner approval belong to RM-3 and to a release |
| RTP-002, RTP-009, RTP-013 | covered by scope: no components, adapters or logos are added |
| RTP-008, RTP-024, RTP-036 | not applicable: Extended (RM-7, RM-11); `compatibility.toml` records "no Extended" |
| RTP-019, RTP-032 | not applicable: preferences (RM-5) |
| RTP-020, RTP-021, RTP-029, RTP-035 | not applicable: fonts and icons (RM-4), gallery (RM-6), code panels and ledger (RM-3) |
| RTP-025, RTP-026, RTP-028, RTP-033, RTP-037 | not applicable: release rules; no release in this cycle |

### Risks

| Risk | Effect | Response |
|---|---|---|
| A Rune field named in the fixture is not settable through the public interface | TFN-014 cannot be met | Stop, record a baseline change (SDD-041) |
| Cold Rune build in two worktrees | about 6 minutes each, 1.4 GB each | Accepted |
| The acceptance-test track cannot compile tests without the crate | Delayed feedback | Private stub from `interfaces.toml`, never committed |
| `brand.yaml` licence question in `docs/discovery-report.md` | The snapshot may need the owner's confirmation | Owner decides before WP2 merges |

### Open decisions for the owner

- RM-1 depends on RM-9, which is a report and has no specification, so it cannot become `done`
  under RMP-017 and RMP-025.
- The licence of the `brand.yaml` copy.

### Designated plan reviewer (SDD-028)

A fresh Claude Code sub-agent, model `claude-opus-5-5`, provider Anthropic. It receives the plan,
the three frozen specifications and the standards, but not the author's reasoning. At most 2 rounds
(BUD-008).

## 2026-12-20 Plan review, round 1

Reviewer as designated above. Usage: 144 459 tokens, 39 tool uses, 5 minutes 15 seconds
(BUD-020). Verdict: not ready. Two blocking findings (B1 missing documentation page, B2 tests and
generator acceptance tests without owner), seven important ones (I1 build cost, I2 branch names,
I3 information barrier, I4 report not on the baseline, I5 licence decision too late, I6 missing
configuration, I7 class labels) and six low ones. All three specification versions were confirmed
test-ready, and every Rune item the feature relies on was found public at `834d403`, which closes
the first risk of revision 1. Every finding is applied in revision 2 below; none is rejected.

## 2026-12-20 Plan (revision 2, replaces revision 1)

This entry corrects and replaces "Plan (revision 1, for review)". Baseline, scope and the seven
cross-cutting invariants of revision 1 stay as written there; everything else is restated here.

### Information barrier (SDD-034 to SDD-036)

While the barrier lasts, the implementation track does not read `docs/dev-notes/`, any file named
`acceptance*`, or the acceptance-test branch, and its brief contains no column "AT" of the matrix
below. The acceptance-test track does not read the implementation branch. The primary session
writes both briefs and is the only participant that sees both.

### Build settings

Measured with the prototype in the container (8 cores, aarch64 Linux): a one-line change took 246 s
until the tests ran with the system linker and full debug information, and 6.5 to 8 s with
`rust-lld` and little debug information. WP1 therefore adds `.cargo/config.toml`
(`[target.aarch64-unknown-linux-gnu] linker = "scripts/cc-lld.sh"`), the wrapper
`scripts/cc-lld.sh`, and `[profile.dev] debug = "line-tables-only"` with
`[profile.dev.package."*"] debug = false`. Details in `docs/discovery-report.md` (PR 6).

Feature sets, which decide how often Rune is compiled:

| Build | Rune features | When |
|---|---|---|
| Theme crate as a consumer sees it | `rune` and `rune-kit` with default features off (RTA-005) | `default-build` check |
| Tests and examples | dev-dependency `rune` with its default features, which include `headless` and the window | `cargo test`, `cargo build --examples`, clippy, doc |
| TFN-003 consumer | as a consumer | inside `/workspace` at `tests/consumer/` with an empty `[workspace]`, so it uses `.cargo/config.toml`, and the root `target/` |
| `switch-cost` in release | dev-dependency set, release profile | once, at checkpoint 5 |

Expected cold run of `scripts/check.sh`: about 15 to 25 minutes on this container (test build
about 6.5 minutes, plus the default-feature build and the check-mode builds of clippy and doc).
Warm run: under 1 minute. Checkpoint 1 measures both and records them here. Reference: the first
prototype build took 19 minutes (`rune-theme-architecture@v1` risk table).

### Requirement inventory (SDD-019)

| Class | Requirements | ISO/IEC 25010 |
|---|---|---|
| Public interface | TFN-002, TFN-005–010, TFN-029 | functional suitability: completeness |
| Brand values and contrast | TFN-011–015, TFN-018–020 | functional suitability: correctness; usability: accessibility |
| State during a change | TFN-016, TFN-017 | reliability: maturity |
| Generator and snapshot | TFN-004, TFN-021–025 | maintainability: modifiability |
| Security | TFN-028, RTA-030 | security: integrity |
| Compatibility | TFN-001, TFN-003, TFN-031 | compatibility: co-existence |
| Performance | TFN-030 | performance efficiency: time behaviour |
| Documentation and examples | TFN-026, TFN-027 | usability: learnability |
| Persistence, migration | none: nothing is stored, nothing exists to migrate | – |
| Concurrency | none: the theme holds no state; `KitTheme` takes a plain function | – |
| Failure behaviour | TFN-023, TFN-024: generator causes and exit status | reliability: fault tolerance |
| External dependencies | Rune `834d403`, brand `v3.0.2`, crates `yaml-rust2`, `serde`, `serde_json`, `toml`, `thiserror`, `sha2` | – |

### Work packages (SDD-022, SDD-023)

Each requirement has exactly one owning package. Files marked *coordinated* are owned by WP1 and
edited by later packages of the same track in order; no other agent writes them.

| WP | Files | Owned requirements | Reviewer |
|---|---|---|---|
| WP1 Skeleton | `Cargo.toml`*, `Cargo.lock`*, `rust-toolchain.toml`, `.cargo/config.toml`, `scripts/cc-lld.sh`, `.gitattributes`, `clippy.toml`, `deny.toml`, `src/lib.rs`*, `xtask/Cargo.toml`*, `standards.toml` (`languages` adds `"rust"`) | TFN-001, RTA-001–006, RTA-010, RTA-014, RTA-015, RTA-037, RTA-038, RTA-039 | integration owner |
| WP2 Generator | `xtask/src/**`, `brand/**`, `src/brand.rs` | TFN-004, TFN-021–025, TFN-028, RTA-007–009, RTA-028, RTA-029, RTA-032, RTA-040 | integration owner |
| WP3 Theme | `src/appearance.rs`, `src/mapping.rs`, `src/theme.rs` | TFN-002, TFN-005–017, TFN-029, RTA-016–019, RTA-023–025, RTA-034 (contrast part), RTA-035 | integration owner |
| WP4 Structure, coverage and contrast tests | `docs/token-coverage.toml`, `tests/coverage.rs`, `tests/contrast.rs`, `tests/isolation.rs`, `tests/source_scan.rs` | TFN-018–020, RTA-011, RTA-012, RTA-013, RTA-020–022, RTA-030, RTA-036, RTA-042 | integration owner |
| WP5 Examples | `examples/consumer-minimal.rs`, `examples/switch-cost.rs`, `tests/consumer/**` | TFN-003, TFN-026, TFN-030 | integration owner |
| WP6 Checks and documentation | `scripts/check.sh`, `compatibility.toml`, `docs-site/content/docs/getting-started.md`, `appearances.md`, `token-mapping.md`, `CHANGELOG.md`, `README.md`, `CONTRIBUTING.md`, `AGENTS.md` (About section) | TFN-027, TFN-031, RTA-026, RTA-027, RTA-044 | integration owner |
| AT Acceptance tests | `tests/acceptance_*.rs`, `tests/acceptance/**`, `xtask/tests/acceptance_*.rs` | verifies TFN-002–031 and journeys F1–F6; owns no requirement | integration owner, against the contract only |
| INT Integration | phase branch, this note | SDD-037 loop | conformance verifier |

`tests/source_scan.rs` checks: module dependencies against `interfaces.toml` `[[module]]` (RTA-011);
colour literals only in `src/brand.rs` (RTA-012); `Kit` fields assigned only in `src/mapping.rs`
(RTA-013); no `std::net`, `std::fs` or `std::process` in `src/` (RTA-030). `tests/isolation.rs`
checks that no colour of another appearance appears in a `Kit` (RTA-042). The component-ledger
test (RTA-043) waits for RM-3.

Acceptance tests of the generator live in `xtask/tests/` because only a test of the `xtask` package
gets `CARGO_BIN_EXE_xtask`. Each test runs the program in a temporary copy of the files it needs,
because the generator works on the current directory (TFN-028). Dev-dependencies are limited to
the catalogue: `toml`, and features of the existing `rune` dependency. The acceptance-test track
may build a private signature-only stub from `interfaces.toml` to compile its tests; the stub is
never committed.

### Branches (GIT-007, GIT-013, GIT-034)

Phase `feat/7-rm-1-working-crate`; tracks `feat/7-rm-1-working-crate-impl` and
`feat/7-rm-1-working-crate-tests`, each in its own worktree with its own `target/`. Issue 7 tracks
the phase. This plan lives on `chore/rm-1-plan`.

### Agents and models (SDD-024, BUD-005, BUD-015)

Unchanged from revision 1: one implementation sub-agent for WP1–WP6 in order, one fresh
acceptance-test sub-agent, both `claude-opus-5-5` (the only model `standards.toml` declares), the
primary session as integration owner, and a fresh conformance verifier after the loop. At most two
sub-agents run at once.

### Integration checkpoints and rollback

1. After WP1: `cargo build`, and `cargo tree -d` shows one `rune` and one `rune-kit`. Cold and warm
   times of `scripts/check.sh` recorded here.
2. After WP2: `cargo run -p xtask -- brand-tokens --check` passes; two runs give identical bytes.
3. After WP3–WP5: the implementation track's own suite and `scripts/check.sh` pass.
4. Integration loop (SDD-037): plain-merge both tracks into the phase branch, run the acceptance
   tests, classify each failure, repeat until all pass without skips. `switch-cost` output format is
   checked in the dev profile by the acceptance tests.
5. Integration owner: `scripts/check.sh` on Linux; `cargo run --release --example switch-cost`
   once, result recorded here; the visual check of `consumer-minimal` (TFN-026) in each appearance
   through Rune's headless capture, with the images in the pull request for the owner. If capture is
   not possible at the pin, the owner runs the example once on a machine with a display.
6. Conformance verification against the same baseline (SDD section 8), then owner approval, then one
   squash merge of the phase branch (SDD-039). The pull request carries `Spec: theme-foundation@v1`
   and `Spec: rune-theme-architecture@v1` (SPL-039).

Rollback: nothing on `main` changes before step 6; after it, one revert of the squash commit.

### Security, compatibility, documentation, roadmap

- Security: as revision 1. `cargo deny` with `deny.toml` holding the licence rows of SSC-008 runs
  once at checkpoint 3, because WP1 adds the first dependencies (RTA-038). The tool must come from
  the container configuration, not a hand install (VER-028); see the open decisions.
- Roadmap: after approval, a `chore/` pull request sets RM-1 and RM-2 to `in_progress`; after the
  merge is verified, another sets them to `done` with `devNote: docs/dev-notes/RM-1-working-crate.md`
  (RMP-018, RMP-029).

### Traceability (SDD-020, SDD-030)

Methods: **AT** acceptance test, **CT** component or unit test of the implementation track, **CHK**
a check in `scripts/check.sh`, **REV** review, **VIS** visual check. Classes are those of SDD-030.

#### `theme-foundation@v1`

| Requirement | Method | Class |
|---|---|---|
| TFN-001 | CHK (package metadata), REV | covered |
| TFN-002 | AT, CT: `cargo doc` item list equals `[[item]]`, with derives, `const fn` and `#[non_exhaustive]` | covered |
| TFN-003 | AT, CHK one-rune | covered |
| TFN-004 | AT, CT | covered |
| TFN-005–015 | AT, CT | covered |
| TFN-016, TFN-017, TFN-029 | AT (headless runtime), CT | covered |
| TFN-018–020 | AT, CT | covered |
| TFN-021 | AT, CT | blocked by an unresolved decision: licence of the `brand.yaml` copy, decided at plan approval |
| TFN-022–025, TFN-028 | AT (every `[[error]]` cause, exit status, `brand.rs` unchanged), CT | covered |
| TFN-026 | AT (compiles, no colour literal), VIS | covered |
| TFN-027 | REV, docs build | covered |
| TFN-030 | AT (output format, dev profile); release run at checkpoint 5 | covered |
| TFN-031 | AT, CHK compatibility | covered |

#### `rune-theme-architecture@v1`

| Requirement | Method | Class |
|---|---|---|
| RTA-001–006, RTA-010, RTA-015, RTA-037, RTA-039 | CHK (default-build, one-rune, lint), REV | covered; RTA-015 through the one-rune check, which fails if `rune-kit-extended` appears |
| RTA-007–009, RTA-028, RTA-029, RTA-032, RTA-040 | CT, CHK brand-values | covered; RTA-007 and RTA-040 blocked with TFN-021 |
| RTA-011–013, RTA-030 | CT (`tests/source_scan.rs`) | covered |
| RTA-014 | REV: no placeholder modules | covered |
| RTA-016–019, RTA-023–025, RTA-035 | AT, CT, CHK lint and doc | covered |
| RTA-034 | AT, CT | covered for contrast; text size and preferences deferred with explicit authority (feature scope note, RM-5) |
| RTA-020–022, RTA-036, RTA-042 | CT, AT | covered |
| RTA-026, RTA-027, RTA-044 | CHK | covered |
| RTA-038 | `cargo deny` at checkpoint 3 | covered once the tool decision is made |
| RTA-033, RTA-041, RTA-043 | – | deferred with explicit authority: module `added_by` entries in `rune-theme-architecture@v1` `interfaces.toml` (RM-3) |
| RTA-031, RTA-045 | – | deferred with explicit authority: release gates; the feature is "not released on its own" |

#### `rune-theme-projectious@v1`

| Requirement | Through | Class |
|---|---|---|
| RTP-001 | TFN-010, TFN-014 | covered |
| RTP-002 | scope; REV | covered |
| RTP-003 | TFN-001, RTA-010 | covered |
| RTP-004 | TFN-010, RTA-001 | covered |
| RTP-005 | TFN-005 | covered |
| RTP-006 | TFN-004, RTA-028, RTA-040 | covered (blocked with TFN-021) |
| RTP-007, RTP-017, RTP-031 | TFN-018, TFN-020, RTA-020, RTA-036 | covered for the fields this feature sets; the rest deferred with explicit authority (feature scope note, RM-3, release) |
| RTP-009, RTP-013 | REV: no component, adapter or logo is added | covered |
| RTP-010 | RTA-001 | covered |
| RTP-011, RTP-012 | REV: no override interface (TFN-002) | covered |
| RTP-014, RTP-015 | TFN-007 | covered |
| RTP-016 | TFN-016, TFN-017 | covered |
| RTP-018, RTP-030 | TFN-015, TFN-019, RTA-022 | covered |
| RTP-022 | RTA-009, RTA-026 | covered |
| RTP-023 | RTA-004, TFN-031 | covered |
| RTP-024 | TFN-031, RTA-044 | covered for the compatibility record; the shared Extended revision deferred with explicit authority (RM-7) |
| RTP-027 | RTA-030 | covered |
| RTP-034 | TFN-010, TFN-029 | covered |
| RTP-008, RTP-036 | – | deferred with explicit authority: RM-7, RM-11 |
| RTP-019, RTP-032 | – | deferred with explicit authority: RM-5 |
| RTP-020, RTP-021, RTP-029, RTP-035 | – | deferred with explicit authority: RM-4, RM-6, RM-3 |
| RTP-025, RTP-026, RTP-028, RTP-033, RTP-037 | – | deferred with explicit authority: release rules; no release in this cycle |

### Risks

| Risk | Effect | Response |
|---|---|---|
| Several cold Rune builds per worktree | 15 to 25 minutes before the first full check | Measured at checkpoint 1; feature sets above keep the number fixed |
| Acceptance tests cannot compile without the crate | Delayed feedback | Private stub from `interfaces.toml`, never committed |
| Headless capture not available for the visual check | Manual step for the owner | Fallback named in checkpoint 5 |

### Decisions needed from the owner before the tracks start (SDD-017)

1. Merge PR 6 (`docs/discovery-report.md`), which this plan cites.
2. Confirm that the MIT terms of the brand's `LICENSE.md` §3 cover the copy of `src/data/brand.yaml`
   in `brand/`. Until then TFN-021, RTA-007 and RTA-040 are blocked.
3. How `cargo-deny` gets into the container: the aibox Rust add-on offers `cargo-audit` but not
   `cargo-deny`. Proposal: `post_create_command = "cargo install --locked cargo-deny"` in
   `aibox.toml`, followed by a container rebuild.
4. RM-9 has no specification, so under RMP-017 and RMP-025 it can never become `in_progress` or
   `done`, and RM-1 depends on it. Proposal: set RM-9 to `cancelled` with the rationale "delivered
   as documentation, `docs/discovery-report.md`", and remove it from RM-1's dependencies. This does
   not block starting RM-1, because RM-1 stays `planned` until approval.
5. Approve this plan revision.

## 2026-12-21 Plan review, round 2, and corrections to revision 2

Reviewer as designated. Usage: 160 825 tokens, 4 tool uses, 1 minute 8 seconds (BUD-020). Verdict:
ready for owner approval. All round-1 findings were resolved, except I4 in part. There are seven new
findings, all applied below; this was the last round (BUD-008). This entry corrects "Plan
(revision 2, replaces revision 1)" in these points only:

- **N1.** The discovery report is in PR 8. PR 6 closed when its branch was renamed to the `chore/`
  prefix. Every mention of "PR 6" in revision 2 means PR 8.
- **N3.** Both tracks start from the `main` commit after PR 8 merges, not from `c374fc3`. That commit
  still carries all three specification tags (SDD-032).
- **N4.** The TFN-003 consumer in `tests/consumer/` builds with `CARGO_TARGET_DIR` set to the root
  `target/`. Its lock file is seeded from the root `Cargo.lock`, so it reuses the compiled Rune.
- **N5.** The class of RTA-038 is "blocked by an unresolved decision (decision 3)".
- **N6.** At checkpoint 1, the implementation track also measures a narrower set of dev-dependency
  features: `headless` plus the window features that `consumer-minimal` needs. It keeps the faster
  set that compiles everything, and records the choice here.
- **N7.** The pull request carries `Spec: rune-theme-projectious@v1`,
  `Spec: rune-theme-architecture@v1` and `Spec: theme-foundation@v1`.

### Decisions needed from the owner before the tracks start (replaces the list in revision 2)

1. Merge PR 8 (`docs/discovery-report.md`).
2. Confirm that the MIT terms of the brand's `LICENSE.md` §3 cover the copy of `src/data/brand.yaml`
   in `brand/`. Until then, TFN-021, RTA-007 and RTA-040 are blocked.
3. How `cargo-deny` gets into the container. The aibox Rust add-on offers `cargo-audit`, but not
   `cargo-deny`. Proposal: in `aibox.toml`, set
   `post_create_command = "cargo install --locked cargo-deny --version 0.22.3"`, then rebuild the
   container.
4. How RM-9 is recorded. RM-9 has no specification, so under RMP-017 and RMP-025 it can never
   become `in_progress` or `done`, yet RM-1 depends on it. The options:
   a. Treat RM-9 as a report outside the spec-driven cycle, so RMP-017 does not apply. Set it to
      `done` with `devNote: docs/discovery-report.md` once PR 8 merges; RM-1 keeps the dependency.
   b. Cancel RM-9 with the rationale "superseded: the report is part of RM-1's evidence", and remove
      it from RM-1's dependencies.
5. Approve this plan: revision 2 with these corrections. That includes two settings changes in WP1:
   `"rust"` added to `languages` in `standards.toml`, and the licence policy in `deny.toml` (the
   allowed rows of SSC-008).

## 2026-12-22 Owner decisions and plan approval

The owner decided in the agent conversation on 2026-12-22. The numbers are those of the list in
"2026-12-21 Plan review, round 2, and corrections to revision 2".

1. PR 8 is merged as `23002e3`. Both tracks start from that commit or a later one on `main` (N3).
2. The MIT terms of the brand's `LICENSE.md` §3 cover the copy of `src/data/brand.yaml` in `brand/`.
   TFN-021, RTA-007 and RTA-040 are no longer blocked.
3. `cargo-deny` 0.22.3 is installed through `post_create_command` in `aibox.toml`. RTA-038 stays
   blocked until the owner has rebuilt the container.
4. The owner chose option a, but it cannot be applied. The roadmap schema requires `specs` for
   `done` and a `devNote` under `docs/dev-notes/`; the report has no specification. RM-9 stays
   `planned` until the owner decides again. RM-1 cannot become `in_progress` before that.
5. The plan is approved: revision 2 with the corrections of 2026-12-21, including `"rust"` in
   `standards.toml` and the licence policy in `deny.toml`. Both changes belong to WP1.

The owner also accepted ADR-0001, ADR-0002 and ADR-0003.

RM-1 and RM-2 stay `planned`: implementation has not started.

## 2026-12-22 RM-9 cancelled, correction to the decisions of the same day

This replaces point 4 of "2026-12-22 Owner decisions and plan approval". The owner chose option b:
RM-9 is `cancelled` as superseded, because the report is part of RM-1's evidence, and RM-1 no longer
depends on it. The report stays in `docs/discovery-report.md`.

## 2026-12-24 Kitchen sink, complete Kit values, and Rune of rune-kit-extended

The owner asked on 2026-12-23 for the latest release of rune-kit-extended, a finished theme, and a
kitchen sink of all standard components to try on a Mac. Branch: `feat/7-kitchen-sink`, on the phase
branch, the tests branch and the demo branch.

- **rune-kit-extended has no release** (`main` at `af17f93`, only `spec/*` tags). Rune first moved to the revision
  that it pinned, `24916ef`, because both repositories must use the same one (`RTP-024`).
- **Its `design-layer@v1`** was frozen on 2026-12-23 and has no code yet. It defines the types that
  Rune's `Kit` lacks (spacing, levels, states, density). Our values for them follow with RM-7. Its rule for
  Rune's own controls applies now: an edge of at least 3 to 1.
- **`theme-foundation@v2`** was a draft without approval at that point; the approval is below. It covers what this branch
  assigns beyond v1, including parts planned for RM-10 (type, sizes, shadows, motion) and RM-4 (fonts). The
  acceptance tests now read v2; the same agent changed code and tests, so the information barrier of
  SDD-034 was not kept for v2.
- **Fonts:** Rune reads the brand's WOFF2 files only with its feature `woff2`, and drops them with a log
  line otherwise. The file of Source Sans 3 has the family name "Source Sans 3 ExtraLight", which
  `FAMILIES` names. The brand's IBM Plex Mono 500 is another family for Rune, so it is left out.
- **Kitchen sink:** a copy of Rune's `examples/kit-gallery` (MIT) with the changes listed in its README,
  because that crate fixes its theme and cannot be given another.
- **Crash on the owner's Mac:** the kitchen sink stopped after 80 s with "index out of bounds" in Rune's
  `paint/build.rs`. At rest, Rune `24916ef` compacts its element slots and keeps the old paint order. Rune fixed
  that in `a29d16a1a` (#11762). The tests `switching_stories_keeps_running_*` reproduce the panic. For a few
  commits only the demo used a later Rune (`60692252`).
- **Rune moves to `6e57ad7`** for the theme, the demo and v2. The owner decided on 2026-12-24 that both repositories
  leave `24916ef`. rune-kit-extended had already moved on its branch `feat/e1`, so this repository takes the same
  revision (`RTP-024`, ADR-0003). Its `main` still names `24916ef` until that branch is merged.
- **Approval:** the owner approved `theme-foundation@v2` and the implementation on 2026-12-24 in the
  conversation with the agent. After the second check the owner approved the final content, with the three points named in
  pull request #13. v2 is frozen as `0ef9191`, tag `spec/theme-foundation/v2`.
- **Reviews of v2 and of the implementation** by two agents that had written neither. They found 9 blocking points
  in the draft and 5 in the implementation, and no wrong value in the theme. Applied: v2 states shadows, motion,
  type and button sizes as tables; the fonts and the control heights belong to the brand snapshot and their hashes
  and sources are checked; new contrast pairs and deviations; tests for all of it in `tests/acceptance/look.rs`.
- **Second check** by a third agent that had written neither: no wrong ratio, hash or table value. It found three
  points in v2, all applied: hover now runs for the brand's 200 ms instead of 100, the reason for the white slider
  knob names the theme's own choice, and F3.6 names the texts that each font really has. No test registers the
  fonts and checks their family names yet; the names were read from the files once. That belongs to RM-4.
- **Outline buttons** keep the brand's quiet border. Rune draws them in `c.border_muted`, together with
  dividers and table rules, and a stronger colour would make all of those heavier. v2 records the deviation.
- **Traceability of v2:** TFN-015, TFN-032 and TFN-033 through `tests/acceptance/look.rs`; TFN-021, TFN-024 and TFN-025 for
  fonts and heights through `xtask/tests/`. RTP-020 is covered except for the report of a font that could not
  be registered, which v2 assigns to RM-4.
- **Kitchen sink as a website:** the owner saw the first version on a Mac and asked for room for the window buttons,
  pages with subpages, sizes as in a browser, and components together on a form. The header is now the window's
  title bar (`App::titlebar`, `Cx::chrome_insets`), `pages.rs` puts every example on a page, the view starts at
  115 %, and `stories/screens.rs` has a form, settings, a dashboard and an article.
- **Tabler Icons** are the brand's only icon library. The kitchen sink has a selection of version 3.61.0 with the
  brand's 1.5 unit stroke. The theme itself gets its icons with RM-4.
- **`cargo deny` 0.22.3** `check licenses sources advisories`: passes, with the exception for `unicode-ident`.
