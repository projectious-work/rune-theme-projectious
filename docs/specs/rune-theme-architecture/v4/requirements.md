# rune-theme-architecture: requirements (architecture, v4)

Normative, *EARS* style. IDs `RTA-NNN` are unique in this slug and never reused. Basis:
`rune-theme-projectious@v4` (`RTP-NNN`). Sections follow *arc42*; diagrams are *C4* views in
`diagrams/`. `interfaces.toml` defines the containers, modules and checks that this file names.

Terms: **Kit**, **KitTheme** and **KitEnv** are types of Rune Kit. A `KitTheme` is a function from a
window's environment (`KitEnv`) to the values (`Kit`) its components read. **Snapshot** is the set of
files in `brand/` that are copied unchanged from one brand release and, from RM-4, from one Tabler
release. **Supplement** is the file
`brand/supplement.toml` with brand values that the release states only in prose or CSS. **Consumer** is an application that depends
on the theme crate. **Component library** is a crate with components beyond Rune Kit, for example `rune-kit-extended`.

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
- **RTA-002** All Rust code SHALL use edition 2024 and the toolchain pinned in `rust-toolchain.toml`,
  first Rust 1.99.1, which the pinned Rune revision uses.
- **RTA-003** All crates in this repository SHALL forbid `unsafe` code.
- **RTA-004** The repository SHALL depend on `rune` and `rune-kit` by one full commit hash of
  `https://github.com/anomalyco/rune`, defined once in the root `Cargo.toml` (`ADR-0003`). The
  hash is `6e57ad774e94b3409cd24ba138678b43e7e9ff5a`.
- **RTA-005** The theme crate SHALL turn off the default features of `rune` and `rune-kit`, so that it
  does not add optional Rune features to a consumer. Tests and the gallery may turn features on.

## Context and scope (arc42 §3)

See `diagrams/context.toml`.

- **RTA-006** A consumer SHALL depend on this crate, and this crate SHALL NOT depend on any
  application. A component library MAY depend on this crate.
- **RTA-046** This crate SHALL NOT depend on a component library, neither optionally nor for its tests, its examples or
  the demo in `demo/`, and SHALL NOT name one in its source (`ADR-0004`).
- **RTA-007** The only contact with the brand repository SHALL be a maintainer copying files from one
  tagged release into the snapshot: the structured source `src/data/brand.yaml`, the token export for
  the cross-check, and for RM-4 the fonts with their licences.
  Tabler icons come from a tagged Tabler release in the same way.

## Solution strategy (arc42 §4)

- **RTA-008** The structure SHALL be a one-way pipeline (`ADR-0001`): snapshot, generator, generated
  constants, mapping, theme. A later stage never changes an earlier one.
- **RTA-040** The generator SHALL read brand values from `brand.yaml`. For each value that the token
  export also contains, it SHALL compare the two and fail on any difference (`ADR-0002`).
- **RTA-032** A brand value that `brand.yaml` lacks SHALL be entered in the supplement with the path
  and line of its source in the same brand release. The generator SHALL treat it like `brand.yaml`. Conversions, such as
  from CSS pixels to Rune's units, SHALL also be recorded there, not in the mapping.
- **RTA-009** Brand values SHALL be generated into Rust source that is committed and reviewed
  (`ADR-0002`). Building the theme crate SHALL NOT run the generator or a build script.

## Building blocks (arc42 §5)

See `diagrams/containers.toml` and `diagrams/modules.toml`.

- **RTA-010** The repository root SHALL be the theme crate and a Cargo workspace whose only other
  member is `xtask`, the development tool that holds the generator (`publish = false`). The minimal
  consumer and the measurement SHALL be examples of the theme crate, so they add no package. The gallery SHALL be an
  application of its own in `demo/`, outside the workspace and with its own lock file, because it needs parts of Rune
  that the theme does not. Only the theme crate is for consumers.
- **RTA-011** The theme crate SHALL consist of the modules listed in `interfaces.toml` with the
  dependencies given there, and no others. Module dependencies SHALL have no cycle.
- **RTA-012** Module `brand` SHALL be the only place in hand-written or generated Rust code of the theme
  crate that contains a brand value as a literal. A test checks this for colours;
  review checks it for numbers.
- **RTA-013** Module `mapping` SHALL be the only place that assigns values to `Kit` fields.
- **RTA-041** Module `adapters` SHALL hold the thin adapters of `RTP-009`. An adapter SHALL take a `Kit`
  and return the settings of a Rune component's public interface. It SHALL NOT handle
  input, keep state or draw anything itself.
- **RTA-033** A code or terminal panel takes its surface from `Kit` and its token colours from Rune's
  `SyntaxTheme` or `AnsiPalette`. The crate SHALL supply all three: a panel `KitTheme`, built by
  `mapping` and offered by `theme`, which the consumer applies around the panel; and the two colour
  sets, from `code`. All SHALL be dark in every appearance unless the consumer chooses the brand's
  light variant (`RTP-029`). The terminal palette SHALL need
  the Cargo feature `terminal`, off by default, which turns on `ansi-log` of `rune-kit`.
