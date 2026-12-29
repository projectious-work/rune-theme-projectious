# rune-theme-projectious: requirements (concept, v4)

Normative, *EARS* style. IDs `RTP-NNN` are unique in this slug and never reused.

Terms: **Rune** is the Rust UI toolkit `anomalyco/rune`. **Kit** is the value set that Rune's
component library, Rune Kit, reads its colours, type, radii, sizes, motion and icons from.
**Brand release** is a tagged version of `projectious-work/brand`. **Appearance** is one of Light,
Navy Dark and Deep Dark. A **component library** is a crate with components beyond Rune Kit, for
example `rune-kit-extended`. A **crate** is a Rust package, **Cargo** is Rust's build and package tool, and a **revision** is one exact version of
source code.

## Problem

- **RTP-001** The product SHALL let a Rune application look like projectious.work without the
  application defining brand colours, type, spacing, radii, sizes, motion or icons itself.

## Users

- **RTP-002** The product SHALL serve three groups: developers of Rune applications that carry the
  projectious.work brand; the people who use those applications; and the brand owner, who decides
  which values are correct.

## Scope

- **RTP-003** The product SHALL be one Rust library crate, `rune-theme-projectious`, with its
  documentation, examples and a theme gallery. It SHALL NOT add a separate crate for the token types
  or values of a component library.
- **RTP-004** The product SHALL supply values to Rune Kit through Rune's public theme interface.
- **RTP-005** The product SHALL supply the appearances Light, Navy Dark and Deep Dark.
- **RTP-006** Each brand value the product supplies SHALL come from one pinned brand release, and the
  product SHALL state which release that is. The brand's structured source file and its documentation
  are the source; the brand's generated exports serve as a cross-check.
- **RTP-007** Where the brand does not define a value that Rune needs, the product SHALL list that
  value as derived, with the rule that produced it. A derived value is a proposal until the brand
  owner approves it.
- **RTP-038** The product SHALL work with Rune alone. It SHALL NOT depend on a component library, know its
  token types or offer an option for one. A component library MAY depend on the product.
- **RTP-039** The product SHALL offer the brand's values that no Rune Kit value can hold, among them
  spacing, text styles, surfaces and chart colours, to any application or component library as plain values of
  each appearance.
- **RTP-028** The product SHALL support macOS and Linux. Windows, web and mobile SHALL NOT be claimed
  until they are tested.

## Non-goals

- **RTP-009** The product SHALL NOT implement component behaviour, such as buttons, grids, charts,
  scheduling, document rendering or diagrams. Where a brand variant cannot be expressed through
  existing settings, the product MAY offer a thin adapter: a named brand variant that only configures
  the public interface of a Rune component. A missing style option is requested from Rune as a generic one.
- **RTP-010** The product SHALL NOT be a fork of Rune or contain a copy of Rune source code.
- **RTP-011** The product SHALL NOT be the authority for brand values. A wrong brand value is
  corrected in `projectious-work/brand` and then adopted here.
- **RTP-012** The product SHALL NOT be a theme builder: it offers no interface for replacing brand
  colours with others.
- **RTP-013** The product SHALL NOT include the projectious.work logos.

## Capabilities: choosing an appearance

- **RTP-014** While the application follows the system, the product SHALL show Light when the system
  is light and Navy Dark when the system is dark. Following the system SHALL be the default.
- **RTP-015** The product SHALL show Deep Dark only when the application or its user chooses it.
- **RTP-016** Changing the appearance or a preference while the application runs SHALL NOT reset the
  application's state, including entered text, selection and scroll position. No value of the previous appearance SHALL remain.
- **RTP-034** An application SHALL be able to apply the theme to a whole window or to a part of it, and
  to obtain the resolved values for an appearance and its preferences directly.
- **RTP-029** Code and terminal panels SHALL stay dark in every appearance, as the brand requires,
  unless the application chooses the brand's light variant for them.

## Capabilities: a complete, readable theme

- **RTP-017** In every appearance, each Rune Kit component SHALL show brand values. Each property
  that cannot show one SHALL be listed as a known deviation.
- **RTP-035** The product SHALL keep a component ledger: for each component family of Rune Kit,
  whether it is styled through existing settings, through a thin adapter, by a pending request to Rune, or not yet, with the evidence for each state.
- **RTP-018** Text and the parts needed to recognise and operate a control SHALL meet the contrast
  minimums of *WCAG 2.2 AA*. A pair that does not meet them SHALL be listed as a known deviation.
