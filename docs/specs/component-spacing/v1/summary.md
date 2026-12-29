# The brand's distances in Rune's components

## In short

Text fields, badges, checkboxes, messages and menus get the brand's distances. Where Rune fixes a distance, it stays and
is listed.

## What changes

| Topic | Before | After |
|---|---|---|
| Text fields, number fields, search lists and text areas, from edge to text | 8 pixels | 12 pixels |
| Compact badges, at the sides | 4 pixels | 8 pixels |
| Checkbox to its label | 12 pixels | 8 pixels |
| Messages, above and below, and icon to text | 10 pixels | 8 pixels |
| Compact menus, around entries and separators | 2 pixels | 4 pixels |
| Dialogs, folding sections, segmented controls, keyboard shortcuts | Fit the brand by chance | Same size, now tied to the brand |

## What it looks like

![Fields, small badges and compact menus get more room; checkboxes and messages move closer together](design/after.png)

## What you decide

| Point | What it means |
|---|---|
| 12 pixels all around in text areas | The brand's website has 8 above and below. Rune knows one number for all sides. |
| Accepted gap | Rows in menus and lists, tabs, tables, calendars and larger badges keep Rune's own distances. A theme cannot change them. The theme of rune-kit-extended can. |
| Less room for text in fields | Each field shows 8 pixels less text at the same width. |

## Promises

| Promise | Kept by |
|---|---|
| Every distance that a theme can set in Rune is one of the brand's nine steps. | `SPA-001` |
| Heights, corners and colours stay as they are. | `SPA-002` |
| What cannot follow the brand is in the list of exceptions. | `SPA-006` |
| An application can still set another distance on a single component. | `SPA-004` |

## The contract in prose

The brand has nine steps of distance, from 4 to 96 pixels, and one rule: every padding and every gap is one of
them. Rune's components have their own distances. A theme can set some of them, and this version sets all that it can.

Eighteen numbers are concerned. Nine of them change the picture; nine already fit and are now fixed, so that they stay
even if Rune changes its own values.

Many other distances stand as fixed numbers inside Rune, for example the gap in a list or the space between
two tabs. The theme does not touch them, because it neither changes Rune nor copies its components. They are written
down as one exception, with what a person sees of it. rune-kit-extended solves this with its own projectious theme and its
own components.

All appearances have the same distances, and stronger contrast does not change them either.