- **RTA-014** Modules for later features (`code`, `preferences`, `fonts`, `icons`, `adapters`, `values`) SHALL be added
  by the feature that needs them, not as empty placeholders.
- **RTA-047** Module `values` SHALL offer the brand's values that no `Kit` field holds, for a given appearance, as
  numbers and types of `rune` only. It SHALL need no Cargo feature, and it SHALL NOT change a `Kit`. Which value fits
  which token of a component library is the library's decision or the consumer's.

## Runtime view (arc42 §6)

When a person chooses another appearance, the consumer asks the theme for a new `KitTheme`, replaces the old one and sets
the window's colour scheme. Rune builds the view again and asks that `KitTheme` for the `Kit` of the window's `KitEnv`.
Elements keep their keys, so Rune keeps scroll position, text and selection.

- **RTA-016** The theme SHALL be built from one options value, which holds the appearance choice and,
  from RM-5, the preferences. From it the consumer SHALL get a `KitTheme`, which builds each `Kit` from
  the environment Rune passes to it, or the resolved `Kit` for a given environment directly. Both SHALL
  give equal values for equal inputs and keep no mutable state. A `KitTheme` can be applied to a
  window or to part of it with Rune's `with_kit`.
- **RTA-042** Each `Kit` SHALL be built completely for its appearance and preferences. No value SHALL be carried over from a `Kit` of another appearance.
- **RTA-017** The consumer SHALL own the appearance choice and the user's preferences. The crate SHALL
  offer them as plain values, which MAY use types of `rune` and `rune-kit`, and SHALL NOT save them.
- **RTA-034** Contrast SHALL follow `KitEnv`; from RM-5 on, text size SHALL too. From RM-5 on, a
  contrast or text-size preference that the user has set SHALL win over
  `KitEnv`, and text size SHALL be one of the brand's steps from 100 % to 200 %. `KitEnv` does not contain reduced
  motion or reduced transparency. Module `theme` SHALL offer a way that reads both from Rune while the view is built, so
  that a change of the system setting shows in the next frame (`RTP-032`). A consumer that uses a `KitTheme` alone SHALL
  be able to pass them in as preferences (RM-5).
- **RTA-018** When the choice or a preference changes, the consumer SHALL replace its `KitTheme` and set
  the window's colour scheme to the one the crate names for the choice, so that native parts match. The
  crate SHALL hold no application state, so that Rune keeps the element state it identifies by key.
- **RTA-035** An explicit choice SHALL decide the appearance on its own, whatever scheme the window has.
  Only the choice to follow the system SHALL read `KitEnv::dark`.

## Crosscutting rules (arc42 §8)

- **RTA-019** The mapping SHALL assign a brand value by its purpose, not because names are alike.
- **RTA-020** The coverage list `docs/token-coverage.toml` SHALL have one `[[value]]` entry for each field
  of `Kit`, including the fields of its nested groups, and for each value of `code` and each group of `values`. An
  optional group that Rune may leave unset, a colour, an icon, a text style, a list of shadows and a
  motion curve each count as one value; a feature may list them in more detail.
  Its `origin` SHALL be `brand`, with the token, or `derived`, with the rule.
- **RTA-036** Each way in which the result breaks a brand rule or a contrast minimum SHALL be a separate
  `[[deviation]]` entry with its target, appearances, reason and effect on users, and for contrast the
  pair and ratio. The target may be a value or a property that Rune does not let a theme set.
- **RTA-043** From RM-3 on, the component ledger `docs/component-ledger.toml` SHALL have one entry for each component
  family of Rune Kit, with its state (`native`, `adapter`,
  `requested`, `pending`), the `Kit` paths or adapter it uses, and its evidence: a gallery story, a
  test, or the link to a request.
- **RTA-021** If Rune adds, removes or renames a `Kit` field, the local gate SHALL fail until the
  coverage list is updated. The fields are read from the `Debug` output of a `Kit`, which also shows
  fields that other crates cannot access.
- **RTA-022** Every text and control pair that a feature assigns SHALL have an automated contrast test
  with the *WCAG 2.2* formula: at least 4.5:1 for text and at least 3:1 for a control part or focus
  indicator. A pair below the minimum SHALL be a `[[deviation]]`,
  except a focus indicator: below 3:1 against the page or surface it SHALL fail the test
  (`RTP-030`).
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
- **RTA-031** Before a release, `scripts/check.sh` SHALL have passed on macOS and Linux
  (`RTP-028`) for the commit to be released, and the owner SHALL have approved that commit's coverage
  list (`RTP-031`). The message of the release tag names the two systems and the approval.
- **RTA-044** `compatibility.toml` SHALL record the Rune revision, the brand release, the Rust toolchain and the Cargo features tested together. A check SHALL fail if it
  differs from `Cargo.lock`, `rust-toolchain.toml` or `brand/source.toml`.
