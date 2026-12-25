# icons: requirements (feature, v1)

Normative, *EARS* style. IDs `ICO-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v2` (`RTA-NNN`) and through it `rune-theme-projectious@v2` (`RTP-NNN`). This feature adds to
`theme-foundation@v3` as its `TFN-034` allows. Names are in `interfaces.toml`, which prevails for them.

## Icons for applications

- **ICO-001** The theme crate SHALL offer the public module `icons` with one constant for each name of
  `outline.names` and `filled.names` (`RTP-020`).
- **ICO-002** An outline icon SHALL hold the paths of its Tabler file, drawn as `drawing` says.
- **ICO-003** A filled icon SHALL hold the paths of its Tabler file, filled with the current colour and without stroke.
- **ICO-004** `icons::all` and `icons::by_name` SHALL give the results in `interfaces.toml`. An unknown name SHALL give
  `None` and SHALL NOT panic.

## Icons in controls

- **ICO-010** In every appearance, also with increased contrast, each field of `Kit::glyph` SHALL hold the icon that
  `glyph` names.
- **ICO-011** The coverage list SHALL give the 16 fields of `Kit::glyph` the entries of `interfaces.toml` `[coverage]` in
  place of those of `theme-foundation@v3`, and SHALL NOT have the deviation `glyph.*` (`RTA-020`, `RTA-036`).

## Source

- **ICO-005** The icons SHALL be generated from unchanged copies of the files of the Tabler release in
  `snapshot.source`, each with its SHA-256 in `brand/source.toml` (`RTA-007`, `RTA-028`). If the generated file does not
  match them, then the check SHALL fail and name the command that corrects it. `scripts/check.sh` SHALL run it.
- **ICO-006** If a file is larger than `max_bytes_each`, has an element, attribute or character that
  `snapshot.files` does not allow, or does not match its hash, then the generator SHALL fail and write nothing.
- **ICO-007** The licence notice of Tabler (MIT) SHALL be in the repository beside the icons and be named in `README.md`.
- **ICO-008** Building the theme crate SHALL NOT download or read the snapshot (`RTP-022`, `RTA-009`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** the snapshot is the only input; it is read by the generator on a
maintainer's machine, never by an application. *Tampering:* tag, commit and hashes identify the files (`ICO-005`), and
the generated source is reviewed. *Elevation of privilege:* only plain paths are accepted, so that no script, link or
style of an SVG file gets into the crate (`ICO-006`). *Denial of service:* the size limit. *Spoofing*, *repudiation* and
*information disclosure* do not add to those of the architecture.

**Data and class:** drawings, public. **Retention and deletion:** nothing is stored. **Secrets, authentication:** none.
**Cryptography:** SHA-256 to identify files (`SDC-018`, hashing row).

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-020` and `SDC-021`, no confidential data and no
keys; `SDC-022`, no random values.
