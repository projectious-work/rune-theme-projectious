# The theme follows brand release v4.1.0

## In short

The brand has published a release with lighter secondary text for the dark appearances, the original font files
and correct licence texts. The theme takes all three over, so its fonts may keep their names and quiet text
becomes easier to read.

## Key figures

| Figure | What it says |
|---|---|
| 2 fewer | Known deviations, together with the values for rune-kit-extended: 15 instead of 17 |
| 176 KB more | Size of the three fonts in every application that supplies them: 247 KB instead of 71 KB |

## What changes

| Topic | Before | After |
|---|---|---|
| Secondary text, captions and quiet icons in Navy Dark and Deep Dark | Grey-blue `#97a8b8` | Lighter grey-blue `#acbac6` |
| Contrast of secondary text on the page in Navy Dark | 6.35:1 | 7.82:1 |
| Fonts for running text and code | Reduced files with Latin letters only | The makers' complete files, also with Cyrillic letters |
| Position of running text in its line | As in the reduced file | Less than half a pixel lower at normal size |
| Licence texts of these two fonts | Incomplete or with the wrong owner | Correct |
| Width and distance of the focus ring | Copied by hand from the brand's text | Read from the brand's data; both stay 2 pixels |

## What it looks like

![Hints, placeholders and descriptions are lighter; everything else keeps its colour](design/form.png)

## What you decide

| Point | What it means |
|---|---|
| Lighter quiet text in both dark appearances | It stands out less clearly from the main text than before, but is easier to read. Light does not change. |
| Larger fonts | Every application that supplies the fonts grows by 176 KB. The reduced files are rejected, because their licences do not allow the names Source and Plex for changed files. |
| Headings | Their font, Plus Jakarta Sans, stays the reduced file with Latin letters only. Its licence reserves no name. |
| Accepted risk | A line of text can break at another place, because the font files differ slightly. |

## Promises

| Promise | Kept by |
|---|---|
| Colours, corners, shadows and motion have the values of brand release v4.1.0. | `TFN-004`, `TFN-014`, `TFN-032` |
| Fonts and licence texts are exact copies of the files in that release. | `TFN-021`, `TFN-033` |
| Text and controls reach the contrast that the list states, and each exception is named. | `TFN-019`, `TFN-020` |
| An application that uses the theme needs no change in its code. | `TFN-002`, `TFN-003` |

## The contract in prose

The theme takes its values from one fixed release of the brand. A small program reads the brand's files, compares
them with recorded checksums and writes the values into the theme. This version moves the fixed release from
v3.0.2 to v4.1.0.

Only one colour in the theme changes with it. In the two dark appearances the brand has lightened its secondary
text, because the old colour was too dark on raised surfaces. The theme uses that colour for secondary text,
captions, placeholders and quiet icons.

The brand now ships Source Sans 3 and IBM Plex Mono as their makers publish them. The reduced files counted as
changed versions, and the licence reserves the names Source and Plex for the originals. With the original files the
question is settled. They are larger and contain more letters. The file of Source Sans 3 carries another internal
name, which the theme passes on to the toolkit, so an application notices nothing.

The brand also states the focus ring in its data now. Until today two numbers were copied from a page of text.
The program reads them itself from now on, and stops if they are missing or contradict each other. The colour
and the size of the ring do not change.

Everything else stays as in the version before: the public functions, the choice of the appearance, the sizes, the
shadows, the motion, and the list that names what comes from the brand and what does not.
