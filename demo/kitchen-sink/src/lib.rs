//! Every standard component of Rune in the projectious.work theme: Rune's own component gallery with
//! the theme, its appearances and a few more stories. `README.md` lists what differs from Rune's.

#![forbid(unsafe_code)]

pub mod copying;
pub mod explorer;
#[cfg(test)]
mod families;
pub mod late_parts;
pub mod looks;
#[cfg(not(target_arch = "wasm32"))]
pub mod measure;
pub mod pages;
pub mod pose;
mod stories;

use std::collections::{HashMap, HashSet};

use rune::{AppSpec, Cx, El, TextEdit, col};
use rune_theme_projectious::Preferences;

pub struct G {
    pub story: &'static str,
    /// Toggled things by key (switches, checkboxes, expanded items).
    pub on: HashSet<String>,
    /// Picked values by group key (radio groups, selects, segmented controls, tabs).
    pub pick: HashMap<String, String>,
    /// Numeric values by key (sliders).
    pub values: HashMap<String, f32>,
    /// The open overlay, by key.
    pub open: Option<String>,
    /// Context menu anchor from a story's `on_secondary_press`.
    pub menu_at: Option<rune::PointerPress>,
    /// Link popover state (`url`, `[left, top, width, height]`) from `Tx::link_rect`.
    pub link_popover: Option<(String, [f32; 4])>,
    /// Link hover preview state (`url`, `[left, top, width, height]`) from `Markdown::on_link_hover`.
    pub link_hover: Option<(String, [f32; 4])>,
    pub edits: [TextEdit; 12],
    pub read_only_edits: [TextEdit; 2],
    pub nowrap_code: TextEdit,
    pub align_y_edits: [TextEdit; 4],
    pub key_preview_edit: TextEdit,
    pub field_menu_edit: TextEdit,
    pub field_menu: Option<rune::FieldMenuRequest>,
    pub field_menu_last: Option<String>,
    pub popup_menu: Option<rune::PopupMenuRequest>,
    pub popup_menu_last: Option<String>,
    pub popup_menu_theme: String,
    pub focus_caret_edit: TextEdit,
    pub aria_combo_edit: TextEdit,
    pub scrub_xyz: [rune_kit::NumberFieldState; 3],
    pub combo: rune_kit::ComboboxState,
    pub combo_animated: rune_kit::ComboboxState,
    pub combo_localized: rune_kit::ComboboxState,
    /// The sidebar reorder story's state.
    pub reorder: stories::sidebar::ReorderDemo,
    /// The file tree story's files.
    pub files: rune_kit::TreeModel<rune_kit::FileNode<()>>,
    /// The scrollable tree story's files.
    pub scroll_files: rune_kit::TreeModel<rune_kit::FileNode<()>>,
    /// The lazy-branches tree story's files and loaded folder ids.
    pub lazy_files: rune_kit::TreeModel<rune_kit::FileNode<()>>,
    pub lazy_loaded: HashSet<String>,
    /// The checkbox tree story's files and checked leaf ids.
    pub checkbox_files: rune_kit::TreeModel<rune_kit::FileNode<()>>,
    pub checkbox_checked: HashSet<String>,
    /// Open tree context menu: (story key, row id, anchor point).
    pub tree_menu: Option<(&'static str, String, rune::PointerPress)>,
    /// Last context-menu action picked in the tree story.
    pub tree_action: Option<String>,
    /// The split-view story's sidebar and inspector panes.
    pub split_sidebar: rune_kit::PaneState,
    pub split_inspector: rune_kit::PaneState,
    /// The table options story's state, row count and open row context menu.
    pub table: rune_kit::TableState,
    pub table_rows: usize,
    pub table_menu: Option<(&'static str, String, rune::PointerPress)>,
    /// The diff stories' state and most recent comment anchor.
    pub diff: rune_kit::diff::DiffState,
    pub diff_custom: rune_kit::diff::DiffState,
    pub diff_scroll: rune_kit::diff::DiffState,
    pub diff_comment: Option<rune_kit::diff::LineRange>,
    /// The image decode story's cache and sample handles.
    pub images: stories::images::ImageDemo,
    /// Rune's neutral look instead of the theme, to compare.
    pub neutral: bool,
    /// Every look side by side instead of the chosen one.
    pub compare: bool,
    /// What the person sets for every look; what is not set follows the system.
    pub preferences: Preferences,
    /// State of the stories in `stories/more.rs`.
    pub more: stories::more::More,
    /// A copy as HTML or Markdown on its way to the clipboard.
    pub copying: Option<copying::Pending>,
    /// State of the screens in `stories/screens.rs`.
    pub screens: stories::screens::Screens,
    pub states: stories::states::States,
    pub colours: stories::colours::Colours,
    /// Short messages in the corner of the window.
    pub notes: stories::notes::Notes,
    pub late_parts: late_parts::LateParts,
    /// The guided measurement, while it runs.
    #[cfg(not(target_arch = "wasm32"))]
    pub run: Option<measure::Run>,
    /// Size of the whole view, as the zoom of a browser.
    pub zoom: f32,
    /// Interactive explorer shell (enabled on wasm32 or with `--explorer`).
    pub explorer: bool,
    /// Live light/dark override for the explorer toolbar.
    pub appearance: explorer::Appearance,
    /// Sidebar story search input state.
    pub search: TextEdit,
    /// Whether the explorer sidebar is open.
    pub sidebar_open: bool,
    /// Whether the sidebar shows the accessibility preferences below the two switches.
    pub preferences_open: bool,
    /// Live tuning knobs (`⌘⇧K`).
    pub knobs: rune_knobs::Knobs,
}

impl G {
    pub fn is(&self, key: &str) -> bool {
        self.on.contains(key)
    }
    pub fn flip(&mut self, key: &str) {
        if !self.on.remove(key) {
            self.on.insert(key.to_owned());
        }
    }
    pub fn picked<'a>(&'a self, group: &str, default: &'a str) -> &'a str {
        self.pick.get(group).map_or(default, String::as_str)
    }
    pub fn value(&self, key: &str, default: f32) -> f32 {
        self.values.get(key).copied().unwrap_or(default)
    }
    pub fn set_value(&mut self, key: &str, v: f32) {
        self.values.insert(key.to_owned(), v);
    }
    pub fn toggle_open(&mut self, key: &str) {
        self.open = if self.open.as_deref() == Some(key) { None } else { Some(key.to_owned()) };
    }
}

/// The values of all arguments such as `open=NAME`.
fn args(name: &str) -> impl Iterator<Item = String> + '_ {
    rune::extra_args().iter().filter_map(move |a| Some(a.strip_prefix(name)?.strip_prefix('=')?.to_owned()))
}

/// The start of the app: the start page, or the page or example after `page=`.
fn init() -> G {
    let mut s = state();
    if let Some(id) = args("page").next().and_then(|id| explorer::known(&id)) {
        explorer::select_story(&mut s, id);
        // A picture shows the first frame, so its images are decoded before.
        s.images.enter(true);
    }
    // For pictures: `open=motion-dialog` starts with that dialog or menu open.
    s.open = args("open").next();
    s.on.extend(args("on"));
    s
}

/// Whether the command line has this word.
fn flag(name: &str) -> bool {
    rune::extra_args().iter().any(|a| a == name)
}

/// `contrast` and `--reduced-motion` on the command line.
fn preferences_from_args() -> Preferences {
    let mut preferences = Preferences::new();
    preferences.high_contrast = flag("contrast").then_some(true);
    preferences.reduced_motion = flag("--reduced-motion").then_some(true);
    preferences
}

fn state() -> G {
    G {
        story: "index",
        on: HashSet::new(),
        pick: HashMap::new(),
        values: HashMap::new(),
        open: None,
        menu_at: None,
        link_popover: None,
        link_hover: None,
        edits: Default::default(),
        read_only_edits: [
            TextEdit::new("https://api.example.com/v1/workspaces/rune"),
            TextEdit::new(
                "fn preview(input: &str) -> usize {
    // Move with arrows, Shift+arrows, Home/End, or word steps.
    input.lines().count()
}",
            ),
        ],
        nowrap_code: TextEdit::new(stories::NOWRAP_CODE),
        align_y_edits: [
            TextEdit::new("Vertically centred single-line text"),
            TextEdit::new(""),
            TextEdit::new("Bottom-aligned (Align::End)"),
            TextEdit::new("Default top-aligned (Align::Start)"),
        ],
        key_preview_edit: TextEdit::new(""),
        field_menu_edit: TextEdit::new("Select text, right-click or press Shift+F10"),
        field_menu: None,
        field_menu_last: None,
        popup_menu: None,
        popup_menu_last: None,
        popup_menu_theme: "system".into(),
        focus_caret_edit: TextEdit::new(stories::focus_caret_sample()),
        aria_combo_edit: TextEdit::new("Ap"),
        scrub_xyz: [
            rune_kit::NumberFieldState::new(Some(12.5)),
            rune_kit::NumberFieldState::new(Some(-4.0)),
            rune_kit::NumberFieldState::new(Some(1.0)),
        ],
        combo: Default::default(),
        combo_animated: Default::default(),
        combo_localized: Default::default(),
        reorder: Default::default(),
        files: files(),
        scroll_files: scroll_files(),
        lazy_files: lazy_files(),
        lazy_loaded: HashSet::new(),
        checkbox_files: checkbox_files(),
        checkbox_checked: checkbox_checked(),
        tree_menu: None,
        tree_action: None,
        split_sidebar: rune_kit::PaneState::new(180.0).range(120.0, 280.0),
        split_inspector: rune_kit::PaneState::new(170.0).range(120.0, 260.0),
        table: {
            let mut t = rune_kit::TableState::new().key("log-table").multi_select(true);
            t.select("log-15");
            t
        },
        table_rows: 16,
        table_menu: None,
        diff: stories::sample_diff(),
        diff_custom: stories::custom_diff(),
        diff_scroll: stories::scroll_bars_diff(),
        diff_comment: None,
        images: stories::images::ImageDemo::default(),
        neutral: flag("neutral"),
        compare: flag("compare"),
        preferences: preferences_from_args(),
        more: Default::default(),
        copying: None,
        screens: Default::default(),
        states: Default::default(),
        colours: Default::default(),
        notes: Default::default(),
        late_parts: Default::default(),
        #[cfg(not(target_arch = "wasm32"))]
        run: None,
        zoom: explorer::ZOOM,
        // Pictures of one story are without the shell. Rune keeps `--scene` out of `extra_args`.
        explorer: !std::env::args().any(|a| a == "--scene"),
        appearance: explorer::Appearance::from_args(),
        search: TextEdit::new(""),
        sidebar_open: true,
        preferences_open: false,
        knobs: rune_knobs::Knobs::default(),
    }
}

