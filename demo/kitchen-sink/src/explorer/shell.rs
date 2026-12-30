use rune::{Color, Cx, El, ScrollSpec, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Collapsible, ControlSize, IconButton, IconButtonVariant, Kit, Link,
    ScrollBar, SegmentedControl, Select, SelectAppearance, Switch, TextInput,
};

use super::{Appearance, BAR, ZOOM, found, select_story, step_zoom, sync_color_scheme};
use crate::looks;
use crate::pages::{self, GROUPS, Page};
use crate::stories::screens::heading;
use rune_theme_projectious::{Preferences, TextSize, icons as t};

use crate::{G, stories};

/// Width of a page of examples, and of a screen that needs more room.
const PAGE: f32 = 880.0;
const WIDE: f32 = 1120.0;
/// The same while all looks stand side by side.
const COMPARED: f32 = 2400.0;

/// Opens a page at its top and shows its line in the navigation.
fn go(s: &mut G, tx: &mut Tx, id: &'static str) {
    select_story(s, id);
    tx.scroll_to_instant("explorer-stage-scroll", 0.0, 0.0);
    if s.sidebar_open {
        tx.scroll_into_view(format!("nav-{id}"));
    }
}

fn h_rule(key: &str, k: &Kit) -> El {
    el().key(key).w_full().h(1.0).fill(k.c.border_muted).a11y_hidden()
}

fn v_rule(key: &str, k: &Kit) -> El {
    el().key(key).w(1.0).h_full().fill(k.c.border_muted).a11y_hidden()
}

/// The whole window: header, side navigation and the open page.
pub fn view(
    s: &G,
    cx: &mut Cx<G>,
    k: &'static Kit,
    dark: bool,
    preferences: Preferences,
    overlays: &mut Vec<El>,
) -> El {
    sync_color_scheme(dark);
    cx.zoom(s.zoom);
    cx.titlebar_height(BAR * s.zoom);
    let insets = cx.chrome_insets();
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let [width, height] = cx.layout_size("explorer-root").unwrap_or([1120.0, 700.0]);
    let compact = width < 820.0 * k.text_scale();

    let mut content = row().key("explorer-body").w_full().grow(1.0).min_h(0.0);
    if s.sidebar_open {
        // Larger text needs a wider navigation, but the page keeps more than half of the window.
        let wide = (if compact { 220.0 } else { 272.0 } * k.text_scale()).min((width * 0.42).max(220.0));
        content = content.child(sidebar(s, k, wide, height * 0.5, overlays)).child(v_rule("explorer-sidebar-rule", k));
    }
    content = content.child(stage(s, k, preferences, overlays));

    col()
        .key("explorer-root")
        .w_full()
        .h_full()
        // The header stands in the title bar, which a Mac counts as unsafe.
        .pt(if insets.height > 0.0 { insets.top } else { top })
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(k.c.page)
        .child(header(s, k, insets, compact, overlays))
        .child(h_rule("explorer-topbar-rule", k))
        .child(content)
}

