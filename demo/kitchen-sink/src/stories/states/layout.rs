//! Tables, trees and the parts that a window is built from.

use std::borrow::Cow;

use rune::ChromeInsets;
use rune_kit::shell::{
    Dock, DockAxis, DockEdge, DockLayout, DockNode, MasterDetail, NavigationPage, NavigationStack,
    NavigationStackState, PaneState, RowStatus, Sidebar, SidebarHeader, SidebarRow, SidebarSection, SplitPane,
    SplitView, TabItem, TabItemStatus, TabOrientation, TabStrip, Toolbar, WindowTitlebar,
};
use rune_kit::{
    Badge, Button, Cell, EditableGrid, FileNode, FileTree, GridColumn, GridEditState, IconButton, IconButtonVariant,
    Table, TableColumn, TableState, Tree, TreeModel, body_text,
};
use rune_theme_projectious::icons as t;

use super::*;
use crate::pose::{Pose, posed, posed_nth};

/// What tables, trees and panes remember.
pub struct Layout {
    table: TableState,
    empty_table: TableState,
    grid: GridEditState,
    editing: GridEditState,
    tree: TreeModel<FileNode<()>>,
    sidebar: PaneState,
    dock: DockLayout<&'static str>,
    no_dock: DockLayout<&'static str>,
    first_page: NavigationStackState<&'static str>,
    second_page: NavigationStackState<&'static str>,
}

const PACKAGES: [[&str; 3]; 4] = [
    ["fonts", "1.4.2", "MIT"],
    ["icons", "2.0.1", "MIT"],
    ["colours", "0.9.0", "Apache-2.0"],
    ["shapes", "1.1.0", "MIT"],
];

impl Default for Layout {
    fn default() -> Self {
        let mut table = TableState::new().key("states-table").multi_select(true);
        table.select("icons");
        let mut grid = GridEditState::new().key("states-grid");
        grid.select_cell(rune_kit::CellCoord::new(1, 1));
        let mut editing = GridEditState::new().key("states-grid-editing");
        editing.select_cell(rune_kit::CellCoord::new(1, 1));
        let _ = editing.begin_edit(rune_kit::CellCoord::new(1, 1), "2.0.1", None, None, None);
        let paths = ["src/app.rs", "src/theme.rs", "tests/smoke.rs", "Cargo.toml", "README.md"];
        let mut tree = FileTree::new().key("states-tree").compact_folders(false).build(paths.map(|path| (path, ())));
        tree.set_expanded("src", true);
        tree.select("src/theme.rs");
        tree.set_disabled("README.md", true);
        let mut second_page = NavigationStackState::new("list");
        let _ = second_page.push("detail");
        second_page.set_transition_duration(0.0);
        Layout {
            table,
            empty_table: TableState::new().key("states-table-empty"),
            grid,
            editing,
            tree,
            sidebar: PaneState::new(180.0),
            dock: DockLayout::from_root(Some(DockNode::Split {
                axis: DockAxis::Horizontal,
                ratio: 0.4,
                first: Box::new(DockNode::Leaf("Files")),
                second: Box::new(DockNode::Leaf("Editor")),
            })),
            no_dock: DockLayout::empty(),
            first_page: NavigationStackState::new("list"),
            second_page,
        }
    }
}

/// A frame of fixed size for a part that fills the window.
pub(super) fn frame(k: &Kit, width: f32, height: f32, part: El) -> El {
    col().size(width, height).radius(k.radius.md).border(1.0, k.c.border_base).clip_rounded(k.radius.md).child(part)
}

fn filled(k: &Kit, name: &str) -> El {
    col().w_full().h_full().padding(12.0).child(body_text(k, name.to_owned()))
}

fn quiet(k: &Kit, glyph: &'static rune::Icon, name: &str) -> El {
    IconButton::new(glyph).label(name).variant(IconButtonVariant::GhostMuted).build(k)
}

pub(in crate::stories) fn table(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let columns = |table: Table<G>| {
        table
            .column(TableColumn::new("name", "Name").flex(1.0))
            .column(TableColumn::new("version", "Version").width(100.0))
            .column(TableColumn::new("licence", "Licence").width(110.0))
    };
    let cell = |_: &G, i: usize, col: &str| match col {
        "name" => Cell::text(PACKAGES[i][0]),
        "version" => Cell::text(PACKAGES[i][1]).mono(),
        _ => Cell::text(PACKAGES[i][2]).muted(),
    };
    let full = columns(Table::new(
        |s: &G| &s.states.layout.table,
        |s: &mut G| &mut s.states.layout.table,
        |_: &G| PACKAGES.len(),
        |_: &G, i| Cow::Borrowed(PACKAGES[i][0]),
    ))
    .name("Packages")
    .cell(cell)
    .build(s, k);
    let empty = columns(Table::new(
        |s: &G| &s.states.layout.empty_table,
        |s: &mut G| &mut s.states.layout.empty_table,
        |_: &G| 0,
        |_: &G, i| Cow::Borrowed(PACKAGES[i][0]),
    ))
    .name("No packages")
    .cell(cell)
    .build(s, k);
    Sheet::new(k)
        .wide("Second row selected", 420.0, frame(k, 420.0, 190.0, full.grow(1.0).min_h(0.0)))
        .wide("Empty", 420.0, frame(k, 420.0, 190.0, empty.grow(1.0).min_h(0.0)))
        .done()
}