/// The acme-web checkout Desktop's Files panel shows, `src/util` open on `format.ts`.
fn files() -> rune_kit::TreeModel<rune_kit::FileNode<()>> {
    let paths = [".git/HEAD", "src/util/format.ts", "src/money.ts", "src/index.ts", "package.json", "README.md"];
    let mut m = rune_kit::FileTree::new().compact_folders(false).build(paths.map(|p| (p, ())));
    m.expand_to("src/util/format.ts");
    m.select("src/util/format.ts");
    m
}

/// A deeper checkout that overflows its viewport, for the scrollable tree and context-menu story.
fn scroll_files() -> rune_kit::TreeModel<rune_kit::FileNode<()>> {
    let paths = [
        "crates/rune/src/el.rs",
        "crates/rune/src/focus.rs",
        "crates/rune/src/runtime.rs",
        "crates/rune-kit/src/scroll_bar.rs",
        "crates/rune-kit/src/tree.rs",
        "crates/rune-kit/src/tree/meta.rs",
        "crates/rune-kit/src/tree/view.rs",
        "crates/rune-kit/src/overlays/menu.rs",
        "crates/rune-kit/src/overlays/popover.rs",
        "examples/kit-gallery/src/main.rs",
        "examples/kit-gallery/src/stories.rs",
        "themes/opencode/src/icons.rs",
        "themes/opencode/src/tree_icons.rs",
        "Cargo.toml",
        "CHANGELOG.md",
        "README.md",
    ];
    let mut m = rune_kit::FileTree::new().key("scroll-files").build(paths.map(|p| (p, ())));
    m.expand_all();
    m.select("crates/rune-kit/src/tree/view.rs");
    m
}