/// The header is the window's title bar: it keeps clear of the window's buttons and moves the window.
fn header(s: &G, k: &'static Kit, insets: rune::ChromeInsets, compact: bool, overlays: &mut Vec<El>) -> El {
    let small = |glyph, label: &str| {
        IconButton::new(glyph).label(label).variant(IconButtonVariant::Ghost).control_size(ControlSize::Regular)
    };
    let toggle = small(&t::LAYOUT_SIDEBAR, if s.sidebar_open { "Hide navigation" } else { "Show navigation" })
        .on_press(|s: &mut G| s.sidebar_open = !s.sidebar_open)
        .build(k)
        .key("explorer-sidebar-toggle");
    let brand = row()
        .key("explorer-brand")
        .role("button")
        .label("Start page")
        .focusable(true)
        .gap(8.0)
        .center_y()
        .on_press(|s: &mut G, tx: &mut Tx| go(s, tx, "index"))
        .child(text("projectious.work").font(heading(k, 16.0, 700.0)).color(k.c.text_strong).single_line());
    let brand = if compact {
        brand
    } else {
        brand.child(text("Kitchen sink").font(k.ty.body).color(k.c.text_muted).single_line())
    };

    let pick = |s: &mut G, i: usize, tx: &mut Tx| {
        s.appearance = Appearance::from_index(i);
        tx.set_color_scheme(s.appearance.choice().color_scheme());
    };
    let appearance = if compact {
        select(s, k, overlays, "explorer-appearance", "Appearance", &Appearance::NAMES, s.appearance.index(), pick)
    } else {
        SegmentedControl::new(&Appearance::NAMES, Some(s.appearance.index()))
            .label("Appearance")
            .fit()
            .on_pick(pick)
            .build(k)
            .key("explorer-appearance")
    };
    let zoom = row()
        .key("explorer-zoom")
        .role("group")
        .label("Size")
        .gap(2.0)
        .center_y()
        .child(
            small(&t::ZOOM_OUT, "Smaller").on_press(|s: &mut G| step_zoom(s, false)).build(k).key("explorer-smaller"),
        )
        .child(
            Button::new(format!("{:.0}%", s.zoom * 100.0))
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Regular)
                .on_press(|s: &mut G| s.zoom = ZOOM)
                .build(k)
                .key("explorer-zoom-reset"),
        )
        .child(small(&t::ZOOM_IN, "Larger").on_press(|s: &mut G| step_zoom(s, true)).build(k).key("explorer-larger"));

    row()
        .key("explorer-topbar")
        .role("banner")
        .w_full()
        .h(BAR)
        .pl(insets.leading + 14.0)
        .pr(insets.trailing + 14.0)
        .gap(12.0)
        .center_y()
        .justify_between()
        .fill(k.c.layer_01)
        .window_drag()
        .child(row().key("explorer-left").gap(10.0).center_y().child(toggle).child(brand))
        .child(row().key("explorer-controls").gap(12.0).center_y().child(zoom).child(appearance))
}

/// One line of the navigation.
fn nav_row(k: &Kit, key: String, active: bool, subpage: bool, id: &'static str) -> El {
    let line = row()
        .key(key)
        .role("link")
        .focusable(true)
        .w_full()
        .h(if subpage { 28.0 } else { 34.0 } * k.text_scale())
        .pl(if subpage { 42.0 } else { 12.0 })
        .pr(10.0)
        .gap(10.0)
        .radius(k.radius.md)
        .center_y()
        .fill(if active { k.c.layer_02 } else { Color::TRANSPARENT })
        .on_press(move |s: &mut G, tx: &mut Tx| {
            go(s, tx, id);
        });
    if active { line } else { line.hover(k.c.hover) }
}

fn page_row(k: &Kit, page: &'static Page, active: bool, inside: bool) -> El {
    let colour = if inside { k.c.text_strong } else { k.c.text_muted };
    nav_row(k, format!("nav-{}", page.id), active, false, page.id)
        .label(page.title)
        .child(icon(page.icon, 18.0 * k.text_scale()).color(if inside { k.c.icon_accent } else { k.c.icon_muted }))
        .child(
            text(page.title)
                .font(TextStyle { weight: if inside { 600.0 } else { 400.0 }, ..k.ty.body })
                .color(colour)
                .single_line(),
        )
}

fn example_row(k: &Kit, id: &'static str, active: bool) -> El {
    let label = pages::label(id);
    nav_row(k, format!("nav-{id}"), active, true, id).label(label.clone()).child(
        text(label)
            .font(TextStyle { weight: if active { 600.0 } else { 400.0 }, ..k.ty.text_small })
            .color(if active { k.c.text_strong } else { k.c.text_muted })
            .truncate(),
    )
}

/// The keys of the controls for the preferences of the theme, in the order of the sidebar.
pub const PREFERENCES: [&str; 6] = [
    "explorer-contrast",
    "explorer-text-size",
    "explorer-loose-text",
    "explorer-links",
    "explorer-motion",
    "explorer-transparency",
];

/// A preference that can also follow the system.
type Field = fn(&mut Preferences) -> &mut Option<bool>;

/// A control beside its name.
fn option(k: &Kit, label: &'static str, control: El) -> El {
    row()
        .w_full()
        .gap(8.0)
        .center_y()
        .justify_between()
        .child(text(label).font(k.ty.text_small).color(k.c.text_muted).wrap().w(0.0).grow(1.0).min_w(0.0))
        .child(control)
}