- **RTA-048** `scripts/check.sh` does not cover the gallery, because its build needs more of Rune. Before a merge that
  changes `demo/` or the public interface, and before a release, the format check, the lints and the tests of `demo/`
  SHALL pass.
- **RTA-045** Before a release, the example `switch-cost` SHALL measure the time from replacing the
  `KitTheme` to the next finished frame, and the release notes SHALL state it with the machine.
- **RTA-037** `.gitattributes` SHALL keep the bytes of the snapshot (`-text`) and store generated and
  shell files with LF line ends on every system. `scripts/check.sh` needs Bash and Python 3.11 or later.
- **RTA-038** When dependencies change, and before a release, `cargo deny` SHALL find no licence outside
  the allowed rows of `SSC-008` and no open security advisory. This check may use the network, so it is
  not part of `scripts/check.sh`.
- **RTA-039** Each direct dependency SHALL have its purpose stated beside it in `Cargo.toml`. The
  pull-request review checks this.

## Decisions (arc42 §9)

`ADR-0001` structure, `ADR-0002` brand values, `ADR-0003` Rune revision,
`ADR-0004` no component library, in `docs/adrs/`.

## Risks and technical debt (arc42 §11)

| Risk | Consequence | Handling |
|---|---|---|
| Rune is at version 0.0.1 and has no stability promise | An upgrade can break the mapping | Exact revision (`RTA-004`); `RTA-021` finds changed fields |
| A consumer uses another Rune revision | Cargo builds two Rune copies; their types do not match, and compilation fails | The documentation names the revision; `RTP-026` makes a change breaking |
| A component library uses another Rune revision than this crate | An application with both does not compile | `compatibility.toml` and the documentation name the revision (`RTA-044`) |
| `values` is public, so its names cannot change freely | A renamed field breaks applications and libraries | `#[non_exhaustive]` allows additions (`RTA-024`); a new name is a breaking change (`RTP-026`) |
| `KitEnv` knows light and dark, but not Deep Dark | Deep Dark cannot follow a system setting | Explicit choice (`RTP-015`, `RTA-017`) |
| Rune uses springs for controls, overlays and disclosures; the brand defines durations. Only hover and press accept timed curves | Some motion cannot match exactly | `[[deviation]]` in the coverage list |
| This repository's container runs Linux only | macOS results need a person with such a machine | `RTA-031` requires them only before a release |
| Rune takes long to compile for the first time: 19 minutes with 4 jobs in the project's container, measured on 2026-12-20 | Slow first check | Later checks reuse the build. The checks use as few Rune feature sets as possible |

## Quality

- **Functional suitability** (functional correctness): 0 generated values differ from the pinned brand release
  (`RTA-009`, `RTA-040`).
- **Maintainability** (modularity): the modules have 0 dependencies that the catalog does not allow (`RTA-011`), and the
  workspace contains 0 component libraries (`RTA-046`).
- **Compatibility** (co-existence): the dependency tree has exactly one `rune` and one `rune-kit` (`RTA-004`).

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
| Tampering | A dependency is replaced | Full commit hash (`RTA-004`), committed `Cargo.lock` | The content of the pinned Rune revision is trusted. `Cargo.lock` protects only this repository: a consumer resolves Rune's own dependencies with its own lock file |
| Repudiation | It is unclear who changed a value | Git history; owner approval (`GIT-058`) | None known |
| Information disclosure | The theme leaks application data | It receives only `KitEnv` and plain choices; `RTA-030` | None known |
| Denial of service | A crafted snapshot stalls the generator | `RTA-029` size limit | Affects only the maintainer's machine |
| Elevation of privilege | A snapshot value is executed as code | `RTA-029` accepts only checked value formats | None known |

- **RTA-028** `brand/source.toml` SHALL record the release tag and commit of each source, and the source
  path and SHA-256 of each snapshot file. If a file does not match its SHA-256, the generator SHALL fail and write
  nothing.
- **RTA-029** The generator SHALL refuse a token export or supplement larger than 1 MiB and any value that does not have
  the format its field requires. It SHALL write only its generated file.
- **RTA-030** The theme crate SHALL NOT use the standard library's network, file system or process
  modules in `src/`. A test scans these files. The crate's own tests may read files.
- **Data:** brand values, fonts, icons, source code; class public. `KitEnv` holds display settings of
  the user's system; the crate uses them in memory and never stores or sends them.
- **Retention and deletion:** no data store besides the Git repository.
- **Secrets, authentication, authorization:** none. Repository write access and the owner's merge
  approval control changes. There are no tenants.
- **Cryptography:** SHA-256 to identify the snapshot (`SDC-018`, hashing row); nothing else.
- **Rule IDs that do not apply** (`PRF-036`): `SDC-017`, no network connection; `SDC-020` and
  `SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
