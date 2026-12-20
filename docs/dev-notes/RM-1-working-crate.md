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
