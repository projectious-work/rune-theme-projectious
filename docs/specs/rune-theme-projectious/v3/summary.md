# The theme works with Rune alone

## In short

The theme no longer knows rune-kit-extended. It gives the brand's look to Rune's own components, and offers the
brand's other values, such as spacing and chart colours, to everyone who draws components.

## What changes

| Topic | Before | After |
|---|---|---|
| Support for rune-kit-extended | An option that an application turns on | None; that library ships its own projectious theme |
| Spacing, text styles, surfaces and chart colours | Only for rune-kit-extended | Open to every application and library |
| Release | Both projects have to fit together at each release | Each project releases on its own |
| Gallery | Rune's components and those of rune-kit-extended | Rune's components and the brand's values |
| Spacing | Not named as part of the look | Part of the look, as far as Rune lets a theme set it |

## What it looks like

![The theme uses Rune only; other component libraries come to it, not the other way round](diagrams/context.toml)

## What you decide

| Point | What it means |
|---|---|
| The option for rune-kit-extended goes away | An application that uses it has to change two lines. Keeping it as an option is rejected, because each release would again wait for the other project. |
| Limits of Rune stay visible | Where Rune does not let a theme set a distance, the brand's rule is not met. Each such place is listed. The theme of rune-kit-extended solves them. |
| Version 1.0 | It no longer waits for rune-kit-extended. |

## Status

| Step | State | Deviation |
|---|---|---|
| Removing the support | in progress | Ready on a branch and tested; it is merged only after your approval |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with rune-kit-extended | Remove the option and take the projectious theme of that library |
| All other applications | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| The theme needs Rune and nothing else. | `RTP-038` |
| Every brand value that Rune has no place for can be read from the theme. | `RTP-039` |
| Each place where the look does not follow the brand is listed. | `RTP-017`, `RTP-018` |

## The contract in prose

The theme lets an application made with the toolkit Rune look like projectious.work without naming a single colour
itself. That stays. What changes is its relation to rune-kit-extended, the library with charts, grids and plans.

So far the theme could also fill in that library's settings. This tied the two projects together: a release of one
needed a matching release of the other. From now on the theme knows only Rune. The brand's values for which Rune has no
setting stand in the theme as plain numbers and colours. Whoever draws a chart, a plan or a grid reads them there.
rune-kit-extended does exactly that and ships its own version of the projectious look, which also solves
what plain Rune cannot do.

The rest of the concept stays: Light, Navy Dark and Deep Dark, values from one fixed release of the brand, the strong
focus ring, support for macOS and Linux, and your approval of the list of gaps before each release.
