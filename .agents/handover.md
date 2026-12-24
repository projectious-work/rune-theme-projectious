# Handover: finished theme values and the kitchen sink

State of 2026-12-24, branch `feat/7-kitchen-sink`. It contains `feat/7-rm-1-working-crate`,
`feat/7-rm-1-working-crate-tests` and `feat/7-demo-app`. No pull request exists. What was done and why is in
`docs/dev-notes/RM-1-working-crate.md`, section "2026-12-24".

## Open for the owner

1. Try the kitchen sink on the Mac: `scripts/demo-macos.sh`. If a step fails, it prints a report.
2. Approve `theme-foundation@v2`, or name changes. It is a draft; v1 stays frozen.
3. Merge approval.

Decided on 2026-12-24: the licence Unicode-3.0 of `unicode-ident` has a time-limited exception to `SSC-011`
until 2027-03-31 (`standards.toml`, `deny.toml`). projectious-work/standards#75 asks to classify it as
permissive. Remove the exception when a release of the standards contains that.

The demo workspace builds with Rune `60692252`, not the pinned `24916ef`: the pinned revision panics when a
view gets much smaller (Rune #11762 fixed it). rune-kit-extended still pins `24916ef`. Both repositories should
move together (`RTP-024`); then remove the `[patch]` in `demo/Cargo.toml`.

## Next actions

1. Have a fresh agent verify conformance against the specifications, v2 included.
2. Open the pull request with the `Spec:` lines, and remove this file.
3. After the merge, a `chore/` pull request sets RM-1 and RM-2 to `done`.
4. Later: Tabler icons (RM-4), code and terminal colours (RM-3), values for the `Design` types of
   rune-kit-extended when it has them (RM-7).

## Not verified

- Nothing has run on a Mac, in a browser or on Windows. All pictures were made without a window on Linux.
- TFN-016 and TFN-017: the next frame has the new values, but Rune fades to them unless the application
  calls `tx.instant()`.
- Run only one Rune build at a time: the container has 10 GB of memory. No GitHub Actions or hosted CI.
