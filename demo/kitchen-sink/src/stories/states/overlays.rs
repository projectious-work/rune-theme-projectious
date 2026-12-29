//! What opens above the page. Open parts stand inside the example; drawers and sheets take the whole window, so they
//! open on request.

use rune::{Cx, SwipeEdge};
use rune_kit::{
    Button, ButtonVariant, Dialog, Drawer, DrawerState, HoverCard, IconButton, IconButtonVariant, Menu, MenuEntry,
    MenuItem, Popover, Sheet as KitSheet, SheetDesktopPresentation, SheetDetent, SheetState, State, Toast, Tooltip,
    TooltipAppearance, body_text,
};
use rune_theme_projectious::icons as t;

use super::*;

/// The drawer or sheet that is open, in the look in which it was asked for.
#[derive(Default)]
pub struct Panels {
    kit: Option<&'static Kit>,
    left: DrawerState,
    right: DrawerState,
    sheet: SheetState,
}

pub(in crate::stories) fn menu(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let full = |key: &str, new: State| {
        Menu::new(key)
            .label("File")
            .open(true)
            .min_width(220.0)
            .group_label("File")
            .item(MenuItem::new("New").icon(&t::PLUS).shortcut("⌘N").state(new))
            .item(MenuItem::new("Rename").disabled(true))
            .separator()
            .item(MenuItem::new("Line numbers").checked(true))
            .item(MenuItem::new("Wrap lines").checked(false))
            .separator()
            .item(MenuItem::new("Delete").danger(true))
    };
    let open = |menu: Menu, height: f32| {
        let mut above = Vec::new();
        menu.build_overlay(k, &mut above);
        inside(above, height)
    };
    let sub = MenuItem::new("Export as")
        .submenu(vec![MenuEntry::item(MenuItem::new("PDF")), MenuEntry::item(MenuItem::new("Markdown"))], false);
    Sheet::new(k)
        .wide("Open", 260.0, open(full("compact", State::Rest), 270.0))
        .wide("Entry hovered", 260.0, open(full("hovered", State::Hover), 270.0))
        .wide("Standard size", 260.0, open(full("standard", State::Rest).standard(), 300.0))
        .wide("With a submenu", 260.0, open(Menu::new("sub").open(true).label("File").item(sub), 270.0))
        .done()
}

pub(in crate::stories) fn popover(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let show = |popover: Popover, height: f32| {
        let mut above = Vec::new();
        popover.open(true).width(260.0).build_overlay(k, &mut above);
        inside(above, height)
    };
    Sheet::new(k)
        .state("Closed", Popover::new("closed").trigger(Button::new("Filter").build(k)).build(k, &mut Vec::new()))
        .wide(
            "Open",
            300.0,
            show(
                Popover::new("open")
                    .title("Filter")
                    .description("Only show what matters.")
                    .child(body_text(k, "3 of 12")),
                150.0,
            ),
        )
        .wide("Without a title", 300.0, show(Popover::new("bare").label("Note").child(body_text(k, "Saved.")), 150.0))
        .done()
}

pub(in crate::stories) fn tooltip(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let show = |name: &str, appearance| {
        let mut above = Vec::new();
        Tooltip::new(name).appearance(appearance).text(k, "Opens the settings").open(true).build_overlay(k, &mut above);
        inside(above, 50.0)
    };
    Sheet::new(k)
        .state(
            "Closed",
            Tooltip::new("closed").trigger(gear(k)).text(k, "Opens the settings").build(k, &mut Vec::new()),
        )
        .wide("Compact", 200.0, show("compact", TooltipAppearance::Compact))
        .wide("Standard", 200.0, show("standard", TooltipAppearance::Standard))
        .wide("Large", 220.0, show("large", TooltipAppearance::Large))
        .done()
}

fn gear(k: &Kit) -> El {
    IconButton::new(&t::SETTINGS).label("Settings").variant(IconButtonVariant::Ghost).build(k)
}

pub(in crate::stories) fn hover_card(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let card = |key: &str| {
        HoverCard::new(key).label("Package").child(body_text(k, "Version 1.4.2, published in April.")).width(260.0)
    };
    let mut above = Vec::new();
    card("open").open(true).build_overlay(k, &mut above);
    Sheet::new(k)
        .state("Closed", card("closed").trigger(Button::new("Package").build(k)).build(k, &mut Vec::new()))
        .wide("Open", 300.0, inside(above, 110.0))
        .done()
}

