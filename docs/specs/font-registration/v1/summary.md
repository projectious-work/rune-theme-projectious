# The application learns when a brand font is missing

## In short

If a font of the brand cannot be loaded, an application today shows another font without knowing. With one call at its
start it now loads the fonts and gets the names of those that are missing.

## What changes

| Topic | Before | After |
|---|---|---|
| A brand font cannot be loaded | Text appears in another font; at most, Rune prints a technical line | The application gets the names of the missing fonts and the usual cause |
| Loading the fonts | The application passes the files to Rune | One call to the theme; the old way still works |
| Loading them twice | Not defined | Allowed and without effect |

## What it looks like

![The application starts and names the fonts that are missing](design/warning.txt)

## What you decide

| Point | What it means |
|---|---|
| The application decides what happens | The theme prints nothing and does not stop the application. A developer who ignores the result gets a warning from the compiler. |
| No report for icons | Icons are part of the program and cannot be missing. |
| Names are public | Applications build on the names of the function and of its error, so they stay. |

## Status

| Step | State | Deviation |
|---|---|---|
| Function, tests and documentation | done | Not merged; they follow after this contract |

## Promises

| Promise | Kept by |
|---|---|
| Every missing brand font is named. | `FRG-003`, `FRG-007` |
| One missing font does not stop the others or the application. | `FRG-003`, `FRG-006` |
| Calling it again is harmless. | `FRG-004` |
| Applications that load the fonts as before need no change. | `FRG-001` |

## The contract in prose

The brand has three fonts: Plus Jakarta Sans for titles, Source Sans 3 for running text and IBM Plex Mono for code. The theme
brings their files. Rune can read files of this kind only if the application turns on an option. If a developer forgets
it, the application still starts, but in another font, and nobody is told.

The theme therefore offers one call that hands the three files to Rune and looks at the answer. If all three arrived, the
application continues. If not, it gets an error that names the missing fonts and the option that is
usually the reason. The fonts that could be read are there in any case.

A font also counts as missing if Rune accepts its file but knows it under another name than the theme expects,
because then no text would use it. That could happen when the brand adopts a new edition of a font.

The call may be repeated; the second time changes nothing. The theme writes no message of its own. An application can
write the error to its log, show it, or stop, as it likes.

Icons need no such call. They are drawings inside the program and are always there.
