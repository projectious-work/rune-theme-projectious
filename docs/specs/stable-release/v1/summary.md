# What version 1.0 promises

## In short

From version 1.0 on, an application that uses the theme keeps working with every update until the first number of the
version changes. This contract says what the promise covers, and what has to be finished before 1.0 appears.

## What changes

| Topic | Before | After |
|---|---|---|
| Names that applications use | Can change with every version | Stay until the next major version |
| Something is removed | Without a notice | Marked as outdated first, with its replacement |
| Colours and sizes change | Possible at any time | Still possible, but always announced with before and after |
| Moving to a new version | Read the list of changes | A section says who has to do what |

## What it looks like

An entry in the changelog, with invented content:

```text
### Migration
Affected: every application, because this version uses another Rune revision.
Before: rune = { git = "...", rev = "6e57ad7..." }
After:  rune = { git = "...", rev = "1a2b3c4..." }
```

## What you decide

| Point | What it means |
|---|---|
| A new Rune revision makes a new major version | The number can grow quickly, for example 2.0 and 3.0 within months. Calling it a small update is rejected, because applications would stop compiling without a warning. |
| Colours may change in small updates | The look follows the brand. An application cannot count on one exact colour. |
| Help only for the newest version | A defect in an older version is corrected only in the newest one. |
| A test version before 1.0 | You run the checks on your Mac once more for it, as with v0.1.0. |

## Promises

| Promise | Kept by |
|---|---|
| Code that works with 1.0 works with every 1.x version. | `STR-001` |
| Nothing disappears without a version that announces it. | `STR-005` |
| Whoever comes from 0.1 finds every step in one place. | `STR-008` |
| 1.0 appears only when every component is covered and you have approved the list of exceptions. | `STR-010` |

## The contract in prose

Version numbers have three parts, for example 1.4.2. If the last one changes, a defect was corrected. If the middle one
changes, something is new or looks a little different. If the first one changes, applications may have to change too.

From 1.0 on the theme keeps to this strictly. The names of functions, options and icons stay. If one of them has to go, a
version first marks it as outdated and names the replacement, so that developers get a warning while everything still works.

There is one special case. The theme is built for one exact state of the toolkit Rune, and an application must name the same
one. When the theme moves to a newer state, each application has to change a line. So this always counts as a major
version, even if nothing else changes.

Exact colours and sizes are not promised. They come from the brand, and the theme follows it. But every visible change is in
the list of changes, with the old and the new state.

Before 1.0 appears, several things have to be done: all components are covered or listed with a reason, the gallery and the
settings for accessibility are there, all checks pass on macOS and Linux, and you have approved the list of exceptions. A
test version comes first.