pub(in crate::stories) fn dialog(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let actions = |saving: bool| {
        row()
            .w_full()
            .padding(16.0)
            .gap(8.0)
            .justify_end()
            .child(Button::new("Cancel").variant(ButtonVariant::Ghost).disabled(saving).build(k))
            .child(Button::new("Delete").variant(ButtonVariant::Danger).disabled(saving).build(k))
    };
    let show = |dialog: Dialog, height: f32| {
        let mut above = Vec::new();
        dialog.open(true).on_close(nothing).build(k, &mut above);
        inside(above, height)
    };
    let ask = |key: &str| Dialog::new(key, "Delete item?").description("This cannot be undone.").width(360.0).fit();
    Sheet::new(k)
        .wide("Open", 440.0, show(ask("open").child(actions(false)), 260.0))
        .wide("Busy, cannot be closed", 440.0, show(ask("busy").close_disabled(true).child(actions(true)), 260.0))
        .wide(
            "With a fixed height",
            440.0,
            show(
                Dialog::new("fixed", "Settings")
                    .width(360.0)
                    .height(220.0)
                    .body_padded(true)
                    .child(body_text(k, "The content scrolls when it is longer than the dialog.")),
                300.0,
            ),
        )
        .done()
}

fn open_panel(k: &'static Kit, label: &str, open: impl Fn(&mut Panels) + 'static) -> El {
    Button::new(label)
        .on_press(move |s: &mut G| {
            s.states.panels = Panels { kit: Some(k), ..Panels::default() };
            open(&mut s.states.panels);
        })
        .build(k)
}

pub(in crate::stories) fn drawer(_: &G, k: &'static Kit, _: &mut Vec<El>) -> El {
    Sheet::new(k)
        .state("Open, left", open_panel(k, "Open from the left", |panels| drop(panels.left.open())))
        .state("Open, right", open_panel(k, "Open from the right", |panels| drop(panels.right.open())))
        .done()
}

pub(in crate::stories) fn sheet(_: &G, k: &'static Kit, _: &mut Vec<El>) -> El {
    Sheet::new(k)
        .state("Half open", open_panel(k, "Open half", |panels| drop(panels.sheet.open_at(SheetDetent::Medium))))
        .state("Fully open", open_panel(k, "Open fully", |panels| drop(panels.sheet.open_at(SheetDetent::Large))))
        .done()
}

/// Mounts the drawer or sheet that is open, above everything else.
pub(crate) fn panels(s: &G, cx: &Cx<G>, layer: &mut Vec<El>) {
    let panels = &s.states.panels;
    let Some(k) = panels.kit else { return };
    let body = || body_text(k, "Swipe it away, press Escape or press beside it.");
    if panels.left.is_visible() {
        Drawer::new("states-left", &panels.left)
            .title("Navigation")
            .close_button(true)
            .child(body())
            .bind(|s: &mut G| &mut s.states.panels.left)
            .build(k, cx, layer);
    }
    if panels.right.is_visible() {
        Drawer::new("states-right", &panels.right)
            .edge(SwipeEdge::Right)
            .title("Details")
            .close_button(true)
            .child(body())
            .bind(|s: &mut G| &mut s.states.panels.right)
            .build(k, cx, layer);
    }
    if panels.sheet.is_open() {
        KitSheet::new("states-sheet", &panels.sheet)
            .title("Share")
            .description("Choose who can read this page.")
            .desktop_presentation(SheetDesktopPresentation::Sheet)
            .child(body())
            .bind(|s: &mut G| &mut s.states.panels.sheet)
            .build(k, cx, layer);
    }
}

pub(in crate::stories) fn toast(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let toast = |key: &str, title: &str| Toast::new(key, title).width(320.0);
    let mark = |glyph, color| rune::icon(glyph, 16.0).color(color);
    Sheet::new(k)
        .states([
            ("Default", toast("plain", "Copied").build(k)),
            ("With text", toast("text", "Copied").description("The address is in the clipboard.").build(k)),
            ("With close button", toast("close", "Copied").on_close(nothing).build(k)),
            ("Success", toast("success", "Saved").lead(mark(&t::CIRCLE_CHECK, k.c.success.icon)).build(k)),
            ("Danger", toast("danger", "Not saved").lead(mark(&t::ALERT_TRIANGLE, k.c.danger.icon)).build(k)),
            ("Busy", toast("busy", "Uploading").progress(0.6).build(k)),
            (
                "With actions",
                toast("actions", "New version")
                    .description("Restart to use it.")
                    .action(k, "Restart", true, |_: &mut G, _| {})
                    .action(k, "Later", false, |_: &mut G, _| {})
                    .build(k),
            ),
        ])
        .done()
}