/// A choice from a short list, by its place in the list.
#[allow(clippy::too_many_arguments, reason = "the parts of one control")]
fn select<T: AsRef<str>>(
    s: &G,
    k: &'static Kit,
    overlays: &mut Vec<El>,
    key: &'static str,
    label: &'static str,
    names: &[T],
    chosen: usize,
    pick: impl Fn(&mut G, usize, &mut Tx) + Clone + 'static,
) -> El {
    let all: Vec<String> = names.iter().map(|name| name.as_ref().to_owned()).collect();
    Select::new(key, names)
        .label(label)
        .appearance(SelectAppearance::Inline)
        .current(names.get(chosen).map(AsRef::as_ref))
        .open(stories::is_open(s, key))
        .on_toggle(stories::toggle(key))
        .on_close(stories::close)
        .on_choose(move |s: &mut G, name: &str, tx: &mut Tx| {
            s.open = None;
            if let Some(i) = all.iter().position(|other| other == name) {
                pick(s, i, tx);
            }
        })
        .build(k, overlays)
}

fn sidebar(s: &G, k: &'static Kit, wide: f32, options_height: f32, overlays: &mut Vec<El>) -> El {
    let query = s.search.text.trim();
    let mut search = row().key("explorer-search-row").w_full().gap(6.0).center_y().child(
        col().key("explorer-search-box").w(0.0).grow(1.0).min_w(0.0).child(
            TextInput::new(&s.search)
                .label("Search")
                .placeholder("Search components")
                .width(None)
                .on_edit(|s: &mut G| &mut s.search)
                .build(k)
                .w_full()
                .key("explorer-search"),
        ),
    );
    if !query.is_empty() {
        search = search.child(
            IconButton::new(&t::X)
                .label("Clear search")
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Regular)
                .on_press(|s: &mut G| s.search = TextEdit::new(""))
                .build(k)
                .key("explorer-search-clear"),
        );
    }

    let open = pages::page_of(s.story);
    let results = found(query);
    let mut nav = col().key("explorer-nav").w_full().gap(2.0);
    if query.is_empty() {
        let start = s.story == "index";
        nav = nav.child(
            nav_row(k, "nav-index".into(), start, false, "index")
                .label("Start page")
                .child(icon(&t::HOME, 18.0 * k.text_scale()).color(if start {
                    k.c.icon_accent
                } else {
                    k.c.icon_muted
                }))
                .child(text("Start").font(k.ty.body).color(if start { k.c.text_strong } else { k.c.text_muted })),
        );
    }
    for group in &GROUPS {
        let in_group: Vec<_> =
            results.iter().filter(|(page, _)| group.pages.iter().any(|other| std::ptr::eq(other, *page))).collect();
        if in_group.is_empty() {
            continue;
        }
        nav = nav.child(
            text(group.title)
                .key(format!("nav-group-{}", group.title))
                .role("heading")
                .font(heading(k, 12.0, 600.0))
                .color(k.c.text_faint)
                .pl(12.0)
                .pt(18.0)
                .pb(6.0),
        );
        for (page, examples) in in_group {
            let inside = open.is_some_and(|open| std::ptr::eq(open, *page));
            nav = nav.child(page_row(k, page, s.story == page.id, inside));
            if !query.is_empty() {
                nav = nav.children(examples.iter().map(|id| example_row(k, id, s.story == *id)));
            } else if inside && !page.is_screen() {
                nav = nav.children(page.stories().map(|id| example_row(k, id, s.story == id)));
            }
        }
    }
    if results.is_empty() {
        nav = nav.child(
            text("Nothing found. Try button, form, table or dialog.")
                .key("explorer-empty")
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .padding(12.0)
                .wrap(),
        );
    }

    let switch = |key: &'static str, label: &'static str, on: bool, flip: fn(&mut G)| {
        let switch = Switch::new(on).label(label).hide_label().on_toggle(flip).build(k).key(key);
        option(k, label, switch)
    };
    let mut three = |key: &'static str, label: &'static str, chosen: Option<bool>, field: Field| {
        let at = chosen.map_or(0, |on| 2 - usize::from(on));
        let set =
            move |s: &mut G, i: usize, _: &mut Tx| *field(&mut s.preferences) = [None, Some(true), Some(false)][i];
        option(k, label, select(s, k, overlays, key, label, &["System", "On", "Off"], at, set))
    };
    let p = &s.preferences;
    let contrast = three(PREFERENCES[0], "More contrast", p.high_contrast, |p| &mut p.high_contrast);
    let motion = three(PREFERENCES[4], "Less motion", p.reduced_motion, |p| &mut p.reduced_motion);
    let transparency =
        three(PREFERENCES[5], "Less transparency", p.reduced_transparency, |p| &mut p.reduced_transparency);
    let sizes: Vec<String> = std::iter::once("System".to_owned())
        .chain(TextSize::all().iter().map(|size| format!("{} %", size.scale() * 100.0)))
        .collect();
    let at = p.text_size.and_then(|size| TextSize::all().iter().position(|other| *other == size)).map_or(0, |i| i + 1);
    let size = select(s, k, overlays, PREFERENCES[1], "Text size", &sizes, at, |s, i, _| {
        s.preferences.text_size = i.checked_sub(1).and_then(|i| TextSize::all().get(i)).copied();
    });
    // Closed, it leaves the room to the pages. It says how many preferences do not follow the system.
    let set = [
        p.high_contrast.is_some(),
        p.text_size.is_some(),
        p.loose_text_spacing,
        p.underlined_links,
        p.reduced_motion.is_some(),
        p.reduced_transparency.is_some(),
    ];
    let set = set.into_iter().filter(|set| *set).count();
    let mut preferences = Collapsible::new("Accessibility", s.preferences_open)
        .key("explorer-preferences")
        .ghost()
        .grow_header()
        .arrow_end()
        .arrow_always()
        .on_toggle(|s: &mut G| s.preferences_open = !s.preferences_open);
    if set > 0 {
        preferences = preferences
            .a11y_label(format!("Accessibility, {set} set"))
            .trailing(Badge::new(format!("{set} set")).variant(BadgeVariant::Subtle).build(k));
    }
    let preferences = preferences.child(
        col()
            .w_full()
            .pt(10.0)
            .gap(10.0)
            .child(contrast)
            .child(option(k, "Text size", size))
            .child(switch(PREFERENCES[2], "Looser text", p.loose_text_spacing, |s| {
                s.preferences.loose_text_spacing = !s.preferences.loose_text_spacing;
            }))
            .child(switch(PREFERENCES[3], "Underlined links", p.underlined_links, |s| {
                s.preferences.underlined_links = !s.preferences.underlined_links;
            }))
            .child(motion)
            .child(transparency),
    );
    let options = col()
        .key("explorer-options")
        .role("group")
        .label("Look of the examples")
        .w_full()
        .padding(16.0)
        .gap(10.0)
        .child(switch("explorer-neutral", "Rune without the theme", s.neutral, |s| s.neutral = !s.neutral))
        .child(switch("explorer-compare", "All looks side by side", s.compare, |s| s.compare = !s.compare))
        .child(preferences.build(k).w_full());
    #[cfg(not(target_arch = "wasm32"))]
    let options = options.children(crate::measure::controls(s, k));

    col()
        .key("explorer-sidebar")
        .role("navigation")
        .label("Pages")
        .w(wide)
        .h_full()
        .fill(k.c.layer_01)
        .child(col().w_full().px(12.0).pt(14.0).pb(8.0).child(search))
        .child(
            col()
                .key("explorer-list-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(12.0)
                .pb(16.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(nav)
                .scroll_bar(k),
        )
        .child(h_rule("explorer-options-rule", k))
        .child(
            col()
                .key("explorer-options-scroll")
                .w_full()
                .max_h(options_height)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(options)
                .scroll_bar(k),
        )
}

/// The sentence with its last two words tied together, so that no line has the last word alone. Only for the
/// start page: a copy of the text has the special space too.
fn together(sentence: &str) -> String {
    match sentence.rsplit_once(' ') {
        Some((start, last)) => format!("{start}\u{a0}{last}"),
        None => sentence.to_owned(),
    }
}

/// Title and one sentence of a page. A drag selects across both.
fn title(k: &Kit, name: &str, lead: &str) -> El {
    col()
        .selection_group(true)
        .w_full()
        .gap(8.0)
        .child(
            text(name.to_owned())
                .key("page-title")
                .role("heading")
                .font(heading(k, 34.0, 700.0))
                .color(k.c.text_strong)
                .wrap()
                .selectable(true)
                .selection_color(k.selection()),
        )
        .child(
            text(lead.to_owned())
                .font(TextStyle { size: 18.0 * k.text_scale(), line_height: 28.0 * k.text_scale(), ..k.ty.body })
                .color(k.c.text_muted)
                .wrap()
                .selectable(true)
                .selection_color(k.selection()),
        )
}

/// An example in its frame, or one frame for each look.
fn framed(s: &G, k: &'static Kit, preferences: Preferences, id: &'static str, overlays: &mut Vec<El>) -> El {
    let frame = |k: &'static Kit, overlays: &mut Vec<El>| {
        col()
            .key("frame")
            .w_full()
            .padding(if s.compare { 20.0 } else { 28.0 })
            .radius(k.radius.xl)
            // Without an edge: tables, code and other parts have one of their own.
            .fill(k.c.layer_01)
            .child(stories::render_one(s, k, id, overlays))
    };
    if s.compare { looks::side_by_side(preferences, overlays, frame) } else { frame(k, overlays) }
}

