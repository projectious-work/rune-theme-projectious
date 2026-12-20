# rune-theme-architecture: requirements (architecture, v1)

Normative, *EARS* style. IDs `RTA-NNN` are unique in this slug and never reused. Basis:
`rune-theme-projectious@v1` (`RTP-NNN`). Sections follow *arc42*; diagrams are *C4* views in
`diagrams/`. `interfaces.toml` defines the containers, modules and checks that this file names.

Terms: **Kit**, **KitTheme** and **KitEnv** are types of Rune Kit. A `KitTheme` is a function from a
window's environment (`KitEnv`) to the values (`Kit`) its components read. **Snapshot** is the copy
of the brand's token export stored in this repository. **Consumer** is an application that depends
on the theme crate.

## Quality goals (arc42 §1)

Ranked; each is an *ISO/IEC 25010* characteristic with a *Quality Attribute Scenario*.

| Rank | Goal | Scenario |
|---|---|---|
| 1 | Functional correctness: brand fidelity | A value in the generated code differs from the pinned brand release. The local gate runs. It fails and names the stale file. |
| 2 | Modifiability: cheap upgrades | The brand publishes a release that changes colours but not the export's structure. A maintainer adopts it by replacing the snapshot and its recorded identity, then regenerating. No mapping code changes. |
| 3 | Analysability: one place per answer | A developer asks why a component shows a colour. Reading the mapping module and the coverage list answers it, without reading another module. |

## Constraints (arc42 §2)

- **RTA-001** The crate SHALL use only public interfaces of Rune and Rune Kit, without a fork, patch
  or copied source.
- **RTA-002** All Rust code SHALL use edition 2024 and the toolchain pinned in `rust-toolchain.toml`.
- **RTA-003** All crates in this repository SHALL forbid `unsafe` code.
- **RTA-004** The repository SHALL depend on `rune` and `rune-kit` by one full commit hash of
  `https://github.com/anomalyco/rune`, defined once in the root `Cargo.toml` (`ADR-0003`). The first
  hash is `834d403ecb1afe59c8ede55881e1de23bc844483`.
- **RTA-005** The theme crate SHALL turn off the default features of `rune` and `rune-kit`, so that it
  does not add optional Rune features to a consumer. Tests and the gallery may turn features on.

## Context and scope (arc42 §3)

See `diagrams/context.md`.

- **RTA-006** A consumer SHALL depend on this crate, and this crate SHALL NOT depend on any
  application. `rune-kit-extended` SHALL NOT be changed to depend on this crate.
- **RTA-007** The only contact with the brand repository SHALL be a maintainer copying its token
  export from a tagged release into the snapshot.

## Solution strategy (arc42 §4)

- **RTA-008** The structure SHALL be a one-way pipeline (`ADR-0001`): snapshot, generator, generated
  constants, mapping, theme. A later stage never changes an earlier one.
- **RTA-009** Brand values SHALL be generated into Rust source that is committed and reviewed
  (`ADR-0002`). Building the theme crate SHALL NOT run the generator or a build script.

## Building blocks (arc42 §5)

See `diagrams/containers.md`.

- **RTA-010** The repository SHALL be a Cargo workspace with the members `crates/rune-theme-projectious`
  (the theme crate) and `crates/brand-tokens` (the generator). The gallery is added as
  `crates/gallery` by its feature. Only the theme crate is for consumers; the others set
  `publish = false`.
- **RTA-011** The theme crate SHALL consist of the modules listed in `interfaces.toml` with the
  dependencies given there, and no others. Module dependencies SHALL have no cycle.
- **RTA-012** Module `brand` SHALL be the only place in hand-written or generated Rust code of the theme
  crate that contains a brand value as a literal.
- **RTA-013** Module `mapping` SHALL be the only place that assigns values to `Kit` fields.
- **RTA-014** Modules for later features (`preferences`, `fonts`, `icons`, `extended`) SHALL be added
  by the feature that needs them, not as empty placeholders.
- **RTA-015** Support for `rune-kit-extended` SHALL be the Cargo feature `extended`, off by default.
  While it is off, `rune-kit-extended` SHALL NOT be in the consumer's dependency tree.

## Runtime view (arc42 §6)

See `diagrams/appearance-change.md`.

- **RTA-016** The theme SHALL be delivered as a `KitTheme` that builds each `Kit` from the environment
  Rune passes to it. It SHALL give equal values for equal inputs and keep no mutable state.
- **RTA-017** The consumer SHALL own the appearance choice and the user's preferences. The crate SHALL
  offer them as plain values and SHALL NOT save them.
- **RTA-018** When the choice changes, the consumer SHALL replace only its `KitTheme`. The crate SHALL
  hold no application state, so that Rune keeps the element state it identifies by key.

## Crosscutting rules (arc42 §8)

- **RTA-019** The mapping SHALL assign a brand value by its purpose, not because names are alike.
- **RTA-020** Every field of `Kit`, including the fields of its nested groups, SHALL be in exactly one
  class of the coverage list: `brand` (a brand value), `derived` (a rule produced it) or `deviation`
  (the result breaks a brand rule or a contrast minimum). A `derived` entry SHALL state its rule; a
  `deviation` entry SHALL state its reason and its effect on users. The list SHALL be a
  machine-readable file, `docs/token-coverage.toml`.
