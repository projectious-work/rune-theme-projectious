# Releases need no signature

## In short

A release of the theme is a Git tag with a message. It does not have to be signed. The theme also follows a
system setting such as "reduce motion" when it changes while an application is open.

## What changes

| Topic | Before | After |
|---|---|---|
| Release tags | Had to be signed | A tag with a message is enough |
| System settings for contrast, text size, motion and transparency | Followed | Also followed when they change while the application runs |

## What it looks like

![One crate gives values to Rune's components and plain values to everyone else](diagrams/containers.toml)

## What you decide

| Point | What it means |
|---|---|
| No signature on release tags | Nobody can check by a key who made a tag. Who may push to the repository decides that. Signing each release is rejected, because you do not want the extra step. |
| v0.1.0 | Its tag is not signed, although version 3 of this contract asked for it. This version makes the contract match what you want. |

## Promises

| Promise | Kept by |
|---|---|
| Each release has its own tag that never moves, and applications name it. | `RTP-025`, `RTP-026` |
| A person who turns on "reduce motion" in the system does not have to restart the application. | `RTP-032` |

## The contract in prose

The concept of the theme stays: Rune applications look like projectious.work without naming a colour themselves.

Two points become clearer. The first is the release. So far the contract asked for a signature on each release tag. The
company standards only recommend one, and the owner does not want it. A release is therefore a tag with a message, listed in
the changelog. Its files still have checksums, so that a damaged download is noticed.

The second is about settings of the system. People can ask their computer for more contrast, larger text, less motion or
less transparency. The theme follows these as long as the person has not chosen something else in the application. It is now
clear that this also holds when the setting changes while the application is open.