- **RTP-030** Where a brand default does not meet `RTP-018` and the brand offers a stronger variant,
  the product SHALL use the stronger variant by default. This applies to the focus ring, which SHALL
  reach at least 3:1 against the page and surface in every appearance; a weaker ring SHALL NOT be
  accepted as a known deviation.
- **RTP-031** The brand owner SHALL approve the list of derived values and known deviations before a
  release. Each deviation SHALL state its reason and its effect on users.
- **RTP-019** Applications SHALL be able to offer each of these preferences, independently and in
  every appearance, as the brand defines them: high contrast, text size of 100 %, 112.5 %, 125 %,
  150 % or 200 %, loose text spacing, underlined links, reduced motion and reduced transparency. The
  strong focus ring (`RTP-030`) SHALL always be on. Code and terminal panels have their own choice
  (`RTP-029`). The product SHALL reject or limit a value outside these, and SHALL NOT change a setting
  the application has made itself.
- **RTP-032** While the user has not set a preference in the application, contrast, text size, motion
  and transparency SHALL follow the system setting where Rune reports it, also when the setting changes while the
  application runs. A system text size outside
  the range in `RTP-019` SHALL be limited to that range.
- **RTP-020** The product SHALL supply the brand fonts and the Tabler outline icons with their licence
  notices. Registering the fonts SHALL be safe to repeat, and SHALL tell the application which fonts or
  icons could not be registered.
- **RTP-021** The gallery SHALL show the states of each supported component in Rune's neutral theme and
  in each appearance, with each preference, drawn by Rune itself. It SHALL show Rune's own components
  and the values of `RTP-039`, and no components of a component library.
- **RTP-036** Proposals for brand values that the brand does not define, such as a data palette for
  charts, SHALL state their source, their contrast and their effect for people with colour-vision
  deficiencies. The colours that the product offers for ordinary data series SHALL NOT be
  status colours.

## Capabilities: building and releasing

- **RTP-022** Building or running the product SHALL NOT download brand values, fonts or icons. Cargo
  may download the source of declared dependencies.
- **RTP-023** The product SHALL name one exact Rune revision that it is built and tested against.
- **RTP-024** A compatibility record SHALL list the supported combinations of Rune, brand release and
  Rust toolchain, with their test status.
- **RTP-025** While Rune is not available from crates.io, the product SHALL be released as an annotated
  Git tag `vX.Y.Z` that applications depend on through Cargo. The tag need not be signed. Publishing to crates.io requires an
  available Rune package and a separate decision by the owner.
- **RTP-026** Each release SHALL follow *Semantic Versioning* and be listed in `CHANGELOG.md`. A
  change of the Rune revision is a breaking change, because Rune types are part of the interface.
- **RTP-033** The first stable release SHALL include an API stability policy, migration notes and a
  software bill of materials.

- **RTP-037** Changing the appearance SHALL NOT take noticeably long: its cost SHALL be measured and
  recorded with each release, on a named reference machine.

## Quality

- **Compatibility** (co-existence): the dependency tree of the product contains no component library: 0 packages
  (`RTP-038`).
- **Usability** (accessibility): text reaches at least 4.5:1 and the parts needed to operate a control at least 3:1,
  except for the listed deviations (`RTP-018`); the focus ring reaches 3:1 without exception (`RTP-030`).

## Security and data

- **Surfaces and trust boundaries:** the product is a library that runs inside the application's
  process. It offers no network, file or process interface. Trusted inputs are the pinned brand
  release and the pinned Rune revision, each changed only by a reviewed commit. The *STRIDE* threat
  model is part of the architecture specification.
- **RTP-027** At run time the product SHALL NOT open network connections, read or write files, start
  processes, or collect usage data.
- **Data:** brand values, fonts, icons and documentation; class public. The product handles no
  personal data. An application may store its user's appearance choice; that data belongs to the
  application.
- **Retention and deletion:** the product stores nothing, so there is nothing to delete.
- **Secrets and credentials:** none to build, test or use the product. Pushing a release uses the
  maintainer's own Git credentials. The maintainer holds them, limits them to this
  purpose and decides when they expire; the repository never contains them.
- **Authentication and authorization:** none in the product. Write access to the repository and the
  owner's approval of each merge (`GIT-058`) control changes. There are no tenants.
- **Cryptography:** SHA-256 to identify the pinned brand file and the files of a release (`SDC-018`, hashing row).
  Git uses its own object IDs.
- **Rule IDs that do not apply** (`PRF-036`): `SDC-017`, no network connection; `SDC-020` and
  `SDC-021`, the product holds no confidential data and no keys; `SDC-022`, no random values.
