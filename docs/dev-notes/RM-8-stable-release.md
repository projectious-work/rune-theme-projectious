# RM-8: stable release

Roadmap item RM-8, specifications `stable-release@v1` and `brand-values@v3`. Intended reader: maintainers who prepare version
1.0.0 or a later major version.

## 2026-12-30 Review of all specifications

The review of `SPL-050`, done by an agent on the state of v0.3.0 (pull request 72). It changed no specification.

**Checks.** `standards.py check-specs` checked 32 versions and gave no warning. It named one error, the tag
`spec/brand-values/v3`, which the owner sets before the release v0.3.0. No current specification is near the limits of
`SPL-049`: the largest is `rune-theme-architecture@v4` with 47 requirements and 2,857 words.

**Overlaps.** A script compared the paths, causes and targets of all interface catalogs. No public item, coverage entry,
deviation or cause of the generator is in two catalogs. Where two specifications speak of the same value, one of them owns it
and the other names what it replaces:

| Value | Owner | Named by |
|---|---|---|
| Colours of charts | `chart-colours` | `brand-values`, which owns the type `ChartColors` |
| Contrast and text size (`TFN-012`, `TFN-013`) | `accessibility-preferences` | its `[[replaces]]` |
| Accent badge, panels, feature `terminal` | `base-components` | its `replaces` and `BCO-016` |
| Distances in `Kit::metrics` | `component-spacing` | `SPA-002`, `SPA-005` |

**Decision for each specification**

| Specification | Decision | Reason |
|---|---|---|
| `rune-theme-projectious@v4` | keep | The concept agrees with what is built |
| `rune-theme-architecture@v4` | keep | It still lists the module `adapters`, which no component has needed. That is allowed (`RTA-014`); its next version can drop it |
| `theme-foundation@v8` | keep, new version before 1.0.0 | See the finding below |
| `font-registration@v1`, `base-components@v1` | keep | They build on architecture v3. What v4 changed (`RTA-010`, `RTA-017`, `RTA-034`, `RTA-048`) is not something they rely on, so they stay valid (`SPL-007`) |
| `icons@v1` | keep | It builds on architecture v2. The rules it uses (`RTA-007`, `RTA-009`, `RTA-020`, `RTA-028`, `RTA-036`) still say the same for icons |
| `brand-values@v3` | keep | |
| `chart-colours@v3` | keep, not merged into `brand-values` | The brand may define its own colours for charts one day; then this one ends alone. Its introduction still says `ChartColours`; its next version corrects that |
| `component-spacing@v2`, `accessibility-preferences@v1`, `theme-gallery@v1`, `stable-release@v1` | keep | |
| `extended-values@v2` | stays ended | It names its successors (`SPL-051`) |

**Finding: the record of tested systems is out of date.** `TFN-031` fixes the content of `compatibility.toml`, with the status
"tested on Linux". Since v0.1.0-rc.2, `scripts/check.sh` has passed on macOS too for each release, and `RTP-024` asks for the true
status. `theme-foundation@v9` corrects it, as a part of RM-8.

## 2026-12-30 Review of the public interface

The condition `interface` of `stable-release@v1`, on the same state. The names in the documentation that `rustdoc` builds were
compared with the catalogs.

- **Complete:** all 27 items and the 138 constants of `icons` are in a catalog, each in one only. No item is public without a
  catalog (`TFN-002`; test `tfn_002_the_public_interface_is_exactly_the_contract`).
- **Documented:** the lint `missing_docs` is an error for the crate.
- **Names that can stay:** `ChartColours` was the only name in British spelling. It has been `ChartColors` since v0.3.0
  (`brand-values@v3`), and no other name has to change.
- **Can grow:** public enums and the types of `values` are `#[non_exhaustive]` (`RTA-024`).

### Follow-up

- `theme-foundation@v9` with the status of both systems.
- Before 1.0.0: the release candidate, the owner's approval of the coverage list, and the checks on macOS and Linux for the
  commit of the release.

## 2026-12-31 Version 1.0.0

Version 1.0.0 (`4b16202`, pull request 85) has the code of v1.0.0-rc.2 (`c67cadb`); only the changelog and the documentation
differ. v1.0.0-rc.1 was merged but never tagged, because the calmer look (RM-14) came after it.

| Requirements | Evidence |
|---|---|
| `STR-001` to `STR-006`, `STR-007` | `docs-site/content/docs/stability.md`, `SECURITY.md`; they bind the releases after this one |
| `STR-008` | `CHANGELOG.md`, section 1.0.0, "Migration" |
| `STR-009` | search of `README.md`, `docs-site/content` and `src` for wording that limits the promise: none left |
| `STR-010` | the table in the [release notes](https://github.com/projectious-work/rune-theme-projectious/releases/tag/v1.0.0) |
| `STR-011` | both files downloaded again after the publication: `SHA256SUMS` matches, and they equal the files that were built |
| `STR-012` | an application in an empty directory, with the lines of "Getting started" and the tag `v1.0.0`, builds and runs |

**The candidate in another application.** rune-kit-extended took v1.0.0-rc.2 in its pull request 197 (`06bb519`) on Linux and
reported nothing against 1.0.0.

**A reading of `stable-release@v1`.** The condition `features` wants RM-6 released before 1.0.0, but its last correction came out
with 1.0.0 itself. The condition was read as "complete and part of this release", and `roadmap.yaml` follows after the
publication (`RMP-029`). The next version of the specification should say this.
