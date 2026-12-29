# RM-7: brand values for other components

Roadmap item: RM-7. Specification: `brand-values@v1`; `extended-values@v2` retired the older one. Intended reader:
maintainers, and authors of component libraries.

## 2026-12-29 Conformance and release in v0.1.0

### What it does

`values::BrandValues::of(appearance)` returns the brand's spacing, text styles, breakpoints, motion, surfaces of the
four levels of depth, and chart colours. It needs no Cargo feature and does not change a `Kit`. It is in v0.1.0 and came with pull
request 37.

### Decisions

- **The first solution was thrown away.** `extended-values@v1` filled the token types of rune-kit-extended behind the
  feature `extended`. Both projects had to be released together, and an application that named that library by another
  tag lost the values without a message. ADR-0004 has the options. Only v0.1.0-rc.1 had the feature.
- **Values by appearance instead of an extension of the `Kit`.** Everyone who reads an extension has to know this crate at the
  place where the `Kit` is used.
- **The specification names places in the brand's export, not numbers.** A brand release needs no new version of it.
- **RM-7 no longer depends on RM-3.** The order came from the time when the values dressed the components of another library.

### Conformance

Checked by an agent that wrote neither specification nor code, with the tests of v0.1.0 (191 passed on Linux and, for the same
commit, `scripts/check.sh` on macOS).

| Requirements | Result | Evidence |
|---|---|---|
| `BVA-001` | satisfied | `tests/acceptance_consumer.rs`: public types and fields against the catalog |
| `BVA-002`, `BVA-003` | satisfied | `tests/values.rs`: against the brand's token export |
| `BVA-004` | satisfied | check `one-rune`; the builds of a separate application in `tests/acceptance_consumer.rs` |
| `BVA-005` | satisfied | `tests/values.rs`: the `Kit` has no extension |
| `BVA-006` | satisfied | `xtask/tests/acceptance_generator.rs`, `xtask/src/brand_tokens/tokens.rs` |
| `BVA-007`, `BVA-008`, `BVA-010` | satisfied | `tests/values.rs`, `tests/coverage.rs`. Since brand v4.2.0 every pair reaches 4.5:1, so there is no deviation |
| `BVA-009` | satisfied | `demo/kitchen-sink/src/stories/more.rs`, page "Brand" |
| `BVA-011` | satisfied | `docs-site/content/docs/getting-started.md`, "Read the brand's other values" |

### Consequences

- **Compatibility:** the names in `values` are public. Renaming one is a breaking change; new fields are not, because the
  types are `#[non_exhaustive]`.
- **Migration:** an application that used `extended` or `charts` removes the feature; see the changelog of 0.1.0-rc.2.
- **Security, operation:** none; the module returns constants.

### Follow-up

None. The stability of these names from version 1.0 on belongs to RM-8.
