use rune::{Color, Cx, El, ScrollSpec, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, ScrollBar,
    SegmentedControl, Switch, TextInput,
};

use super::{Appearance, BAR, ZOOM, found, select_story, step_zoom, sync_color_scheme};
use crate::looks::{self, Settings};
use crate::pages::{self, GROUPS, Page};
use crate::stories::screens::heading;
use rune_theme_projectious::icons as t;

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
pub fn view(s: &G, cx: &mut Cx<G>, k: &'static Kit, dark: bool, settings: Settings, overlays: &mut Vec<El>) -> El {
    sync_color_scheme(dark);
    cx.zoom(s.zoom);
    cx.titlebar_height(BAR * s.zoom);
    let insets = cx.chrome_insets();
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let width = cx.layout_size("explorer-root").map_or(1120.0, |[w, _]| w);
    let compact = width < 820.0;

    let mut content = row().key("explorer-body").w_full().grow(1.0).min_h(0.0);
    if s.sidebar_open {
        content = content.child(sidebar(s, k, compact)).child(v_rule("explorer-sidebar-rule", k));
    }
    content = content.child(stage(s, k, settings, overlays));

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
        .child(header(s, k, insets, compact))
        .child(h_rule("explorer-topbar-rule", k))
        .child(content)
}

/// The header is the window's title bar: it keeps clear of the window's buttons and moves the window.
fn header(s: &G, k: &'static Kit, insets: rune::ChromeInsets, compact: bool) -> El {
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

    let appearance = SegmentedControl::new(&Appearance::NAMES, Some(s.appearance.index()))
        .label("Appearance")
        .fit()
        .on_pick(|s: &mut G, i: usize, tx: &mut Tx| {
            s.appearance = Appearance::from_index(i);
            tx.set_color_scheme(s.appearance.choice().color_scheme());
        })
        .build(k)
        .key("explorer-appearance");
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
        .h(if subpage { 28.0 } else { 34.0 })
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
        .child(icon(page.icon, 18.0).color(if inside { k.c.icon_accent } else { k.c.icon_muted }))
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

fn sidebar(s: &G, k: &'static Kit, compact: bool) -> El {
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
                .child(icon(&t::HOME, 18.0).color(if start { k.c.icon_accent } else { k.c.icon_muted }))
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

    let option = |label: &str, switch: El| {
        row()
            .w_full()
            .center_y()
            .justify_between()
            .child(text(label.to_owned()).font(k.ty.text_small).color(k.c.text_muted))
            .child(switch)
    };
    let options = col()
        .key("explorer-options")
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .child(option(
            "Rune without the theme",
            Switch::new(s.neutral)
                .label("Rune without the theme")
                .hide_label()
                .on_toggle(|s: &mut G| s.neutral = !s.neutral)
                .build(k)
                .key("explorer-neutral"),
        ))
        .child(option(
            "All looks side by side",
            Switch::new(s.compare)
                .label("All looks side by side")
                .hide_label()
                .on_toggle(|s: &mut G| s.compare = !s.compare)
                .build(k)
                .key("explorer-compare"),
        ))
        .child(option(
            "More contrast",
            Switch::new(s.settings.contrast)
                .label("More contrast")
                .hide_label()
                .on_toggle(|s: &mut G| s.settings.contrast = !s.settings.contrast)
                .build(k)
                .key("explorer-contrast"),
        ))
        .child(option(
            "Less motion",
            Switch::new(s.reduced)
                .label("Less motion")
                .hide_label()
                .on_toggle(|s: &mut G| s.reduced = !s.reduced)
                .build(k)
                .key("explorer-reduced"),
        ));
    #[cfg(not(target_arch = "wasm32"))]
    let options = options.children(crate::measure::controls(s, k));

    col()
        .key("explorer-sidebar")
        .role("navigation")
        .label("Pages")
        .w(if compact { 220.0 } else { 272.0 })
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
        .child(options)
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
                .font(TextStyle { size: 18.0, line_height: 28.0, ..k.ty.body })
                .color(k.c.text_muted)
                .wrap()
                .selectable(true)
                .selection_color(k.selection()),
        )
}

