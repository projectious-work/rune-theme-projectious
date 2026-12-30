# One type of the theme gets another name

## In short

The type for the chart colours is called `ChartColours` today. It becomes `ChartColors`, the spelling that Rust and Rune use.
Colours and values stay the same.

## What changes

| Topic | Before | After |
|---|---|---|
| Name of the type | `ChartColours` | `ChartColors` |
| Colours, values, look | As in the brand | The same, nothing changes |

## What it looks like

Nothing changes on the screen. In program code, the new name stands beside Rust's own:

```rust
fn legend(colors: &ChartColors) -> [Color; 5] {
    colors.series
}
```

## What you decide

| Point | What it means |
|---|---|
| Change now | Before version 1.0 the change costs one word. After it, a change would need version 2.0. |
| No second name | The old name is gone at once. An application that uses it does not compile until the word is replaced. |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers whose application writes the name of the type | Replace `ChartColours` with `ChartColors` when they move to v0.3.0. Reading the colours needs no change. |

## Promises

| Promise | Kept by |
|---|---|
| All public names are spelled as in Rust and Rune. | `BVA-001` |
| No value changes. | `BVA-003`, `BVA-012` |

## The contract in prose

The theme offers the brand's values for applications that draw their own parts: distances, text styles, page widths, motion, surfaces,
chart colours and colour scales. All of that stays.

Only the name of one type changes. The project's texts are in British English, but names in program code follow Rust and Rune, which
write "color". This one name was the exception. From now on the contract says so for every public name.

One known project uses the old name in one place: rune-kit-extended. It works with a fixed version of the theme, so nothing breaks
there until it moves to v0.3.0 and replaces the word.
