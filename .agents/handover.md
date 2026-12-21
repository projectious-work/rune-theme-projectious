# Handover: RM-1 and RM-2 plan, waiting for owner decisions

Paused 2026-12-21. No sub-agents are running; the last one (the plan
reviewer, round 2) finished before the pause.

> Remove this file in the change that completes the work (AUS-021). It must
> not reach `main`: delete it from `chore/rm-1-plan` before PR #9 is merged.

## 1. Goal and scope

- Roadmap items **RM-1** (working crate) and **RM-2** (appearance switching),
  both `planned`, with `specs: [theme-foundation@v1]`.
- Baseline: `Spec: rune-theme-projectious@v1`, `Spec: rune-theme-architecture@v1`,
  `Spec: theme-foundation@v1` (tags `spec/<slug>/v1` on `main`).
- Tracking issue: #7.
- Current stage of the spec-driven cycle: plan reviewed (SDD-028, 2 rounds,
  verdict "ready for owner approval"), waiting for owner approval (SDD-032).
  Implementation has not started.

## 2. Branch and commits

- `chore/rm-1-plan` (PR #9, "docs(dev-notes): plan RM-1 and RM-2"),
  last work commit `e9b16c7` "docs(dev-notes): record plan review round 2 for
  RM-1", pushed. This pause commit is pushed too.
- `chore/rm-9-discovery-report` (PR #8, "docs: add the RM-9 discovery
  report"), pushed, open. Replaces closed PR #6.
- `main` is at `c374fc3`; gh-pages at `5bee0e6` (published from `c374fc3`).

## 3. Done, with checks

- Three specs frozen, squash-merged and tagged; roadmap links them (PR #5).
- Docs site redeployed with `./scripts/deploy-docs.sh`; live roadmap correct.
- Issues filed: brand #29 (strong focus ring missing), brand #30 (navy
  midnight steps 1–5 only in `scripts/build_tokens.py`),
  brand-theme-hugo-vanilla #80 (focus ring uses accent colour and 3px).
- Discovery report `docs/discovery-report.md` (PR #8).
- Plan in `docs/dev-notes/RM-1-working-crate.md` (PR #9): revision 1, review
  round 1 (not ready), revision 2, review round 2 (ready) and the
  2026-12-21 corrections entry.
- Checks: `python3 .standards/standards.py check-specs --base main` and
  `python3 .standards/standards.py check` pass on both branches (only the
  known TODO warning in `context/templates/.../git.yazi/types.lua:9`).
- Build-settings experiment done; results in memory
  (`project_rune_build_time`) and in the discovery report.

## 4. In progress

Nothing uncommitted. No worktrees or track branches exist yet.

## 5. Decisions

Taken by the owner:
- No GitHub Actions or hosted CI; everything runs locally (cost).
- Freeze and tag the three specs; link `theme-foundation@v1` to RM-1/RM-2.
- Build settings: rust-lld wrapper `scripts/cc-lld.sh` for
  `aarch64-unknown-linux-gnu`, `debug = "line-tables-only"`, dependencies
  `debug = false`.

Open for the owner (listed at the end of the plan's 2026-12-21 entry):
1. Merge PR #8 (discovery report).
2. Confirm MIT covers our copy of `brand.yaml` (brand `LICENSE.md` §3 vs the
   README's "proprietary design documentation under src/"). Blocks TFN-021,
   RTA-007, RTA-040 (WP2 generator).
3. Add `post_create_command = "cargo install --locked cargo-deny --version 0.22.3"`
   to `aibox.toml` and rebuild the container (VER-028: no hand install).
4. RM-9: (a) `done` with `devNote: docs/discovery-report.md` after PR #8,
   keep the dependency (recommended), or (b) cancel as superseded and remove
   the dependency.
5. Approve plan revision 2 plus corrections, including `"rust"` in
   `standards.toml` languages and the `deny.toml` licence policy; then merge
   PR #9 (after removing this handover).
6. Optional: accept ADR-0001..0003 (still `proposed`).

## 6. Next actions

1. Ask the owner the open decisions above (2 minutes: paste the list).
2. Remove `.agents/handover.md` from `chore/rm-1-plan`; after approval merge
   PR #8, then PR #9.
3. `chore/` PR: RM-1 and RM-2 to `in_progress`; RM-9 per decision 4.
4. If approved, `aibox.toml` change for cargo-deny; owner rebuilds container.
5. Create `feat/7-rm-1-working-crate` from `main` (after PR #8), with
   `feat/7-rm-1-working-crate-impl` and `-tests` worktrees.
6. Start the implementation sub-agent and the acceptance-test sub-agent
   (fresh, contract only) per the plan's barrier rules; claude-opus-5-5;
   at most 3 concurrent sub-agents; record usage per batch.
7. Integration loop, conformance verifier, owner approval, squash merge;
   then a `chore/` PR to set RM-1/RM-2 `done` with the dev note.

## 7. Risks and unverified claims

- The architecture spec's final text (changes after both review rounds) was
  never seen by a reviewer; noted on its PRs.
- Expected cold run of `scripts/check.sh` 15–25 min is an estimate from the
  prototype, not yet measured on the real crate (checkpoint 1 measures it).
- Narrower dev-dependency features (N6) are untested.
- Rune pin `834d403` and Rust 1.99.1 may move; rune-kit-extended has no pin
  yet, and RM-7 waits on its M1 token freeze.
- Brand data gaps (#29, #30) are unresolved upstream.
