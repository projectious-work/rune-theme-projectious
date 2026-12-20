# rune-theme-projectious: requirements (concept, v1)

Normative, *EARS* style. IDs `RTP-NNN` are unique in this slug and never reused.

Terms: **Rune** is the Rust UI toolkit `anomalyco/rune`. **Kit** is the value set that Rune's
component library, Rune Kit, reads its colours, type, radii, sizes, motion and icons from.
**Brand release** is a tagged version of `projectious-work/brand`. **Appearance** is one of Light,
Navy Dark and Deep Dark. **Extended** is the component library `rune-kit-extended`. A **crate** is a
Rust package, **Cargo** is Rust's build and package tool, and a **revision** is one exact version of
source code.

## Problem

- **RTP-001** The product SHALL let a Rune application look like projectious.work without the
  application defining brand colours, type, radii, sizes, motion or icons itself.

## Users

- **RTP-002** The product SHALL serve three groups: developers of Rune applications that carry the
  projectious.work brand; the people who use those applications; and the brand owner, who decides
  which values are correct.

## Scope

- **RTP-003** The product SHALL be one Rust library crate, `rune-theme-projectious`, with its
  documentation and a theme gallery.
- **RTP-004** The product SHALL supply values to Rune Kit through Rune's public theme interface.
- **RTP-005** The product SHALL supply the appearances Light, Navy Dark and Deep Dark.
- **RTP-006** Each brand value the product supplies SHALL come from one pinned brand release, and the
  product SHALL state which release that is.
- **RTP-007** Where the brand does not define a value that Rune needs, the product SHALL list that
  value as derived, with the rule that produced it. A derived value is a proposal until the brand
  owner approves it.
- **RTP-008** Where Extended is used, the product SHALL supply brand values for its components. An
  application SHALL be able to use the product without Extended, and Extended support SHALL be off by default.
- **RTP-028** The product SHALL support macOS, Linux and Windows. Web and mobile SHALL NOT be claimed
  until they are tested.

## Non-goals

- **RTP-009** The product SHALL NOT define components, wrap them, or change how one behaves. A missing
  component or style option belongs in Rune or in Extended.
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
  application's state, including entered text, selection and scroll position.
- **RTP-029** Code and terminal panels SHALL stay dark in every appearance, as the brand requires,
  unless the application chooses the brand's light variant for them.

## Capabilities: a complete, readable theme

- **RTP-017** In every appearance, each Rune Kit component SHALL show brand values. Each property
  that cannot show one SHALL be listed as a known deviation.
- **RTP-018** Text and the parts needed to recognise and operate a control SHALL meet the contrast
  minimums of *WCAG 2.2 AA*. A pair that does not meet them SHALL be listed as a known deviation.
- **RTP-030** Where a brand default does not meet `RTP-018` and the brand offers a stronger variant,
  the product SHALL use the stronger variant by default. This applies to the focus ring, which SHALL
  reach at least 3:1 against the page and surface in every appearance; a weaker ring SHALL NOT be
  accepted as a known deviation.
- **RTP-031** The brand owner SHALL approve the list of derived values and known deviations before a
  release. Each deviation SHALL state its reason and its effect on users.
- **RTP-019** Applications SHALL be able to offer each of these preferences, independently and in
  every appearance: high contrast, text size from 100 % to 200 %, loose spacing, reduced motion and
  reduced transparency. The strong focus ring (`RTP-030`) SHALL always be on.
- **RTP-032** While the user has not set a preference in the application, contrast, text size, motion
  and transparency SHALL follow the system setting where Rune reports it. A system text size outside
  the range in `RTP-019` SHALL be limited to that range.
- **RTP-020** The product SHALL supply the brand fonts and the Tabler icons with their licence
  notices.
- **RTP-021** The gallery SHALL show the states of each supported component in each appearance, drawn
  by Rune itself.

## Capabilities: building and releasing

- **RTP-022** Building or running the product SHALL NOT download brand values, fonts or icons. Cargo
  may download the source of declared dependencies.
- **RTP-023** The product SHALL name one exact Rune revision that it is built and tested against.
- **RTP-024** The product SHALL use the same Rune revision as the Extended revision it supports.
- **RTP-025** While Rune is not available from crates.io, the product SHALL be released as a signed
  Git tag `vX.Y.Z` that applications depend on through Cargo. Publishing to crates.io requires an
  available Rune package and a separate decision by the owner.
- **RTP-026** Each release SHALL follow *Semantic Versioning* and be listed in `CHANGELOG.md`. A
  change of the Rune revision is a breaking change, because Rune types are part of the interface.
- **RTP-033** The first stable release SHALL include an API stability policy, migration notes and a
  software bill of materials.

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
  maintainer's own Git credentials and signing key. The maintainer holds them, limits them to this
  purpose and decides when they expire; the repository never contains them.
- **Authentication and authorization:** none in the product. Write access to the repository and the
  owner's approval of each merge (`GIT-058`) control changes. There are no tenants.
- **Cryptography:** SHA-256 to identify the pinned brand file (`SDC-018`, hashing row) and Ed25519 to
  sign release tags (`SDC-018`, signatures row). Git uses its own object IDs.
- **Rule IDs that do not apply** (`PRF-036`): `SDC-017`, no network connection; `SDC-020` and
  `SDC-021`, the product holds no confidential data and no keys; `SDC-022`, no random values.