pub(in crate::stories) fn editable_grid(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let grid = |get: fn(&G) -> &GridEditState, get_mut: fn(&mut G) -> &mut GridEditState| {
        EditableGrid::new(get, get_mut, |_: &G| PACKAGES.len(), |_: &G, i| Cow::Borrowed(PACKAGES[i][0]))
            .name("Packages")
            .column(GridColumn::new("name", "Name").flex(1.0))
            .column(GridColumn::new("version", "Version").width(120.0))
            .cell_text(|_: &G, row, col| PACKAGES[row][usize::from(col == "version")].to_owned())
            .on_commit_batch(|_: &mut G, _, _, _| {})
            .build(s, k)
            .grow(1.0)
            .min_h(0.0)
    };
    let chosen = grid(|s| &s.states.layout.grid, |s| &mut s.states.layout.grid);
    let editing = grid(|s| &s.states.layout.editing, |s| &mut s.states.layout.editing);
    Sheet::new(k)
        .wide("Cell selected", 360.0, frame(k, 360.0, 190.0, chosen))
        .wide("Cell in editing", 360.0, frame(k, 360.0, 190.0, editing))
        .done()
}

pub(in crate::stories) fn tree(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let tree = Tree::new(|s: &G| &s.states.layout.tree, |s: &mut G| &mut s.states.layout.tree, FileNode::label)
        .name("Files")
        .build(s, k);
    Sheet::new(k)
        .wide(
            "Open and closed folders, one file selected, one disabled",
            300.0,
            col().w_full().h(200.0).child(tree.grow(1.0).min_h(0.0)),
        )
        .done()
}

pub(in crate::stories) fn tab_strip(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let strip = |key: &str, orientation| {
        let tab = |id: &'static str, name: &'static str| TabItem::new(id, name);
        TabStrip::new(key.to_owned(), orientation)
            .tabs([
                tab("home", "Overview").icon(&t::HOME),
                tab("plan", "Roadmap").icon(&t::FLAG),
                tab("busy", "Building").status(Some(TabItemStatus::Busy)),
                tab("new", "Messages").status(Some(TabItemStatus::Unread)),
                tab("wait", "Review").status(Some(TabItemStatus::Attention)),
                tab("bad", "Tests").status(Some(TabItemStatus::Failed)),
            ])
            .active(Some("home"))
            .close_icon(&t::X)
            .on_select(|_: &mut G, _, _| {})
            .build(k)
    };
    let across =
        |strip: El| row().w_full().h(44.0).px(8.0).center_y().radius(k.radius.md).fill(k.c.bg_deep).child(strip);
    Sheet::new(k)
        .wide("First tab active", 640.0, across(strip("across", TabOrientation::Horizontal)))
        .wide(
            "Second tab hovered",
            640.0,
            across(posed_nth(strip("hovered", TabOrientation::Horizontal), k, Pose::Hover, 1)),
        )
        .wide("Vertical", 240.0, col().size(240.0, 230.0).child(strip("down", TabOrientation::Vertical)))
        .done()
}

pub(in crate::stories) fn toolbar(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let bar = |toolbar: Toolbar| frame(k, 420.0, 48.0, toolbar.window_drag(false).build(k));
    Sheet::new(k)
        .state("With a title", bar(Toolbar::new().title("Workspace").trailing(quiet(k, &t::SEARCH, "Search"))))
        .state(
            "With parts on both sides",
            bar(Toolbar::new()
                .leading(quiet(k, &t::MENU_2, "Menu"))
                .center(body_text(k, "Draft"))
                .trailing(Button::new("Publish").build(k))),
        )
        .done()
}

pub(in crate::stories) fn sidebar(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let item = |name: &'static str| SidebarRow::new(name).on_select(|_: &mut G, _| {});
    let first = [
        item("Overview").icon(&t::HOME).build(k),
        item("Hover").icon(&t::FLAG).build(k),
        item("Selected").icon(&t::USERS).selected(true).build(k),
        item("Focus").icon(&t::KEY).build(k),
        item("Below another").depth(1).build(k),
    ];
    let second = [
        item("With a number").badge("3").build(k),
        item("With details").detail("2 min").build(k),
        item("With two lines").subtitle("Changed today").build(k),
        item("Busy").status(RowStatus::Busy).build(k),
        item("Needs attention").status(RowStatus::Attention).build(k),
        item("Unread").status(RowStatus::Unread).build(k),
    ];
    let keyed = |rows: Vec<El>, name: &str| {
        rows.into_iter().enumerate().map(|(i, el)| el.key(format!("{name}-{i}"))).collect::<Vec<_>>()
    };
    let first = first.into_iter().enumerate().map(|(i, el)| match i {
        1 => posed_nth(el, k, Pose::Hover, 0),
        3 => posed_nth(el, k, Pose::Focus, 0),
        _ => el,
    });
    let sidebar = Sidebar::new()
        .label("Example")
        .header(SidebarHeader::new("Project").count(12).build(k))
        .section(SidebarSection::new("Pages").rows(keyed(first.collect(), "page")))
        .section(SidebarSection::new("States").count(6).rows(keyed(second.into(), "state")))
        .section(SidebarSection::new("Folded").collapsed(true).on_toggle(|_: &mut G, _| {}));
    Sheet::new(k).state("All rows", frame(k, 240.0, 470.0, sidebar.build(k).fill(k.c.layer_01))).done()
}

