# The next features may change the theme's values

## In short

The features on the way to version 1.0 are built at the same time. This version lets each of them change a colour or a
size in its own contract, and lets the theme have a version after 0.1.0. Nothing in the theme looks different.

## What changes

| Topic | Before | After |
|---|---|---|
| Another feature needs a different value | It needs a new version of this contract | It names the change in its own contract |
| Version number of the theme | Fixed at 0.1.0 | That of the release |
| Notice that the theme is not complete | Always | Until version 1.0 |

## What it looks like

Nothing on the screen changes. A later contract can name a changed value like this, for example (invented):

```toml
field = "c.text_contrast"
replaces = "fixtures/brand-values.toml of theme-foundation"
when = "always"
```

## What you decide

| Point | What it means |
|---|---|
| Changes in the contract of a feature | You still approve every changed value, but with the feature that needs it. Keeping all values here is rejected, because the features would then wait for each other. |

## Promises

| Promise | Kept by |
|---|---|
| A changed value is always named, together with the one that it replaces. | `TFN-034` |
| Two features never give the same place two values. | `TFN-034` |
| The theme and its tool always have the same version. | `TFN-001` |

## The contract in prose

This contract describes the ground on which the theme stands: the colours, sizes, shadows, motion and fonts of the
brand in Rune's components. So far no other contract was allowed to change one of these values.

Several features come next: readable badges, dark areas for code, and settings for people who need more contrast or larger
text. Some of them have to change a value. If each needed a new version of this contract, they would have to
wait for each other. So each feature now writes its changes into its own contract. It has to say which value it replaces,
and two features must not set the same value differently.

The old contract also fixed the version number at 0.1.0, which would rule out every later release. The number now
follows the release. All values, the fonts and the brand release stay as they are.
