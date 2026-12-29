# Settings of the system reach the theme by themselves

## In short

An application no longer has to pass on that a person wants less motion or less transparency; the theme can read it
from Rune. The gallery is described as what it is, an application of its own.

## What changes

| Topic | Before | After |
|---|---|---|
| "Reduce motion" and "reduce transparency" of the system | Each application reads them and hands them to the theme | The theme offers a way that reads them itself |
| Gallery | Planned as an example inside the theme | An application of its own beside the theme |
| Checks of the gallery | Not written down | Required before each release and each change of the gallery |

## What it looks like

![The preferences are new; the mapping reads them](diagrams/modules.toml)

## What you decide

| Point | What it means |
|---|---|
| The checks of the gallery stay separate | The quick check of the theme does not cover the gallery. Including it is rejected, because it would take several more minutes each time. |

## Promises

| Promise | Kept by |
|---|---|
| A change of a system setting shows in the next picture on the screen. | `RTA-034` |
| Nobody who uses the theme gets the gallery with it. | `RTA-010` |
| No release goes out with a gallery that does not work. | `RTA-048` |

## The contract in prose

The structure of the theme stays: values flow from the brand through a generator into the theme, and from there into
Rune's components.

The next features add settings for people who need more contrast, larger text or less motion. Some of these wishes are
already set in the system. Rune tells the theme about contrast and text size, but not about motion and transparency. The
old text left it to each application to read these two and pass them on. An application that keeps the theme in its state
would then miss a change. Now the theme itself offers a way that reads them each time the picture is built. An
application can still pass them on itself.

The gallery shows every component. It needs a window and more parts of Rune than the theme, so it is an application of its
own with its own list of dependencies. Its checks run before a release, separate from those of the theme.