/// An example below its name.
fn example(k: &Kit, id: &'static str, body: El, link: bool) -> El {
    let mut head = row().w_full().gap(12.0).center_y().justify_between().child(
        text(pages::label(id))
            .role("heading")
            .font(heading(k, 18.0, 600.0))
            .color(k.c.text_strong)
            .selectable(true)
            .selection_color(k.selection()),
    );
    if link {
        head = head.child(
            Button::new("Open")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(move |s: &mut G, tx: &mut Tx| {
                    go(s, tx, id);
                })
                .build(k)
                .key(format!("open-{id}")),
        );
    }
    col().key(format!("example-{id}")).w_full().gap(10.0).child(head).child(body)
}

/// Large pages build the examples near the visible part only.
const FEW: usize = 14;

fn examples(s: &G, k: &'static Kit, preferences: Preferences, page: &'static Page, overlays: &mut Vec<El>) -> El {
    let ids: Vec<&'static str> = page.stories().collect();
    let list = col().key(format!("examples-{}", page.id)).w_full().gap(36.0);
    if ids.len() <= FEW {
        return list.children(
            ids.into_iter().map(|id| example(k, id, framed(s, k, preferences, id, overlays), true)).collect::<Vec<_>>(),
        );
    }
    stories::index::collect_open_overlays(s, k, overlays);
    let keys = ids.clone();
    list.growth(rune::GrowthSpec::default()).virtual_rows(
        ids.len(),
        220.0,
        move |_: &G, i| format!("example-{}", keys[i]).into(),
        move |s: &G, i| {
            let body = framed(s, k, preferences, ids[i], &mut Vec::new());
            crate::copying::selectable(example(k, ids[i], body, true), k)
        },
    )
}

