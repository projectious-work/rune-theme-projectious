# RM-13: colour scales

Roadmap item: RM-13. Specification: `brand-values@v2`. Intended reader: maintainers.

## 2026-12-29 Implementation

### What it does

`BrandValues::of(appearance).scales` has the brand's scales Midnight, Orange and Slate with twelve steps each. The generator reads
them from the pinned brand release like every other value. No `Kit` field changes.

### Decisions

- **A list, not a function or a field for each purpose.** The brand counts its steps, and a range such as `midnight[2..8]` is
  what a heat map needs. Index 0 is step 1; the documentation says so at the type.
- **A new version of `brand-values`,** because `BVA-001` names every public item of the module.
- **One brand value can now be read from two places of the source.** Step 4 of the dark ramp of Midnight is a surface of the `Kit` and
  is also step 3 of the ramp for Navy Dark. If the brand changes only one of them, the generator reports it. A test of the
  generator that changed one place alone now takes another value.

### Evidence

- `tests/values.rs`: each step against the brand's token export; steps 11 and 12 with 4.5:1 on the page and on cards.
- `xtask/src/brand_tokens/tokens.rs`: the places against the fixture. `tests/acceptance_consumer.rs`: the public names.
- `demo/kitchen-sink/src/stories/more.rs`: the scales on the page "Brand".

### Follow-up

None.

## 2026-12-30 Independent conformance check

Done on 027c534 by the agent that prepares the releases, which wrote neither the contract nor the code. `BVA-012` to `BVA-014` are
met.

- **`BVA-012`:** a script of its own compared the 108 constants in `src/brand.rs` with `brand.yaml` of the brand's tag v4.3.0: all
  equal, including Midnight's ramp for Navy Dark.
- **`BVA-013`:** its own calculation gives at least 4.87:1 for the steps 11 and 12 on the page and on cards. Step 11 falls below
  4.5:1 on dialogs, at lowest 3.71:1, and for Slate on the floating level of Navy Dark (4.44:1), as the documentation warns.
- **`BVA-014`:** the documentation of `Scales` and the page "Token mapping" name all purposes and limits.
