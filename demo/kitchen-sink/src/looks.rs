//! The looks of the gallery: Rune's neutral one and the theme's appearances, each with the settings of the
//! person, for one view or side by side.

use rune::{El, TextStyle, col, row, text};
use rune_kit::{Kit, KitEnv};
use rune_theme_projectious::ThemeOptions;

use crate::G;
use crate::explorer::Appearance;
use crate::pose::inside;

/// What a person sets for all looks at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// More contrast, also where the system does not ask for it.
    pub contrast: bool,
}

/// One look, independent of the system's light or dark mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// Part of the element keys, so that each look finds its own menus and tooltips.
    pub id: &'static str,
    pub name: &'static str,
    neutral: bool,
    appearance: Appearance,
    dark: bool,
}

const fn look(id: &'static str, name: &'static str, neutral: bool, appearance: Appearance, dark: bool) -> Look {
    Look { id, name, neutral, appearance, dark }
}

/// The looks that a comparison shows: each of Rune's own beside the appearances of the same brightness.
pub static LOOKS: [Look; 5] = [
    look("rune-light", "Rune, light", true, Appearance::Light, false),
    look("light", "Light", false, Appearance::Light, false),
    look("rune-dark", "Rune, dark", true, Appearance::NavyDark, true),
    look("navy", "Navy Dark", false, Appearance::NavyDark, true),
    look("deep", "Deep Dark", false, Appearance::DeepDark, true),
];

impl Look {
    pub fn kit(&self, settings: Settings) -> &'static Kit {
        made(self.neutral, self.appearance, self.dark, settings)
    }
}

/// The `Kit` of the window: the chosen appearance, or Rune's neutral look instead of the theme.
pub fn window(s: &G, dark: bool, system_contrast: bool) -> &'static Kit {
    made(s.neutral, s.appearance, dark, effective(s, system_contrast))
}

/// The person's settings, or the system's where it asks for more.
pub fn effective(s: &G, system_contrast: bool) -> Settings {
    Settings { contrast: s.settings.contrast || system_contrast }
}

/// The only place that turns a look and its settings into a `Kit`. The stories need a `'static` one, so each
/// combination is built once and kept.
fn made(neutral: bool, appearance: Appearance, dark: bool, settings: Settings) -> &'static Kit {
    type Key = (bool, Appearance, bool, Settings, bool);
    thread_local! {
        static MADE: std::cell::RefCell<Vec<(Key, &'static Kit)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let srgb = rune::theme::blends_srgb();
    let key = (neutral, appearance, dark, settings, srgb);
    MADE.with_borrow_mut(|made| {
        if let Some((_, kit)) = made.iter().find(|(from, _)| *from == key) {
            return *kit;
        }
        let kit = if neutral {
            let kit = Kit::neutral(dark);
            if settings.contrast { kit.increased_contrast() } else { kit }
        } else {
            let env = KitEnv::new(dark).srgb_blend(srgb).increased_contrast(settings.contrast);
            ThemeOptions::new().with_appearance(appearance.choice()).kit(&env)
        };
        let kit: &'static Kit = Box::leak(Box::new(kit));
        made.push((key, kit));
        kit
    })
}

/// Width from which two looks stand beside each other.
const COLUMN: f32 = 480.0;

/// Room for a dialog inside the panel of its look.
const DIALOG: f32 = 420.0;

/// One example in every look, each on its own page colour. `build` draws the example with a `Kit` and puts its
/// open menus, dialogs and tooltips into the second list.
pub fn side_by_side(
    settings: Settings,
    overlays: &mut Vec<El>,
    build: impl Fn(&'static Kit, &mut Vec<El>) -> El,
) -> El {
    let panels = LOOKS.iter().map(|look| {
        let k = look.kit(settings);
        let mut above = Vec::new();
        let mut body = build(k, &mut above);
        let mut targets: Vec<String> = above.iter().flat_map(targets).collect();
        targets.sort_unstable();
        targets.dedup();
        for target in &targets {
            let own = format!("{target}@{}", look.id);
            for el in std::iter::once(&mut body).chain(&mut above) {
                rename(el, target, &own);
            }
        }
        let (anchored, free): (Vec<El>, Vec<El>) =
            above.into_iter().partition(|part| part.cold.rare_get().is_some_and(|rare| rare.above.is_some()));
        for (n, part) in anchored.into_iter().enumerate() {
            overlays.push(part.key(format!("above-{}-{n}", look.id)));
        }
        // A dialog covers the window, so each look shows its own inside its panel.
        let free = (!free.is_empty()).then(|| inside(free, DIALOG));
        col()
            .key(format!("look-{}", look.id))
            .w(0.0)
            .grow(1.0)
            .min_w(COLUMN)
            .gap(12.0)
            .padding(20.0)
            .radius(k.radius.xl)
            .fill(k.c.page)
            .border(1.0, k.c.border_muted)
            .child(
                text(look.name)
                    .key("look-name")
                    .font(TextStyle { weight: 600.0, ..k.ty.text_small })
                    .color(k.c.text_muted),
            )
            .child(body)
            .children(free)
    });
    // The last row may have fewer looks than the others: this keeps their panels as wide as the rest.
    let filler = col().key("look-filler").w(0.0).grow(1.0).min_w(COLUMN);
    row().key("looks").w_full().gap(16.0).flex_wrap().items_stretch().children(panels.collect::<Vec<_>>()).child(filler)
}

/// The keys of the elements that a menu, popover or tooltip stands next to or stays inside. Rune looks for the first
/// element with such a key in the whole window, so [`side_by_side`] gives it another name in each look. `cold`, `key`
/// and `children` are fields that Rune hides from its documentation: check them when the Rune revision changes.
fn targets(overlay: &El) -> Vec<String> {
    let Some(rare) = overlay.cold.rare_get() else { return Vec::new() };
    let anchor = rare.above.as_ref().map(|above| above.key.clone()).filter(|key| !key.is_empty());
    anchor.into_iter().chain(rare.above_boundary.clone()).collect()
}

/// Gives the element with the key `from` the key `to`, and lets an overlay that stands next to it follow.
fn rename(el: &mut El, from: &str, to: &str) {
    if let Some(rare) = el.cold.rare_get_mut_if_some() {
        if let Some(above) = rare.above.as_mut().filter(|above| above.key == from) {
            to.clone_into(&mut above.key);
        }
        if rare.above_boundary.as_deref() == Some(from) {
            rare.above_boundary = Some(to.to_owned());
        }
    }
    if el.key.as_deref() == Some(from) {
        *el = std::mem::replace(el, rune::el()).key(to.to_owned());
    }
    for child in &mut el.children {
        rename(child, from, to);
    }
}
