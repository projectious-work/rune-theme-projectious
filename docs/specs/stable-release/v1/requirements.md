# stable-release: requirements (feature, v1)

Normative, *EARS* style. IDs `STR-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v4` (`RTA-NNN`) and through it `rune-theme-projectious@v4` (`RTP-NNN`). This feature says what
`RTP-026` and `RTP-033` promise from version 1.0.0 on. Files and headings are in `interfaces.toml`, which prevails for them.

Terms: the **stable interface** is every item that `interfaces.toml` `[stable]` lists. A **breaking change** needs a new
major version (*Semantic Versioning*).

## What is stable

- **STR-001** From version 1.0.0 on, within one major version, no item of the stable interface SHALL be removed or
  renamed, or changed so that code that uses it as documented no longer compiles.
- **STR-002** These changes SHALL be breaking: one that `STR-001` forbids; another Rune revision (`RTP-026`); another
  minimum Rust version; and the end of support for an operating system.
- **STR-003** These changes SHALL NOT be breaking: a new item, field, variant or Cargo feature; another value of a colour,
  a size, a duration, a font file or an icon drawing; a new brand release; and everything in `interfaces.toml`
  `[not_stable]`.
- **STR-004** If a release changes what a person sees, then it SHALL be at least a minor version, and the changelog
  SHALL name each changed value or picture with before and after. A patch version MAY change a value only to correct one
  that differs from the pinned brand release or misses a contrast minimum.
- **STR-005** Before an item of the stable interface is removed, a released version SHALL mark it with
  `#[deprecated]`, with the version and the replacement or the statement that there is none. The item SHALL keep
  working until the next major version.
- **STR-006** Only the newest release SHALL get corrections. `SECURITY.md` and the policy SHALL say so.

## Where it stands

- **STR-007** The documentation site SHALL have the page `interfaces.toml` `[policy]` with the headings given there. It
  SHALL say `STR-001` to `STR-006` in words that a developer of an application understands, and why each new Rune revision
  makes a new major version.
- **STR-008** Each release with a breaking change, and version 1.0.0, SHALL have a section in `CHANGELOG.md` under the heading
  `[migration]`. For each change it SHALL say who is affected and what to do, with the lines before and after where code or a
  manifest changes. For 1.0.0 it SHALL cover the way from v0.1.0 and from each later release.
- **STR-009** From version 1.0.0 on, `README.md`, the documentation site and the crate's documentation SHALL NOT say that the
  interface can still change or that the theme is not complete.

## The release 1.0.0

- **STR-010** Version 1.0.0 SHALL be released only if every condition in `interfaces.toml` `[[condition]]` holds for its
  commit. The release notes SHALL say how each was checked.
- **STR-011** The GitHub release of 1.0.0 and of each later version SHALL have the files of `[[release_file]]`. Each file in
  `SHA256SUMS` SHALL match its hash after it has been downloaded again.
- **STR-012** An application that depends on the tag of the release SHALL build from an empty directory with the
  lines that the documentation gives.

## Quality

- **Maintainability** (modifiability): 0 items of the stable interface are removed without an earlier release that marks
  them (`STR-005`).
- **Compatibility** (interoperability): the example of the documentation builds with the released tag (`STR-012`).

## Security and data

- **Surfaces and trust boundaries (*STRIDE*):** the published tag and the release files. *Tampering:* published tags never
  move (`GIT-039`), and the files have SHA-256 sums (`STR-011`). *Spoofing:* only the owner can push tags; the tags are not
  signed (`RTP-025`). *Repudiation:* the Git history names who merged. *Information disclosure*, *denial of service* and
  *elevation of privilege* do not apply: the files are public, and nothing runs.
- **Data and class:** documentation, a list of dependencies, checksums; public. **Retention and deletion:** release files
  stay as long as the release.
- **Secrets, authentication, authorization:** the owner publishes with their own GitHub account; nothing else is needed.
- **Cryptography:** SHA-256 for the files (`SDC-018`, hashing row).
- **Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-020` and `SDC-021`, no confidential data and no
  keys; `SDC-022`, no random values.
