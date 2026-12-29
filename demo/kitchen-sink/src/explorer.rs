//! The kitchen sink as a small website: a header, pages with subpages at the side, and the open page.
//!
//! Active by default on `wasm32` and on native when launched with `--explorer`. Plain native
//! runs and `--scene` / `--snap` renders bypass this shell so headless golden diffs stay
//! untouched.

mod shell;

pub use shell::view;

use rune_theme_projectious::AppearanceChoice;

use crate::{G, pages, stories};

/// The view's size at the start. The theme's 14 unit text of controls then has the brand's 16.
pub const ZOOM: f32 = 1.15;
const ZOOM_STEPS: [f32; 7] = [0.8, 0.9, 1.0, ZOOM, 1.3, 1.5, 1.75];

/// Height of the header, in units of the view.
pub const BAR: f32 = 56.0;

/// The next larger or smaller size.
pub fn step_zoom(s: &mut G, larger: bool) {
    let next = if larger {
        ZOOM_STEPS.iter().find(|step| **step > s.zoom + 0.01)
    } else {
        ZOOM_STEPS.iter().rev().find(|step| **step < s.zoom - 0.01)
    };
    s.zoom = next.copied().unwrap_or(s.zoom);
}

/// The keys of a browser: Cmd or Ctrl with plus, minus and zero.
pub fn zoom_key(s: &mut G, ev: &rune::KeyEvent) -> bool {
    if ev.is_command('+') || ev.is_command('=') {
        step_zoom(s, true);
    } else if ev.is_command('-') {
        step_zoom(s, false);
    } else if ev.is_command('0') {
        s.zoom = ZOOM;
    } else {
        return false;
    }
    true
}

/// What the toolbar offers: the choices of the theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    NavyDark,
    DeepDark,
}

impl Appearance {
    pub const ALL: [Appearance; 4] = [Self::System, Self::Light, Self::NavyDark, Self::DeepDark];
    pub const NAMES: [&str; 4] = ["System", "Light", "Navy Dark", "Deep Dark"];

    pub fn choice(self) -> AppearanceChoice {
        match self {
            Self::System => AppearanceChoice::System,
            Self::Light => AppearanceChoice::Light,
            Self::NavyDark => AppearanceChoice::NavyDark,
            Self::DeepDark => AppearanceChoice::DeepDark,
        }
    }