- **RTA-021** If Rune adds, removes or renames a `Kit` field, the local gate SHALL fail until the
  coverage list is updated.
- **RTA-022** Every text and control pair that a feature assigns SHALL have an automated contrast test
  with the *WCAG 2.2* formula: at least 4.5:1 for text and at least 3:1 for a control part or focus
  indicator. A pair below the minimum SHALL be a `deviation` with its measured ratio.
- **RTA-023** The public interface SHALL NOT panic for any input its types allow. Errors in the
  snapshot are found by the generator, not at run time.
- **RTA-024** Public types that may gain variants or fields SHALL be `#[non_exhaustive]`.
- **RTA-025** Every public item SHALL have documentation; the compiler's `missing_docs` lint SHALL be
  an error.

## Checks (arc42 §8, fitness functions)

- **RTA-026** `scripts/check.sh` SHALL run the checks listed in `interfaces.toml` and exit with a
  status other than 0 if one fails. It SHALL work without a network once the dependencies and the
  toolchain are present.
- **RTA-027** Automated tests SHALL use Rune's headless runtime; no check in `scripts/check.sh` SHALL
  need a display or a GPU.
- **RTA-031** Before a release, `scripts/check.sh` SHALL have passed on macOS, Linux and Windows
  (`RTP-028`) for the commit to be released, and the owner SHALL have approved that commit's coverage
  list (`RTP-031`). The release record names both.

## Decisions (arc42 §9)

`ADR-0001` structure, `ADR-0002` brand values, `ADR-0003` Rune revision, in `docs/adrs/`.

## Risks and technical debt (arc42 §11)

| Risk | Consequence | Handling |
|---|---|---|
| Rune is at version 0.0.1 and has no stability promise | An upgrade can break the mapping | Exact revision (`RTA-004`); `RTA-021` finds changed fields |
| A consumer uses another Rune revision | Cargo builds two Rune copies; their types do not match, and compilation fails | The documentation names the revision; `RTP-026` makes a change breaking |
| `rune-kit-extended` moves to another revision | Feature `extended` does not compile | Both repositories change the revision together (`RTP-024`) |
| `KitEnv` distinguishes only light and dark | Deep Dark cannot follow a system setting | Explicit choice (`RTP-015`, `RTA-017`) |
| Rune uses springs; the brand defines durations | Some motion cannot match exactly | `deviation` in the coverage list |
| This repository's container runs Linux only | macOS and Windows results need a person with such a machine | `RTA-031` requires them only before a release |
| Rune takes a long time to compile for the first time | Slow first check | The gate compiles one Rune configuration where possible |

## Security and data

- **Surfaces and trust boundaries:** the crate's public functions, called inside the consumer's
  process; and the generator, run by a maintainer on the snapshot. There is no network listener.
  Boundary 1: brand repository to snapshot, crossed by a reviewed commit. Boundary 2: Rune repository
  to this workspace, crossed by a pinned hash.
- **STRIDE threat model:**

| Threat | Scenario | Mitigation | Residual |
|---|---|---|---|
| Spoofing | The snapshot comes from somewhere other than the brand release | `RTA-028`; the reviewer compares the hash with the tagged file | A compromised brand repository |
| Tampering | Generated values or the snapshot are edited by hand | `RTA-028`, `RTA-029` | A change to both files and the hash is visible in review |
| Tampering | A dependency is replaced | Full commit hash (`RTA-004`), committed `Cargo.lock` | The content of the pinned Rune revision is trusted |
| Repudiation | It is unclear who changed a value | Git history; owner approval (`GIT-058`) | None known |
| Information disclosure | The theme leaks application data | It receives only `KitEnv` and plain choices; `RTA-030` | None known |
| Denial of service | A crafted snapshot stalls the generator | `RTA-029` size limit | Affects only the maintainer's machine |
| Elevation of privilege | A snapshot value is executed as code | `RTA-029` accepts only checked value formats | None known |

- **RTA-028** The snapshot's source tag, source commit, source path and SHA-256 SHALL be recorded beside
  it. If the snapshot does not match the recorded SHA-256, the generator SHALL fail and write nothing.
- **RTA-029** The generator SHALL refuse a snapshot larger than 1 MiB and any value that does not have
  the format its field requires. It SHALL write only its generated file.
- **RTA-030** The theme crate SHALL NOT use the standard library's network, file system or process
  modules.
- **Data:** brand values, fonts, icons, source code; class public. `KitEnv` holds display settings of
  the user's system; the crate uses them in memory and never stores or sends them.
- **Retention and deletion:** no data store besides the Git repository.
- **Secrets, authentication, authorization:** none. Repository write access and the owner's merge
  approval control changes. There are no tenants.
- **Cryptography:** SHA-256 to identify the snapshot (`SDC-018`, hashing row); nothing else.
- **Rule IDs that do not apply** (`PRF-036`): `SDC-017`, no network connection; `SDC-020` and
  `SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