/// A file tree with unloaded and empty folder branches for `rune-tree--lazy-branches`.
pub(crate) fn lazy_files() -> rune_kit::TreeModel<rune_kit::FileNode<()>> {
    use rune_kit::{FileNode, TreeModel};
    let dir = |name: &str, path: &str| FileNode { name: name.into(), path: path.into(), dir: true, data: None };
    let file = |name: &str, path: &str| FileNode { name: name.into(), path: path.into(), dir: false, data: Some(()) };
    let mut m = TreeModel::new().key("lazy-files");
    m.insert_branch(None, "remote", dir("remote", "remote"));
    m.insert_branch(None, "empty", dir("empty", "empty"));
    m.insert_branch(None, "src", dir("src", "src"));
    m.insert(Some("src"), "src/main.rs", file("main.rs", "src/main.rs"));
    m.insert(None, "README.md", file("README.md", "README.md"));
    m.set_expanded("src", true);
    m.select("remote");
    m
}

/// A file tree with tri-state checkboxes for `rune-tree--checkboxes`.
pub(crate) fn checkbox_files() -> rune_kit::TreeModel<rune_kit::FileNode<()>> {
    let paths = [
        "src/app.rs",
        "src/tree.rs",
        "src/theme.rs",
        "tests/smoke.rs",
        "tests/a11y.rs",
        "docs/guide.md",
        "docs/api.md",
        "Cargo.toml",
        "README.md",
    ];
    let mut m = rune_kit::FileTree::new().key("checkbox-files").compact_folders(false).build(paths.map(|p| (p, ())));
    m.set_expanded("src", true);
    m.set_expanded("tests", true);
    m.select("src");
    m
}