    pub fn is_dark(self, system_dark: bool) -> bool {
        self.choice().resolve(system_dark).is_dark()
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    /// The appearance named on the command line: `light`, `navy` or `deep`.
    pub fn from_args() -> Self {
        let named = |name: &str| rune::extra_args().iter().any(|a| a == name);
        match () {
            () if named("light") => Self::Light,
            () if named("navy") => Self::NavyDark,
            () if named("deep") => Self::DeepDark,
            () => Self::System,
        }
    }
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    needle.is_empty()
        || haystack
            .as_bytes()
            .windows(needle.len())
            .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

/// Whether every word of `query` is in one of the texts.
fn matches(query: &str, texts: &[&str]) -> bool {
    query.split_whitespace().all(|word| texts.iter().any(|text| contains_ignore_ascii_case(text, word)))
}

/// The pages that a search finds, each with the examples to list below it. A page whose own name matches lists
/// none; without a search every page is found.
pub fn found(query: &str) -> Vec<(&'static pages::Page, Vec<&'static str>)> {
    pages::all()
        .filter_map(|page| {
            let own = matches(query, &[page.title, page.lead]);
            let examples: Vec<_> = if own {
                Vec::new()
            } else {
                page.stories().filter(|id| matches(query, &[id, &pages::label(id), page.title])).collect()
            };
            (own || !examples.is_empty()).then_some((page, examples))
        })
        .collect()
}

/// The name of a page or an example, if there is one like it.
pub fn known(id: &str) -> Option<&'static str> {
    pages::all().map(|page| page.id).chain(stories::SCENES.iter().map(|(id, _)| *id)).find(|other| *other == id)
}

/// Opens the start page (`index`), a page, or one example.
pub fn select_story(s: &mut G, id: &'static str) {
    if let Some((_, setup)) = stories::SCENES.iter().find(|(scene_id, _)| *scene_id == id) {
        setup(s);
    } else if id == "index" || pages::all().any(|page| page.id == id) {
        s.story = id;
    } else {
        return;
    }
    // A scene opens its popup for a picture. On a website the reader opens it.
    s.open = None;
    s.menu_at = None;
    s.link_popover = None;
    s.link_hover = None;
    s.field_menu = None;
    s.popup_menu = None;
    s.tree_menu = None;
    s.table_menu = None;
    s.combo = Default::default();
    s.combo_animated = Default::default();
    s.combo_localized = Default::default();
    for key in ["kp-tip", "kp-list", "fm-preview"] {
        s.on.remove(key);
    }
    sync_hash(id);
}

/// Applies URL hash (`#<story-id>`) and query parameters (`?theme=light|navy|deep&kit=neutral`)
/// when running in a browser.
pub fn init_from_browser(s: &mut G) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(theme) = browser_query("theme") {
            match theme.as_str() {
                "light" => s.appearance = Appearance::Light,
                "dark" | "navy" => s.appearance = Appearance::NavyDark,
                "deep" => s.appearance = Appearance::DeepDark,
                "system" => s.appearance = Appearance::System,
                _ => {}
            }
        }
        if let Some(kit_name) = browser_query("kit") {
            s.neutral = kit_name == "neutral";
        }
        if let Some(hash) = browser_hash() {
            let trimmed = hash.trim();
            if let Some(id) = known(trimmed) {
                select_story(s, id);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = s;
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function galleryHash() {
    if (typeof window === 'undefined' || !window.location) return '';
    return decodeURIComponent((window.location.hash || '').replace(/^#/, ''));
}
export function galleryQuery(name) {
    if (typeof window === 'undefined' || !window.location) return '';
    const v = new URLSearchParams(window.location.search).get(name);
    return v ? v.toLowerCase() : '';
}
export function gallerySetHash(story) {
    if (typeof window === 'undefined' || !window.history || !window.location) return;
    const next = story === 'index'
        ? window.location.pathname + window.location.search
        : window.location.pathname + window.location.search + '#' + encodeURIComponent(story);
    try { window.history.replaceState(null, '', next); } catch {}
}
export function gallerySetColorScheme(dark) {
    if (typeof document === 'undefined' || !document.documentElement) return;
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
}
")]
extern "C" {
    #[wasm_bindgen(js_name = galleryHash)]
    fn js_gallery_hash() -> String;
    #[wasm_bindgen(js_name = galleryQuery)]
    fn js_gallery_query(name: &str) -> String;
    #[wasm_bindgen(js_name = gallerySetHash)]
    fn js_gallery_set_hash(story: &str);
    #[wasm_bindgen(js_name = gallerySetColorScheme)]
    fn js_gallery_set_color_scheme(dark: bool);
}

#[cfg(target_arch = "wasm32")]
fn browser_hash() -> Option<String> {
    let h = js_gallery_hash();
    if h.is_empty() { None } else { Some(h) }
}

#[cfg(target_arch = "wasm32")]
fn browser_query(name: &str) -> Option<String> {
    let q = js_gallery_query(name);
    if q.is_empty() { None } else { Some(q) }
}

fn sync_hash(story: &str) {
    #[cfg(target_arch = "wasm32")]
    js_gallery_set_hash(story);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = story;
}

fn sync_color_scheme(dark: bool) {
    #[cfg(target_arch = "wasm32")]
    js_gallery_set_color_scheme(dark);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = dark;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_finds_pages_and_examples() {
        assert_eq!(found("").len(), pages::all().count());
        let dialogs = found("dialogs");
        assert!(dialogs.iter().any(|(page, examples)| page.id == "page-dialogs" && examples.is_empty()));
        let states = found("checkbox states");
        assert!(states.iter().any(|(_, examples)| examples.contains(&"ui-checkbox--states")));
        assert!(found("no such component").is_empty());
    }
}
