# The option for rune-kit-extended ends

## In short

This is the last version of the contract for the option that gave rune-kit-extended the brand's look. It says that the
option no longer exists and who takes over.

## What changes

| Topic | Before | After |
|---|---|---|
| The options `extended` and `charts` | Available | Gone |
| The brand's values for charts and grids | Filled in by this theme | Read from this theme by rune-kit-extended |
| Pages of rune-kit-extended in our gallery | Six | None; that project has its own gallery |

## What it looks like

```text
before   rune-theme-projectious, with the option "extended"
after    rune-theme-projectious
         rune-kit-extended, with its own projectious theme
```

## What you decide

| Point | What it means |
|---|---|
| A gap in time | Between our next release and the one of rune-kit-extended, charts and grids have no projectious look from released versions. An application that needs it stays on the release candidate until then. |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with one of the options | Remove it, and take the projectious theme of rune-kit-extended when it is released |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Nothing of the option is left over. | `EXV-013` |

## The contract in prose

A contract in this repository is never deleted. When it ends, a last version says so. The first version described an
option: turned on, the theme filled in the settings of rune-kit-extended, so that charts, grids and plans had the
brand's look.

The option ends. The brand's values stay in the theme and are open to everyone. rune-kit-extended fills in its settings
itself, with a projectious theme of its own, and solves there what this theme cannot.
