# Handover: RM-1 and RM-2, first working theme, and the demo application

Paused 2026-12-22 because the owner reboots the machine.

## 1. Goal and scope

- Roadmap RM-1 and RM-2, issue #7: `theme-foundation@v1`, under `rune-theme-architecture@v1` and
  `rune-theme-projectious@v1`. The plan is in `docs/dev-notes/RM-1-working-crate.md` (revision 2 with
  corrections, approved). It continues at checkpoint 4, the integration loop.
- Owner request: a demo application on plain Rune, without rune-kit-extended, for the web (WASM) and
  macOS. One script builds it on the Mac without setup, and gives an error report or test and
  performance results to paste back. It shows the styling.
- The owner said: "You have the approval to go on with implementation of the roadmap as far as you
  can go."

## 2. Branches

Based on `main` at `3ef48f4`. Pushed at the pause, no pull requests yet.

| Branch | Last commit | Content |
|---|---|---|
| `feat/7-rm-1-working-crate` | this commit, on `b722566` | phase branch: both tracks merged, plus this file |
| `feat/7-rm-1-working-crate-impl` | `d343817` | implementation, WP1 to WP6 complete |
| `feat/7-rm-1-working-crate-tests` | see `git log` | acceptance tests, plus two unfinished test fixes |
| `feat/7-demo-app` | see `git log` | `b722566` plus the demo |

The worktrees `impl`, `tests`, `phase` and `demo` are in
`/tmp/claude-1000/s/425318206721/scratchpad/`, and the reboot may remove them. Then run
`git worktree prune` and add new ones. Everything needed is committed; only build caches would be lost.

## 3. Done, with checks

- Merged to `main`: PRs 8 to 12.
- `scripts/check.sh` passed cold and warm on the implementation branch (62 tests), as reported by
  the implementation agent. It has not run on the phase branch.
- `cargo test --locked --workspace --no-fail-fast` on `b722566`: all tests pass except two of the 77
  acceptance tests. Both failures are errors in the tests, not in the theme:
  - `tfn_002_the_public_interface_is_exactly_the_contract` took rustdoc's redirect folders of
    private modules for public modules.
  - `coverage::tfn_018_the_entries_are_sorted_and_each_occurs_once` found `[[deviation]]` in a comment.
- `cargo deny` 0.22.3 on `b722566` (installed in a private folder): advisories, bans and sources ok,
  **licenses FAILED** for `unicode-ident` 1.0.27, `(MIT OR Apache-2.0) AND Unicode-3.0`.
- Demo against a stand-in theme: tests, clippy, `--check`, snapshot and the macOS type check passed.
  The web build passed once, before the last fixes (22 minutes, 8.3 MB compressed).

## 4. In progress

- Test fixes: written and committed, but not compiled. No negative checks (a public module, a
  wrong order) are recorded.
- Demo on the real theme: nothing has run. `demo/Cargo.lock` still comes from the stand-in.
- `switch-cost` in release mode: the build was stopped, so there is no figure.
- No sub-agent or build is running.

## 5. Decisions

Taken by the owner:

- 2026-12-22: PRs 8 to 12 merged, RM-9 cancelled, decisions in the development note.
- Brand issues are solved in the brand repository; a local workaround is fine until then.

Open for the owner:

- **Unicode-3.0 licence.** SSC-008 does not list it, so SSC-011 forbids it until it is classified.
  On the web it comes from Rune through `wasm-bindgen`; on Linux, macOS and Windows only from
  `xtask` through `thiserror`. Options given: (1) recommended, a time-limited exception in
  `standards.toml` for this package plus an issue in projectious-work/standards; (2) replace
  `thiserror` and drop the web; (3) replace `thiserror` and leave the web out of the check;
  (4) fork Rune or wait for it to change. The owner asked about the options and has not chosen.
- Merging the phase branch and the demo branch: not asked yet.

Interpretation to put before the conformance verifier and the owner: TFN-016 and TFN-017 say the next
frame shows the new appearance. The next frame is built with the new values, but Rune fades the
painted colours unless the application calls `tx.instant()`. For a system change the implementation
agent found no way to prevent the fade; its search was not exhaustive.

## 6. Next actions

1. Run `git fetch`, `git worktree list` and `git log --oneline -3` on the four branches.
2. Verify the two test fixes with negative checks, merge the tests branch into the phase branch, and
   run the workspace tests until all pass without skips.
3. Run `scripts/check.sh` on the phase branch, `switch-cost` in release mode, and make headless images
   of `consumer-minimal` in each appearance.
4. Have a fresh agent verify conformance against the three specifications.
5. Record in the development note: agents ran on Opus 5.6, not the planned `claude-opus-5-5`; usage of
   the implementation track 86 511 tokens and of the acceptance-test track 126 343 (first batch);
   `check.sh` cold 33m44 and warm 1m15 on a loaded machine; default dev features kept (N6);
   the `cargo deny` result.
6. Demo: put the branch on the phase branch, run `cargo update --workspace` in `demo/`, then fmt, test,
   clippy, `--check`, snapshot, the macOS type check and `scripts/demo-web.sh`. Then give the owner
   `scripts/demo-macos.sh` and `scripts/demo-web.sh --serve` in the main checkout, and ask for the report.
7. Remove this file, open the pull requests with the three `Spec:` lines, and ask for merge approval.
   After the merge, a `chore/` pull request sets RM-1 and RM-2 to `done`.
8. RM-10 and RM-4 come next. Each needs its own specification, approved by the owner.

## 7. Risks and unverified claims

- Never run: the demo on a Mac or in a browser, `consumer-minimal` in a real window, `shfmt`, and
  anything on Windows.
- `cargo-deny` through `post_create_command` is untested until the owner runs `aibox apply` and rebuilds
  the container.
- The acceptance-test author stays behind the information barrier: not the implementation, its branch
  or `docs/dev-notes/`.
- Run only one Rune build at a time: the container has 10 GB of memory.
- The owner wants no GitHub Actions or hosted CI.