pub(in crate::stories) fn split_view(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let view = |name: &str, flat: bool| {
        let sidebar = Sidebar::new()
            .label("Files")
            .section(SidebarSection::new("src").rows([SidebarRow::new("app.rs").selected(true).build(k).key("app")]));
        let split = SplitView::new(filled(k, "Content"))
            .key(name.to_owned())
            .sidebar(&s.states.layout.sidebar, |s: &mut G| &mut s.states.layout.sidebar, sidebar.build(k))
            .toolbar(Toolbar::new().title("Workspace"))
            .window_drag(false)
            .flat_main(flat);
        frame(k, 460.0, 200.0, split.build(k))
    };
    Sheet::new(k).state("Raised content", view("raised", false)).state("Flat content", view("flat", true)).done()
}

pub(in crate::stories) fn split_pane(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let pane = |key: &str, vertical: bool, disabled: bool| {
        let (first, second) = (filled(k, "First"), filled(k, "Second"));
        let pane =
            if vertical { SplitPane::vertical(0.4, first, second) } else { SplitPane::horizontal(0.4, first, second) };
        pane.key(key)
            .label("Size of the first part")
            .tab_stop(true)
            .disabled(disabled)
            .on_change(|_: &mut G, _| {})
            .build(k)
    };
    let show = |part| frame(k, 280.0, 140.0, part);
    Sheet::new(k)
        .states([
            ("Side by side", show(pane("across", false, false))),
            ("Below each other", show(pane("down", true, false))),
            ("Focus", show(posed(pane("focus", false, false), k, Pose::Focus))),
            ("Disabled", show(pane("disabled", false, true))),
        ])
        .done()
}

pub(in crate::stories) fn dock(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let target = rune_kit::shell::DockDropTarget::Leaf { pane: "Editor", edge: DockEdge::Right };
    let dock = |key: &str, layout| {
        Dock::new(layout, |name: &&'static str| filled(k, name)).key(key).empty(body_text(k, "Nothing is open"))
    };
    let layout = &s.states.layout;
    Sheet::new(k)
        .states([
            ("Two panes", frame(k, 320.0, 160.0, dock("two", &layout.dock).build(k))),
            ("While dragging", frame(k, 320.0, 160.0, dock("drag", &layout.dock).hovered(Some(&target)).build(k))),
            ("Empty", frame(k, 320.0, 160.0, dock("empty", &layout.no_dock).build(k))),
        ])
        .done()
}

pub(in crate::stories) fn master_detail(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let part = |key: &str| {
        MasterDetail::new(filled(k, "List").fill(k.c.layer_02), filled(k, "Details").fill(k.c.layer_01))
            .key(key)
            .master_width(140.0)
            .detail_min_width(180.0)
            .build(k)
    };
    Sheet::new(k)
        .state("Wide", frame(k, 420.0, 160.0, part("wide")))
        .state("Narrow", frame(k, 260.0, 220.0, part("narrow")))
        .done()
}

pub(in crate::stories) fn navigation_stack(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let stack = |key: &str, state| {
        let page = |id: &&'static str| match *id {
            "list" => NavigationPage::new("list", "Projects", filled(k, "All projects")),
            _ => NavigationPage::new("detail", "Theme", filled(k, "One project")).trailing(quiet(k, &t::DOTS, "More")),
        };
        NavigationStack::new(key, state).page(page).escape_pops(false).edge_swipe(false).build(k)
    };
    let layout = &s.states.layout;
    Sheet::new(k)
        .state("First page", frame(k, 280.0, 160.0, stack("first", &layout.first_page)))
        .state("Second page, with a way back", frame(k, 280.0, 160.0, stack("second", &layout.second_page)))
        .done()
}

pub(in crate::stories) fn window_titlebar(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let bar = |key: &str| WindowTitlebar::from_insets(ChromeInsets::default()).key(key).height(40.0);
    Sheet::new(k)
        .state("With a title", frame(k, 420.0, 40.0, bar("title").title("Notes").build(k)))
        .state(
            "With parts",
            frame(
                k,
                420.0,
                40.0,
                bar("parts")
                    .leading(quiet(k, &t::MENU_2, "Menu"))
                    .center(Badge::new("Draft").build(k))
                    .trailing(quiet(k, &t::BELL, "Messages"))
                    .build(k),
            ),
        )
        .done()
}
