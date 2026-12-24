# Handover: kitchen sink fixes

## 1. Goal and scope

Finish the kitchen sink in `demo/kitchen-sink/` so that it shows the projectious.work theme well on a Mac.
Specification: `theme-foundation@v2` (frozen, not changed by this work). RM-1 and RM-2 are done.

## 2. Branch

`fix/kitchen-sink-spacing`, pull request #16 to `main`. Last work commit `426c301`, pushed. This handover is the
commit after it.

## 3. Done

- Colour choice, toasts, tooltips and hover card, new cards, a frame for the zoomed Mermaid plan, room around the
  text of accordions and dialogs, a playground that works, and frame counts in the report of `scripts/demo-macos.sh`.
- Checks on `426c301`, on Linux: `scripts/check.sh` passed; 33 demo tests passed; pictures of the changed pages looked at.

## 4. In progress

- The owner tries the branch on their Mac. A build started there on 2026-12-24 at 22:22, before a reboot; it had no
  result yet. The report is in `demo/target/macos/report.txt`.
- Uncommitted files `aibox.lock`, `aibox.toml`, `context/migrations/` and `context/templates/aibox-home/0.35.9/`
  belong to the owner. Leave them out of commits.

## 5. Decisions

- Taken by the owner: test on the Mac before pull request #16 is merged; no GitHub Actions or hosted CI.
- Open for the owner: approve the merge of #16; look at the new cards.

## 6. Next actions

1. Read `demo/target/macos/report.txt`. If it ends early, ask the owner to run `./scripts/demo-macos.sh` again.
2. Compare its `frames:` lines with the page where the owner sees the high GPU load, and find the cause.
3. Fix what the owner reports, then run `scripts/check.sh` and the demo tests again.
4. Remove this file, then ask the owner to approve the merge of #16.

## 7. Risks and unverified claims

- The cause of the 50-60 % GPU load on the Mac is unknown. Without a window, every page except Progress comes to rest.
- Nothing of `426c301` is confirmed on a Mac.
- Rune `6e57ad7` once hit a debug-only assertion ("dead slot ... has non-empty topo", `rune-runtime`,
  `runtime/types/topo.rs`) while pages changed quickly. Release builds do not contain it. Not reported upstream.
- The Linux build folders were deleted. The next check and demo build start cold and take several minutes; run one
  Rune build at a time, because two need more memory than the container has.