/// Where the open page stands: its group, and the page above an example.
fn trail(k: &Kit, preferences: Preferences, page: &'static Page, example: bool) -> El {
    let group = pages::group_of(page).map_or("", |group| group.title);
    let mut trail =
        row().key("page-trail").gap(8.0).center_y().child(text(group).font(k.ty.text_small).color(k.c.text_muted));
    if example {
        trail = trail.child(icon(&t::CHEVRON_RIGHT, 14.0).color(k.c.icon_muted)).child(
            Link::new(page.title)
                .font(k.ty.text_small)
                .underline(preferences.link_underline(k))
                .on_press(move |s: &mut G, tx: &mut Tx| go(s, tx, page.id))
                .build(k)
                .key("page-parent"),
        );
    }
    trail
}

/// Links to the page before and after.
fn neighbours(k: &Kit, page: &'static Page) -> El {
    let all: Vec<_> = pages::all().collect();
    let at = all.iter().position(|other| std::ptr::eq(*other, page)).unwrap_or(0);
    let link = |to: Option<&&'static Page>, forward: bool| match to {
        None => el(),
        Some(to) => {
            let id = to.id;
            let button = Button::new(to.title).variant(ButtonVariant::Outline).control_size(ControlSize::Large);
            let button = if forward { button.trailing(arrow(k, true)) } else { button.leading(arrow(k, false)) };
            button
                .on_press(move |s: &mut G, tx: &mut Tx| {
                    go(s, tx, id);
                })
                .build(k)
                .key(if forward { "page-next" } else { "page-previous" })
        }
    };
    row()
        .key("page-neighbours")
        .w_full()
        .pt(12.0)
        .justify_between()
        .child(link(at.checked_sub(1).and_then(|i| all.get(i)), false))
        .child(link(all.get(at + 1), true))
}

