# chart-colours: overview (feature, v3)

Non-normative. RM-11.

## Goal

Charts in applications have five clear colours for lines and bars, and one each for rising and falling values, in every
appearance, also for people with red-green colour blindness.

## Scope and non-goals

In scope: the seven colours for Light, Navy Dark and Deep Dark, their evidence and their place in the theme.

- Axes, labels, ramps and the rest of a chart belong to whoever draws it.
- Text in the colour of a gain or loss needs 4.5:1 and is not covered; an application takes the status text colours.
- The brand's own charts, on its website and in presentations, stay as they are.

## Success criteria

- rune-kit-extended draws its charts in these colours without a switch in the theme.
- The coverage list says that the colours are not the brand's.

## Assumptions and dependencies

- `brand-values@v1` is frozen with this version; its `ChartColours` carries the colours.
- The brand may take over the palette later. Then a new version of this specification moves it into the snapshot.

## Decisions and alternatives

1. **Correction of an earlier statement.** v1 and v2 said that the brand has no colours for charts. That is wrong. Since
   release v3.0.2 at the latest, its page on colour gives three series, `midnight-9`, `orange-9` and `slate-9`, says that
   a chart palette "introduces no new colours" and that "There is no fourth series". This version lists the
   difference as a deviation.
2. **Keep the five colours.** The owner chose them on 2026-12-25 for applications that need more than three series. The
   brand's orange also marks actions and its slate is close to orange in brightness (1.44:1 by its own measurement).
   Taking the brand's three series instead stays possible with a new version.
3. **Five hues beside the status colours:** blue, ochre, lilac, teal, plum. None is the brand's orange, and none is the
   green, amber or red of a status.
4. **Falling values are rose, not the red of a failure.** A price that falls is no error.
5. **Navy Dark and Deep Dark share their colours.** They meet the minimum on both.
6. **Measured, not judged by eye.** The fixture holds the contrast and the distances.
7. **Colour never stands alone.** Rose and green are the closest of the important pairs for red-green colour blindness
   (9.4 to 10.0), so whoever draws a chart adds a second sign, such as hollow and filled candles.

## Risks

| Risk | Level | Response |
|---|---|---|
| The brand decides for other colours, and charts change again | medium | The colours stand in one file; listed as derived until then (`CHC-011`) |
| Charts of an application and of the website look different side by side | low | Listed as a deviation with its effect (`CHC-011`) |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Whether the palette is proposed to the brand for its next release | Bernhard | Before version 1.0; changes no requirement of this version |

## Release and rollback

Applications that turned on the option `charts` remove it and read the colours from the module `values`, or get them
through the projectious theme of rune-kit-extended. No release had that option.
