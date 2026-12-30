# The theme says that it is tested on macOS too

## In short

A file of the theme records which versions fit together and where they were tested. It still names Linux only, although the
checks pass on a Mac before each release. From now on it names both systems.

## What changes

| Topic | Before | After |
|---|---|---|
| Tested systems in the record | Linux | macOS and Linux |

## What it looks like

This is the line in the file `compatibility.toml`:

```toml
status = "tested on macOS and Linux"
```

## What you decide

| Point | What it means |
|---|---|
| Both systems in the record | You confirm that the checks run on your Mac before each release, as they have so far. Keeping only Linux is rejected, because it would be wrong. |

## Promises

| Promise | Kept by |
|---|---|
| The record names the systems on which the checks passed for the newest release. | `TFN-031` |

## The contract in prose

This contract describes the ground on which the theme stands: the colours, sizes, shadows, motion and fonts of the brand in
Rune's components. One of its rules fixes a small file that says which version of Rune, of the brand and of the Rust
compiler were tested together, and on which system.

That file was written when the checks had run on Linux only. Since then the owner has run them on a Mac before each release.
The review of all contracts before version 1.0 found the old entry. The new version of the contract corrects it.

Nothing else changes: no colour, no size, no font and no name that an application uses.