/// Initial checked leaves for `rune-tree--checkboxes`: `src` is partly checked, `tests` is
/// checked, and `docs` is unchecked.
pub(crate) fn checkbox_checked() -> HashSet<String> {
    ["src/app.rs", "src/theme.rs", "tests/smoke.rs", "tests/a11y.rs", "Cargo.toml"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}

fn view(s: &G, cx: &mut Cx<G>) -> El {
    #[cfg(not(target_arch = "wasm32"))]
    measure::page(s.story, cx.window_size());
    if let Some(reduced) = s.preferences.reduced_motion {
        cx.reduced_motion(reduced);
    }
    if s.states.wheels.unsettled() {
        cx.wake_at_unix(cx.unix_ms() + 20);
    }
    let dark = s.appearance.is_dark(cx.system_dark());
    let preferences = looks::effective(s.preferences, cx);
    s.states.wheels.calm.set(preferences.reduced_motion == Some(true));
    let k = looks::window(s, dark, preferences);
    if s.story == "rune-tooltip--help-arrow" {
        cx.help_look(
            rune_kit::TooltipStyle::from_kit(k, rune_kit::TooltipAppearance::Compact)
                .help_look()
                .side(rune::Side::Top)
                .arrow(5.0),
        );
    }
    let mut overlays = Vec::new();
    let frame = if s.explorer {
        let frame = explorer::view(s, cx, k, dark, preferences, &mut overlays);
        stories::field_menu::mount_live_field_menu(s, k, &mut overlays);
        stories::popup_menu::mount_live_popup_menu(s, k, &mut overlays);
        frame
    } else {
        let [top, right, bottom, left] = cx.safe_area();
        let bottom = bottom.max(cx.keyboard_inset());
        let body = stories::render(s, k, &mut overlays);
        stories::field_menu::mount_live_field_menu(s, k, &mut overlays);
        stories::popup_menu::mount_live_popup_menu(s, k, &mut overlays);
        if s.story == "index" {
            col().key("frame").w_full().h_full().pt(top).pr(right).pb(bottom).pl(left).fill(k.c.page).child(body)
        } else {
            // Storybook's decorator: the page colour and 24 px of padding around the story.
            col()
                .key("frame")
                .fill(k.c.page)
                .pt(24.0 + top)
                .pr(24.0 + right)
                .pb(24.0 + bottom)
                .pl(24.0 + left)
                .child(body)
        }
    };
    stories::states::panels(s, cx, &mut overlays);
    stories::notes::layer(s, k, &mut overlays);
    if s.knobs.open {
        let kst = if dark { rune_knobs::Style::dark() } else { rune_knobs::Style::light() };
        overlays.push(rune_knobs::layer(&s.knobs, stories::KNOB_GROUPS, kst, |s: &mut G| &mut s.knobs));
    }
    rune_kit::root(frame, overlays)
}

fn on_key(s: &mut G, ev: &rune::KeyEvent, tx: &mut rune::Tx) -> bool {
    if copying::key(s, ev, tx) {
        return true;
    }
    if s.explorer && explorer::zoom_key(s, ev) {
        return true;
    }
    rune_knobs::key(&mut s.knobs, ev)
}

pub fn build_app() -> rune::App<G> {
    let app = rune::App::new(AppSpec {
        scenes: stories::SCENES,
        setup: Some(|s, waker| {
            late_parts::LateParts::connect(&waker);
            s.images.set_waker(waker.clone());
            s.states.media.math.set_waker(waker);
            if s.explorer {
                explorer::init_from_browser(s);
            }
            #[cfg(not(target_arch = "wasm32"))]
            measure::prepare(s);
        }),
        poll: Some(|s, now, tx| {
            if (s.explorer || s.story == "index" || s.story == "rune-image--decode") && !s.images.is_loaded() {
                s.images.enter(false);
            }
            #[cfg(not(target_arch = "wasm32"))]
            let moved = measure::tick(s, now, tx);
            #[cfg(target_arch = "wasm32")]
            let moved = false;
            let copies = copying::tick(s, tx);
            let formulas = s.states.media.math.changed();
            let late_parts = s.late_parts.changed();
            let wheels = s.states.wheels.tick(now, tx);
            s.notes.tick(now, tx) || moved || copies || formulas || late_parts || wheels
        }),
        fonts: rune_theme_projectious::FONTS,
        families: rune_theme_projectious::FAMILIES,
        on_key: Some(on_key),
        ..AppSpec::new("projectious.work kitchen sink", (1360.0, 900.0), init, view)
    })
    .titlebar(rune::Titlebar::new(explorer::BAR))
    .on_field_menu(|s: &mut G, req, _| {
        s.field_menu = Some(req);
        s.on.remove("fm-preview");
    })
    .on_popup_menu(|s: &mut G, req, _| {
        s.popup_menu = Some(req);
    });
    #[cfg(not(target_arch = "wasm32"))]
    let app = app.on_ready(measure::start);
    app
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    #[cfg(target_arch = "wasm32")]
    if let Err(error) = build_app().try_run() {
        log_error(&error);
    }
    #[cfg(not(target_arch = "wasm32"))]
    build_app().run();
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(message: &str);
}

#[cfg(test)]
mod gallery_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every story builds in each appearance and in the neutral look (no GPU needed).
    #[test]
    fn every_story_builds() {
        for neutral in [false, true] {
            for appearance in explorer::Appearance::ALL {
                let mut s = init();
                s.neutral = neutral;
                s.appearance = appearance;
                for (id, setup) in stories::SCENES {
                    setup(&mut s);
                    let k = looks::window(&s, appearance.is_dark(false), Preferences::new());
                    let mut layer = Vec::new();
                    let _ = stories::render(&s, k, &mut layer);
                    assert_eq!(s.story, *id);
                }
            }
        }
    }

    /// One running application switches between stories of very different size, scrolls, comes to rest
    /// and moves the pointer. Rune revision `24916ef` panicked here ("index out of bounds" in its
    /// paint code): at rest it compacted its element slots and kept the old paint order.
    /// `part` of 4, so that the parts run at the same time.
    fn switch_stories(part: usize) {
        let mut rt = build_app().headless_runtime((1280.0, 820.0), rune::Env::new(false, 2.0));
        rt.update(|s, _| s.explorer = true);
        rt.frame(0.0);
        let scenes = &stories::SCENES[part * stories::SCENES.len() / 4..(part + 1) * stories::SCENES.len() / 4];
        for (i, (id, _)) in scenes.iter().enumerate() {
            // Every story follows the page with all its neighbours, or the story before.
            let page = pages::page_of(id).expect("a page").id;
            let stops = match i % 8 {
                0 => vec!["index", page, *id],
                4 => vec![page, *id],
                _ => vec![*id],
            };
            for stop in stops {
                println!("{stop}");
                rt.update(|s, _| explorer::select_story(s, stop));
                rt.frame(0.016);
                rt.wheel(800.0, 500.0, 600.0);
                rt.frame(0.016);
                // What a window does once nothing moves, then the pointer comes back.
                rt.rest();
                rt.pointer_move(800.0, 300.0 + (i % 40) as f32 * 10.0);
                rt.frame(0.016);
                rt.frame(0.4);
            }
        }
    }

    /// Opens a story in the window of the website.
    fn open_story(id: &'static str) -> rune::Runtime<G> {
        open_story_in(id, 900.0)
    }

    /// The same in a window of this height. A high one shows a whole page, so nothing has to scroll.
    fn open_story_in(id: &'static str, height: f32) -> rune::Runtime<G> {
        let mut rt = build_app().headless_runtime((1280.0, height), rune::Env::new(false, 1.0));
        rt.update(|s, _| {
            s.explorer = true;
            explorer::select_story(s, id);
            s.open = None;
        });
        rt.frame(0.1);
        rt
    }

    /// Drags across the first text of the open page that starts like this, then copies.
    fn drag_and_copy(rt: &mut rune::Runtime<G>, start: &str) -> Option<String> {
        let board = rune::clipboard::memory();
        rt.use_clipboard(&board);
        let shown = rt.elements().into_iter().find(|e| {
            e.path.contains("/page/") && e.visible[3] > 4.0 && e.text.as_ref().is_some_and(|t| t.starts_with(start))
        });
        let e = shown.unwrap_or_else(|| panic!("no text starts with {start}"));
        let [x, y, w, h] = e.visible;
        let line = e.text_style.as_ref().map_or(h, |style| style.line_height).min(h);
        let (left, middle) = (x + e.inset[0] + 1.0, y + e.inset[1] + line / 2.0);
        rt.pointer_down(left, middle);
        rt.pointer_move(x + w / 2.0, middle);
        rt.pointer_move(x + w - 1.0, middle);
        rt.pointer_up(x + w - 1.0, middle);
        let mut key = rune::KeyEvent::from(rune::Key::Text("c".into()));
        key.mods.cmd = true;
        rt.key(key);
        rt.frame(0.1);
        board.text().map(|text| text.to_string())
    }

    #[test]
    fn content_can_be_selected_and_copied() {
        for (id, start) in [
            ("page-buttons", "Buttons"),
            ("page-buttons", "Start an action."),
            ("page-article", "Good tools"),
            ("page-article", "Software for"),
            ("page-dashboard", "Mobile app"),
            ("page-tables", "Tables"),
            ("page-markdown", "Markdown"),
        ] {
            let copied = drag_and_copy(&mut open_story_in(id, 9000.0), start).unwrap_or_default();
            // A whole list item keeps its marker.
            assert!(copied.trim_start_matches("- ").starts_with(start), "{id}: {start:?} gives {copied:?}");
        }
    }

    /// Selecting must not take the click that selects a row.
    #[test]
    fn a_click_on_a_cell_still_selects_its_row() {
        let mut rt = open_story_in("page-dashboard", 9000.0);
        let cell = rt
            .elements()
            .into_iter()
            .find(|e| e.path.contains("/page/") && e.text.as_deref() == Some("Mobile app"))
            .expect("a cell");
        let [x, y, w, h] = cell.visible;
        rt.pointer_down(x + w / 2.0, y + h / 2.0);
        rt.pointer_up(x + w / 2.0, y + h / 2.0);
        rt.frame(0.1);
        assert!(rt.state.screens.projects.is_selected("Mobile app"));
    }

    /// Selects the whole page and presses the copy keys; what is on the clipboard then.
    fn copy_page(id: &'static str, shift: bool, alt: bool) -> rune::ClipboardContent {
        let mut rt = open_story_in(id, 9000.0);
        let board = rune::clipboard::memory();
        rt.use_clipboard(&board);
        rt.click("page-title");
        let mut all = rune::KeyEvent::from(rune::Key::Command('a'));
        all.mods.cmd = true;
        rt.key(all);
        rt.frame(0.1);
        let mut key = rune::KeyEvent::from(rune::Key::Command('c'));
        key.mods.cmd = true;
        key.mods.shift = shift;
        key.mods.alt = alt;
        rt.key(key);
        for _ in 0..8 {
            rt.frame(0.05);
        }
        board.content().expect("a copy")
    }

    #[test]
    fn a_whole_page_copies_as_text_html_and_markdown() {
        let plain = copy_page("page-dashboard", false, false);
        assert!(plain.text().contains("Mobile app\tTom Berger\tAt risk"), "{}", plain.text());
        assert!(plain.html().is_some_and(|html| html.contains("<td>Tom Berger</td>")));
        let html = copy_page("page-dashboard", true, false);
        assert!(html.text().contains("<h2>Dashboard</h2>") && html.html().is_some(), "{}", html.text());
        let markdown = copy_page("page-dashboard", true, true);
        assert!(markdown.text().contains("## Dashboard\n"), "{}", markdown.text());
        assert!(markdown.text().contains("| Mobile app | Tom Berger | At risk | 41% | 2 Feb |"), "{}", markdown.text());
    }

    /// The label of a button can be selected, a click still presses it, and it keeps the arrow.
    #[test]
    fn a_button_with_selectable_text_still_works() {
        let mut rt = open_story_in("ui-toast--all-examples", 9000.0);
        let label = rt.elements().into_iter().find(|e| e.path.contains("toast-Saved/")).expect("the label");
        let [x, y, w, h] = label.visible;
        rt.pointer_move(x + w / 2.0, y + h / 2.0);
        rt.frame(0.1);
        assert_eq!(rt.cursor(), rune::Cursor::Default);
        rt.click("toast-Saved");
        rt.frame(0.1);
        assert_eq!(rt.state.notes.titles(), ["Changes saved"]);
        let text = label.text.expect("text");
        assert_eq!(drag_and_copy(&mut rt, &text), Some(text));
    }

    #[test]
    fn toasts_come_change_and_go() {
        let mut rt = open_story("ui-toast--all-examples");
        let mut press = |key: &str, wait: f64| {
            rt.click(key);
            rt.frame(0.1);
            rt.frame(wait);
            rt.frame(0.1);
            rt.state.notes.titles().join(", ")
        };
        assert_eq!(press("toast-Download", 60.0), "Download started", "it waits for an answer");
        assert_eq!(press("toast-Saved", 0.1), "Download started, Changes saved");
        assert_eq!(press("toast-Saving", 0.1), "Download started, Saving changes…");
        assert_eq!(press("toast-Unsaved", 3.0), "Download started, Unsaved changes, Changes saved");
        assert_eq!(press("toast-Unsaved", 6.0), "Download started, Unsaved changes");
    }

    #[test]
    fn the_measurement_visits_its_pages() {
        let mut rt = open_story("page-cards");
        rt.update(measure::toggle_run);
        rt.frame(0.1);
        for id in measure::PAGES {
            assert_eq!(rt.state.story, id);
            rt.frame(12.0);
        }
        assert_eq!(rt.state.story, "index");
        assert!(rt.state.run.is_none());
        rt.frame(0.1);
        assert_eq!(rt.state.notes.titles(), ["Measurement is done"]);
    }

    #[test]
    fn tooltips_open_under_the_pointer() {
        for (id, key) in [
            ("ui-tooltip--simple", "tip-simple"),
            ("ui-tooltip--with-keybind", "tip-keybind"),
            ("ui-tooltip--path", "tip-path"),
            ("ui-tooltip--title-description", "tip-title-description"),
        ] {
            let mut rt = open_story(id);
            let (x, y) = rt.find(&format!("{key}-button")).expect("the button");
            rt.pointer_move(x, y);
            rt.frame(0.1);
            rt.frame(1.0);
            assert_eq!(rt.state.open.as_deref(), Some(key));
            rt.pointer_move(5.0, 890.0);
            rt.frame(0.1);
            rt.frame(1.0);
            assert_eq!(rt.state.open, None, "{key} stays open");
        }
    }

    /// The palette opens the dialog, a cell of the honeycomb gives the new colour, and OK puts it to use.
    #[test]
    fn the_colour_dialog_applies_its_colour() {
        let mut rt = build_app().headless_runtime((1280.0, 900.0), rune::Env::new(false, 1.0));
        rt.update(|s, _| {
            s.explorer = true;
            explorer::select_story(s, "projectious-colour-choice--palette-and-dialog");
            s.open = Some("colour-menu".into());
        });
        let press = |rt: &mut rune::Runtime<G>, key: &str| {
            for _ in 0..5 {
                rt.frame(0.2);
            }
            rt.click(key);
            rt.frame(0.1);
        };
        let before = rt.state.colours.applied_hex();
        press(&mut rt, "colour-more");
        assert_eq!(rt.state.open.as_deref(), Some("colour-dialog"));
        rt.update(|s, _| s.flip("colour-standard"));
        press(&mut rt, "grey-12");
        assert_eq!(rt.state.colours.applied_hex(), before, "only OK applies");
        press(&mut rt, "colour-ok");
        assert_eq!(rt.state.colours.applied_hex().as_deref(), Some("#000000"));
        assert_eq!(rt.state.open, None);
    }

    /// Pages come to rest and draw nothing then, apart from those that show running work. Anything else would
    /// keep the graphics processor busy for nothing. The window is high enough for all examples of a page.
    /// `part` of 4, so that the parts run at the same time.
    fn come_to_rest(part: usize) {
        for id in ["index"].into_iter().chain(pages::all().map(|p| p.id)).skip(part).step_by(4) {
            // A new window for each: Rune's own debug check can fail when pages change at an unlucky moment.
            let mut rt = build_app().headless_runtime((1280.0, 9000.0), rune::Env::new(false, 1.0));
            rt.update(|s, _| {
                s.explorer = true;
                explorer::select_story(s, id);
            });
            for _ in 0..20 {
                rt.frame(0.2);
            }
            let moving = rt.frame(0.016);
            let soon = rt.next_wake().is_some_and(|wait| wait.as_secs_f64() < 0.1);
            // A spinner turns on these: progress, a busy row of the sidebar, a busy tab.
            let works = ["page-progress", "page-trees", "page-tabs"].contains(&id);
            assert_eq!(moving || soon, works, "{id}: moving {moving}, next {:?}", rt.next_wake());
        }
    }

    #[test]
    fn pages_come_to_rest_1_of_4() {
        come_to_rest(0);
    }

    #[test]
    fn pages_come_to_rest_2_of_4() {
        come_to_rest(1);
    }

    #[test]
    fn pages_come_to_rest_3_of_4() {
        come_to_rest(2);
    }

    #[test]
    fn pages_come_to_rest_4_of_4() {
        come_to_rest(3);
    }

    #[test]
    fn switching_stories_keeps_running_1_of_4() {
        switch_stories(0);
    }

    #[test]
    fn switching_stories_keeps_running_2_of_4() {
        switch_stories(1);
    }

    #[test]
    fn switching_stories_keeps_running_3_of_4() {
        switch_stories(2);
    }

    #[test]
    fn switching_stories_keeps_running_4_of_4() {
        switch_stories(3);
    }

    /// Drives the `rune-menu--field-menu-fallback` story headless: opens the field menu,
    /// chooses Cut and Paste (through the modal `rune_kit::Menu` on platforms without native
    /// pop-ups, or `resolve_popup` on platforms with native pop-ups), and checks the edit.
    #[test]
    fn field_menu_fallback_story_drives_cut_and_paste() {
        let board = rune::clipboard::memory();
        let mut rt = build_app().headless_runtime((720.0, 480.0), rune::Env::new(true, 1.0));
        rt.use_clipboard(&board);
        let (_, setup) = stories::SCENES
            .iter()
            .find(|(id, _)| *id == "rune-menu--field-menu-fallback")
            .expect("field-menu-fallback scene");
        rt.update(|s, _| {
            setup(s);
            s.on.remove("fm-preview");
            s.field_menu_edit.focused = true;
            s.field_menu_edit.set_selection(0, 11);
        });
        rt.frame(0.0);

        rt.key(rune::KeyEvent::from(rune::Key::ContextMenu));
        rt.frame(0.0);
        if rune::popup_menu_supported() {
            assert!(rt.popup_menu().is_some());
            rt.resolve_popup(Some("cut")).unwrap();
            rt.frame(0.0);
            assert_eq!(board.content().as_ref().map(|c| c.text()), Some("Select text"));
            assert_eq!(rt.state.field_menu_edit.text, ", right-click or press Shift+F10");
        } else {
            assert!(rt.state.field_menu.is_some(), "on_field_menu mounts modal rune_kit::Menu");
            let (x, y) = rt.find("fm-cut").expect("fm-cut item in modal Menu");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
            assert!(rt.state.field_menu.is_none());
            assert_eq!(rt.state.field_menu_last.as_deref(), Some("cut"));
            assert!(rt.state.field_menu_edit.focused);
            assert_eq!(board.content().as_ref().map(|c| c.text()), Some("Select text"));
            assert_eq!(rt.state.field_menu_edit.text, ", right-click or press Shift+F10");

            rt.key(rune::KeyEvent::from(rune::Key::ContextMenu));
            rt.frame(0.0);
            let (px, py) = rt.find("fm-paste").expect("fm-paste item in modal Menu");
            rt.pointer_down(px, py);
            rt.pointer_up(px, py);
            rt.frame(0.0);
            assert_eq!(rt.state.field_menu_edit.text, "Select text, right-click or press Shift+F10");
        }
    }

    /// Drives the `rune-menu--popup-menu-fallback` story headless: opens the key-anchored picker
    /// and the point-anchored context menu (with Share submenu) and verifies both native and
    /// Linux `App::on_popup_menu` + `Menu::from_popup_menu` paths.
    #[test]
    fn popup_menu_fallback_story_drives_picker_and_submenu() {
        let mut rt = build_app().headless_runtime((720.0, 480.0), rune::Env::new(true, 1.0));
        let (_, setup) = stories::SCENES
            .iter()
            .find(|(id, _)| *id == "rune-menu--popup-menu-fallback")
            .expect("popup-menu-fallback scene");
        rt.update(|s, _| setup(s));
        rt.frame(0.0);

        let (bx, by) = rt.find("pm-picker-btn").expect("picker button");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.0);
        if rune::popup_menu_supported() {
            assert!(rt.state.popup_menu.is_none());
            assert!(rt.popup_menu().is_some());
            rt.resolve_popup(Some("dark")).unwrap();
            rt.frame(0.0);
            assert_eq!(rt.state.popup_menu_theme, "dark");
        } else {
            assert!(rt.state.popup_menu.is_some(), "on_popup_menu mounts Menu::from_popup_menu");
            let (dx, dy) = rt.find("popup-menu-fallback-item-dark").expect("dark item in Menu");
            rt.pointer_down(dx, dy);
            rt.pointer_up(dx, dy);
            rt.frame(0.0);
            assert!(rt.state.popup_menu.is_none());
            assert_eq!(rt.state.popup_menu_theme, "dark");

            let (cx, cy) = rt.find("pm-ctx-area").expect("context area");
            rt.secondary_down(cx, cy);
            rt.secondary_up(cx, cy);
            rt.frame(0.0);
            assert!(rt.state.popup_menu.is_some());
            let (sx, sy) = rt.find("popup-menu-fallback-sub-4").expect("Share submenu row");
            rt.pointer_down(sx, sy);
            rt.pointer_up(sx, sy);
            rt.frame(0.0);
            let (mx, my) = rt.find("popup-menu-fallback-item-mail").expect("Mail submenu item");
            rt.pointer_down(mx, my);
            rt.pointer_up(mx, my);
            rt.frame(0.0);
            assert!(rt.state.popup_menu.is_none());
            assert_eq!(rt.state.popup_menu_last.as_deref(), Some("mail"));
        }
    }
    /// A Mac window reports the room of its buttons. The header starts after them at every size, also when the
    /// person opens another page.
    #[test]
    fn the_header_keeps_clear_of_the_window_buttons() {
        const LEADING: f32 = 78.0;
        // Not `build_app`: a run without a window sets the room itself, to none outside a Mac.
        let mut rt = rune::Runtime::new(init(), view, (1360.0, 900.0), rune::Env::new(false, 2.0));
        for zoom in [0.8, 1.0, explorer::ZOOM, 1.75] {
            for story in ["index", "page-form"] {
                rt.update(|s, _| {
                    s.explorer = true;
                    s.zoom = zoom;
                    explorer::select_story(s, story);
                });
                rt.set_chrome_insets(rune::ChromeInsets::new(LEADING, 0.0, explorer::BAR * zoom));
                rt.frame(0.016);
                rt.frame(0.016);
                let (rect, _) = rt.presented("explorer-sidebar-toggle").expect("the first control");
                assert!(rect[0] * zoom >= LEADING, "{story} at {zoom}: starts at {}", rect[0] * zoom);
            }
        }
    }

    /// Every page opens and scrolls in one running application.
    #[test]
    fn every_page_opens() {
        let mut rt = build_app().headless_runtime((1360.0, 900.0), rune::Env::new(true, 1.0));
        rt.update(|s, _| s.explorer = true);
        for page in pages::all() {
            println!("{}", page.id);
            rt.update(|s, _| explorer::select_story(s, page.id));
            rt.frame(0.016);
            rt.wheel(800.0, 500.0, 900.0);
            rt.frame(0.016);
            rt.rest();
            assert!(rt.find("page-title").is_some(), "{} has no title", page.id);
        }
    }

    /// The form shows what is missing, and accepts complete entries.
    #[test]
    fn the_form_checks_its_entries() {
        let mut rt = build_app().headless_runtime((1360.0, 2200.0), rune::Env::new(false, 1.0));
        rt.update(|s, _| {
            s.explorer = true;
            explorer::select_story(s, "page-form");
        });
        rt.frame(0.0);
        rt.click("form-send");
        rt.frame(0.016);
        assert!(rt.state.screens.shows_errors(), "an empty form was sent");
        rt.click("form-terms");
        rt.update(|s, _| {
            s.screens.fill_in();
            s.pick.insert("form-role".into(), "Design".into());
        });
        rt.frame(0.016);
        rt.click("form-send");
        rt.frame(0.016);
        assert!(rt.state.screens.is_sent(), "a complete form was not sent");
        rt.click("form-reset");
        rt.frame(0.016);
        assert!(!rt.state.screens.is_sent() && !rt.state.is("form-terms"));
    }

    /// The navigation opens a page and its subpages, and the size changes with the keys of a browser.
    #[test]
    fn the_navigation_opens_pages_and_subpages() {
        let mut rt = build_app().headless_runtime((1360.0, 2600.0), rune::Env::new(false, 1.0));
        rt.update(|s, _| s.explorer = true);
        rt.frame(0.0);
        rt.click("nav-page-choices");
        rt.frame(0.016);
        assert_eq!(rt.state.story, "page-choices");
        rt.click("nav-ui-checkbox--states");
        rt.frame(0.016);
        assert_eq!(rt.state.story, "ui-checkbox--states");
        rt.click("page-parent");
        rt.frame(0.016);
        assert_eq!(rt.state.story, "page-choices");
        rt.key(rune::KeyEvent::from(rune::Key::Command('+')));
        rt.frame(0.016);
        assert!(rt.state.zoom > explorer::ZOOM);
        rt.key(rune::KeyEvent::from(rune::Key::Command('0')));
        rt.frame(0.016);
        assert_eq!(rt.state.zoom, explorer::ZOOM);
    }
}