fn arrow(k: &Kit, forward: bool) -> El {
    icon(if forward { &t::ARROW_RIGHT } else { &t::ARROW_LEFT }, 18.0).color(k.c.icon_base)
}

/// The start page: every group with its pages.
fn start(k: &'static Kit) -> El {
    let tile = |page: &'static Page| {
        let count = page.stories().count();
        let mut head = row().w_full().center_y().justify_between().child(icon(page.icon, 24.0).color(k.c.icon_accent));
        if count > 1 {
            head = head.child(Badge::new(format!("{count} examples")).variant(BadgeVariant::Subtle).build(k));
        }
        col()
            .key(format!("tile-{}", page.id))
            .role("link")
            .label(page.title)
            .focusable(true)
            .w(0.0)
            .grow(1.0)
            .min_w(250.0)
            .padding(20.0)
            .gap(10.0)
            .radius(k.radius.xl)
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .hover(k.c.hover)
            .on_press(move |s: &mut G, tx: &mut Tx| {
                go(s, tx, page.id);
            })
            .child(head)
            .child(text(page.title).font(heading(k, 17.0, 600.0)).color(k.c.text_strong))
            .child(text(together(page.lead)).font(k.ty.text_small).color(k.c.text_muted).wrap())
    };
    let mut body = col().key("start").w_full().gap(40.0).child(title(
        k,
        "Rune in the look of projectious.work",
        &together("Every standard component of Rune Kit with this theme, on whole screens and one by one."),
    ));
    for group in &GROUPS {
        // Empty tiles keep the last row as wide as the others.
        let missing = (3 - group.pages.len() % 3) % 3;
        body = body.child(
            col()
                .w_full()
                .gap(14.0)
                .child(text(group.title).role("heading").font(heading(k, 20.0, 600.0)).color(k.c.text_strong))
                .child(row().w_full().gap(16.0).flex_wrap().children(group.pages.iter().map(tile)).children(
                    (0..missing).map(|_| el().w(0.0).grow(1.0).min_w(250.0).px(20.0).border(1.0, Color::TRANSPARENT)),
                )),
        );
    }
    body
}

fn stage(s: &G, k: &'static Kit, preferences: Preferences, overlays: &mut Vec<El>) -> El {
    let (name, width, body) = match pages::page_of(s.story) {
        None => ("Start page", WIDE, start(k)),
        Some(page) => {
            let body = col().key(format!("body-{}", s.story)).w_full().gap(36.0);
            let single = s.story != page.id && !page.is_screen();
            let body = if single {
                body.child(col().w_full().gap(14.0).child(trail(k, preferences, page, true)).child(title(
                    k,
                    &pages::label(s.story),
                    page.lead,
                )))
                .child(framed(s, k, preferences, s.story, overlays))
            } else {
                let head = col()
                    .w_full()
                    .gap(14.0)
                    .child(trail(k, preferences, page, false))
                    .child(title(k, page.title, page.lead));
                let body = body.child(head);
                match page.stories().next() {
                    Some(id) if page.is_screen() && id.starts_with("projectious-") => body.child(if s.compare {
                        framed(s, k, preferences, id, overlays)
                    } else {
                        stories::render_one(s, k, id, overlays)
                    }),
                    _ => body.child(examples(s, k, preferences, page, overlays)),
                }
            };
            let width = if s.compare {
                COMPARED
            } else if page.id == "page-dashboard" {
                WIDE
            } else {
                PAGE
            };
            (page.title, width, body.child(neighbours(k, page)))
        }
    };
    col().key("explorer-stage").role("main").label(name).w(0.0).grow(1.0).min_w(0.0).h_full().fill(k.c.page).child(
        col()
            .key("explorer-stage-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(40.0)
            .py(40.0)
            .items_center()
            .scroll(ScrollSpec { stick_bottom: false })
            .child(crate::copying::page(col().key("page").w_full().max_w(width).child(body), k))
            .scroll_bar(k),
    )
}
