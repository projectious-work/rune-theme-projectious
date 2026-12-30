# The brand's orange for text stays available

## In short

Another change turns the colour that Rune calls accent text into a blue. Applications that want to write in the brand's orange need a
place to get it. This version adds that one colour to the brand values that the theme offers.

## What changes

| Topic | Before | After |
|---|---|---|
| Orange for text | In Rune's own set of colours | In the theme's brand values, under the name `accent_text` |
| All other values | As in the brand | The same, nothing changes |

## What it looks like

Nothing changes on the screen. A program reads the colour like the other brand values:

```rust
let orange = BrandValues::of(appearance).accent_text;
```

## What you decide

| Point | What it means |
|---|---|
| One more value | From version 1.0 on it has to stay, like every other public name. |
| No stronger orange for high contrast | The brand values never follow high contrast. Text that has to follow it takes a colour of the theme itself. |

## Promises

| Promise | Kept by |
|---|---|
| The orange is the brand's, and readable on the page and on cards. | `BVA-015` |
| No other value changes. | `BVA-003`, `BVA-012` |

## The contract in prose

The theme offers the brand's values for applications that draw their own parts: distances, text styles, page widths, motion, surfaces,
chart colours and colour scales. All of that stays.

One value is new: the orange that the brand uses for text. It is a little darker than the orange of buttons in the light appearance and paler
in the dark ones, so that text can be read. Until now applications found it in Rune's set of colours. That place now holds the blue of
links, because Rune also colours selected rows with it.

Programs that do not use the orange for text need no change.