/// An example in its frame, or one frame for each look.
fn framed(s: &G, k: &'static Kit, settings: Settings, id: &'static str, overlays: &mut Vec<El>) -> El {
    let frame = |k: &'static Kit, overlays: &mut Vec<El>| {
        col()
            .key("frame")
            .w_full()
            .padding(if s.compare { 20.0 } else { 28.0 })
            .radius(k.radius.xl)
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .child(stories::render_one(s, k, id, overlays))
    };
    if s.compare { looks::side_by_side(settings, overlays, frame) } else { frame(k, overlays) }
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

fn examples(s: &G, k: &'static Kit, settings: Settings, page: &'static Page, overlays: &mut Vec<El>) -> El {
    let ids: Vec<&'static str> = page.stories().collect();
    let list = col().key(format!("examples-{}", page.id)).w_full().gap(36.0);
    if ids.len() <= FEW {
        return list.children(
            ids.into_iter().map(|id| example(k, id, framed(s, k, settings, id, overlays), true)).collect::<Vec<_>>(),
        );
    }
    stories::index::collect_open_overlays(s, k, overlays);
    let keys = ids.clone();
    list.growth(rune::GrowthSpec::default()).virtual_rows(
        ids.len(),
        220.0,
        move |_: &G, i| format!("example-{}", keys[i]).into(),
        move |s: &G, i| {
            let body = framed(s, k, settings, ids[i], &mut Vec::new());
            crate::copying::selectable(example(k, ids[i], body, true), k)
        },
    )
}

/// Where the open page stands: its group, and the page above an example.
fn trail(k: &Kit, page: &'static Page, example: bool) -> El {
    let group = pages::group_of(page).map_or("", |group| group.title);
    let mut trail =
        row().key("page-trail").gap(8.0).center_y().child(text(group).font(k.ty.text_small).color(k.c.text_muted));
    if example {
        trail = trail.child(icon(&t::CHEVRON_RIGHT, 14.0).color(k.c.icon_muted)).child(
            text(page.title)
                .key("page-parent")
                .role("link")
                .focusable(true)
                .font(k.ty.text_small)
                .color(k.c.text_accent)
                .on_press(move |s: &mut G, tx: &mut Tx| go(s, tx, page.id)),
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
            .child(text(page.lead).font(k.ty.text_small).color(k.c.text_muted).wrap())
    };
    let mut body = col().key("start").w_full().gap(40.0).child(title(
        k,
        "Rune in the look of projectious.work",
        "Every standard component of Rune Kit with this theme, first together on whole screens, then one by one.",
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

fn stage(s: &G, k: &'static Kit, settings: Settings, overlays: &mut Vec<El>) -> El {
    let (name, width, body) = match pages::page_of(s.story) {
        None => ("Start page", WIDE, start(k)),
        Some(page) => {
            let body = col().key(format!("body-{}", s.story)).w_full().gap(36.0);
            let single = s.story != page.id && !page.is_screen();
            let body = if single {
                body.child(col().w_full().gap(14.0).child(trail(k, page, true)).child(title(
                    k,
                    &pages::label(s.story),
                    page.lead,
                )))
                .child(framed(s, k, settings, s.story, overlays))
            } else {
                let head = col().w_full().gap(14.0).child(trail(k, page, false)).child(title(k, page.title, page.lead));
                let body = body.child(head);
                match page.stories().next() {
                    Some(id) if page.is_screen() && id.starts_with("projectious-") => body.child(if s.compare {
                        framed(s, k, settings, id, overlays)
                    } else {
                        stories::render_one(s, k, id, overlays)
                    }),
                    _ => body.child(examples(s, k, settings, page, overlays)),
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
