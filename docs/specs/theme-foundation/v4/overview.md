# theme-foundation: overview (feature, v4)

Non-normative.

## What this delivers

A theme for every Rune Kit component: an application adds the crate, builds `ThemeOptions`, and shows
the brand's colours, corner radii, shadows, motion, control sizes and fonts in Light, Navy Dark or Deep
Dark. The person can switch while the application runs and loses nothing.

It does not yet look fully like projectious.work: icons (RM-4) and the colours of code and terminal
panels (RM-3) still come from Rune.

```rust
use rune_kit::KitCx;
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

// Keep both in the application's state.
let choice = AppearanceChoice::DeepDark;
let kit_theme = ThemeOptions::new().with_appearance(choice).kit_theme();

// In the view: cx.with_kit(&state.kit_theme, |cx| { ... })
// In the handler that changes the choice: tx.set_color_scheme(choice.color_scheme());
```

## Choices made here

1. **Focus ring: midnight in Light, pale midnight in both dark appearances.** The brand's
   accessibility page gives only the light value, `#1d3352`, which would be almost invisible on Navy
   Dark (1.2:1). The brand repository's design source names `midnight-12` for dark
   (`colors_and_type.css`, line 398), and its notes reject the accent colour because it already means
   "active". The projectious Hugo theme uses the accent anyway; this
   theme follows the brand repository.
2. **Status icons use the darker "on tint" colour.** The brand's light warning colour reaches only
   about 2.5:1 on white. The brand provides the "on tint" colour for such cases.
3. **Buttons and fields get a stronger edge.** The brand's border colour reaches 1.4:1 to 1.8:1, below
   the 3:1 that the edge of a control needs. Buttons and fields therefore use a darker or lighter step
   of the brand's own scales (`c.border_weak`), which reaches at least 3:1 against the page
   and the surface. Quiet borders, such as those of cards and dividers, keep the brand's colour. Rune
   draws outline buttons in the same colour as dividers, so they keep it too; both are recorded deviations.
4. **Dark warning colour.** Brand v3.0.2 has two. The theme uses `#eda44a`, the one defined for the
   warning role; `#e0a92a` belongs to the code colours.
5. **White on accent works only in Light for now.** In the dark appearances Rune uses one text colour both
   on the accent, where white would be right, and on pale contrast buttons, where dark is right. This
   feature keeps contrast buttons readable. Accent badges, also the count on rows that are dragged, then reach
   3.3:1 in Navy Dark and 3.8:1 in Deep Dark instead of 4.5:1. It is recorded as a deviation for RM-3 to
   solve.
6. **The smallest radius.** Rune has a radius below the brand's smallest. Both use the brand's 3 units.
7. **The system's accent colour is ignored.** A brand theme that turned green with the system setting
   would no longer be the brand's.
8. **Rune's regular control is the brand's compact one.** It is 32 units high, as the brand's compact control;
   the brand's default of 40 is Rune's `Large`. Rune's layouts are made for this height.

## Following the repository briefing

The briefing asks for an options value rather than separate functions, so that preferences (RM-5) can
join the appearance choice later without a breaking change. It also asks for the resolved `Kit` to be
available directly, and for scoped use, both covered here. Brand values are read from `brand.yaml`
and checked against the export.

## User interface

The crate has no interface of its own, so there are no alternatives to compare here (`SDD-013`). Where
and how people choose an appearance is the application's design. The example shows one plain way.

## Boundaries

`Kit` values that neither the fixtures nor `interfaces.toml` give come from Rune's own derivation and may
look plain. They are listed in `docs/token-coverage.toml`, so nobody has to guess what is brand and what is
not.
