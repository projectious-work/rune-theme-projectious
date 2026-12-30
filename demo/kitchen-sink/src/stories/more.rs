//! The brand at a glance, and standard components that Rune's own gallery does not show.

use rune::{El, TextEdit, TextStyle, col, row, text};
use rune_kit::shell::{TabItem, TabOrientation};
use rune_kit::*;
use rune_theme_opencode::icons as ic;
use rune_theme_projectious::values::BrandValues;
use rune_theme_projectious::{Panel, PanelTone, ThemeOptions, ansi_palette, syntax_theme};

use super::helpers::{caption, flex};
use super::notes::pressed;
use crate::{G, looks};

/// State of these stories.
pub struct More {
    slider: (f32, f32),
    day: DatePickerState,
    due: DateFieldState,
    start: TimeFieldState,
    colour: Hsv,
    hex: TextEdit,
    pin: String,
    query: TextEdit,
    hit: usize,
    tab: usize,
    menu: Option<String>,
    hovered: Option<usize>,
    alerts: bool,
    copy: CopyButtonState,
    log: AnsiLog,
}

impl Default for More {
    fn default() -> Self {
        let mut log = AnsiLog::new();
        log.push("\x1b[1m$ cargo test\x1b[0m\n\x1b[32mPASS\x1b[0m contrast\n\x1b[33mWARN\x1b[0m one value is missing\n\x1b[31mFAIL\x1b[0m layout\n\x1b[36minfo\x1b[0m 41 tests in \x1b[35m3 files\x1b[0m\n");
        log.finish();
        More {
            slider: (20.0, 70.0),
            day: DatePickerState::new(DateValue::new(2026, 4, 15)),
            due: DateFieldState::new(DateValue::new(2026, 4, 15)),
            start: TimeFieldState::new(TimeValue::hm(9, 30)),
            colour: Hsv::from_hex("#e05232").expect("a colour"),
            hex: TextEdit::new("#e05232"),
            pin: String::new(),
            query: TextEdit::new("theme"),
            hit: 0,
            tab: 0,
            menu: None,
            hovered: None,
            alerts: true,
            copy: CopyButtonState::new(),
            log,
        }
    }
}

fn group(k: &Kit, title: &str, body: El) -> El {
    col().gap(8.0).child(caption(k, title)).child(body)
}

/// Colours, type, radii and shadows of the brand, as the `Kit` has them.
pub(super) fn brand(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let c = &k.c;
    let accent_text = BrandValues::of(s.appearance.choice().resolve(k.dark)).accent_text;
    let swatch = |name: &str, fill: rune::Color| {
        col()
            .gap(4.0)
            .child(row().size(112.0, 48.0).radius(k.radius.md).fill(fill).border(1.0, c.border_base))
            .child(text(name.to_owned()).font(k.ty.small).color(c.text_muted))
    };
    let colours = flex(12.0).children(
        [
            ("Page", c.page),
            ("Surface", c.layer_01),
            ("Layer 2", c.layer_02),
            ("Layer 3", c.layer_03),
            ("Border", c.border_base),
            ("Control edge", c.border_weak),
            ("Accent, solid", c.bg_accent),
            ("Accent, text", accent_text),
            ("Link, selection", c.text_accent),
            ("Contrast", c.bg_contrast),
        ]
        .map(|(name, fill)| swatch(name, fill)),
    );
    let tones = flex(12.0).children(
        [("Success", &c.success), ("Warning", &c.warning), ("Danger", &c.danger), ("Info", &c.info)].map(
            |(name, tone)| {
                row()
                    .px(12.0)
                    .py(6.0)
                    .radius(k.radius.sm)
                    .fill(tone.bg)
                    .border(1.0, tone.border)
                    .child(text(name).font(k.ty.ui).color(tone.fg))
            },
        ),
    );
    let line = |sample: &str, style: TextStyle| text(sample.to_owned()).font(style).color(c.text_strong);
    let heading =
        |size: f32, weight: f32| TextStyle { size, weight, line_height: (size * 1.25).round(), ..k.ty.ui_medium };
    let type_ = col()
        .gap(8.0)
        .child(line("Plus Jakarta Sans, 32 bold", heading(32.0, 700.0)))
        .child(line("Plus Jakarta Sans, 20 semibold", heading(20.0, 600.0)))
        .child(line(
            "Source Sans 3 is for running text: Zwölf Boxkämpfer jagen Viktor quer über den Sylter Deich.",
            k.ty.body,
        ))
        .child(line("IBM Plex Mono 0123456789 -> != {}", k.ty.mono));
    let box_ = |name: &str, radius: f32, shadows: &[rune::Shadow]| {
        let card = row().size(136.0, 72.0).center().radius(radius).fill(c.surface_raised);
        k.elevate(card, shadows).child(text(name.to_owned()).font(k.ty.small).color(c.text_muted))
    };
    let shapes = flex(24.0)
        .child(box_("raised", k.radius.sm, &k.elevation.raised))
        .child(box_("floating", k.radius.md, &k.elevation.floating))
        .child(box_("overlay", k.radius.xl, &k.elevation.overlay));
    let actions = flex(12.0)
        .child(Button::new("Publish").variant(ButtonVariant::Submit).on_press(pressed("Publish")).build(k))
        .child(Button::new("Save").variant(ButtonVariant::Contrast).on_press(pressed("Save")).build(k))
        .child(Button::new("Cancel").on_press(pressed("Cancel")).build(k))
        .child(Button::new("Delete").variant(ButtonVariant::Danger).on_press(pressed("Delete")).build(k))
        .child(Button::new("More").variant(ButtonVariant::Ghost).on_press(pressed("More")).build(k));
    col()
        .gap(24.0)
        .child(group(k, "Colours", colours))
        .child(group(k, "Status", tones))
        .child(group(k, "Type", type_))
        .child(group(k, "Radii and shadows", shapes))
        .child(group(k, "Actions", actions))
}

/// The brand's values that no `Kit` field holds, as an application with components of its own reads them.
pub(super) fn brand_values(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let values = BrandValues::of(s.appearance.choice().resolve(k.dark));
    let c = &k.c;
    let label = |name: String| text(name).font(k.ty.small).color(c.text_muted);
    let steps = values.spacing.map(|step| {
        row()
            .gap(12.0)
            .center_y()
            .child(row().w(24.0).child(label(format!("{step}"))))
            .child(row().size(step, 12.0).radius(k.radius.xs).fill(c.bg_accent))
    });
    let t = values.text;
    let styles = [
        ("Display", t.display, k.ty.ui_medium),
        ("H1", t.h1, k.ty.ui_medium),
        ("H2", t.h2, k.ty.ui_medium),
        ("H3", t.h3, k.ty.ui_medium),
        ("H4", t.h4, k.ty.ui_medium),
        ("H5", t.h5, k.ty.ui_medium),
        ("Large text", t.body_large, k.ty.body),
        ("Text", t.body, k.ty.body),
        ("Caption", t.caption, k.ty.body),
        ("Overline", t.overline, k.ty.body),
        ("Code", t.code, k.ty.mono),
    ]
    .map(|(name, style, family)| {
        let line_height = style.size * style.line_height;
        let font = TextStyle { size: style.size, weight: style.weight, line_height, ..family };
        text(format!("{name} {}", style.size)).font(font).color(c.text_strong)
    });
    let levels = values.levels;
    let levels =
        [("Page", levels.page), ("Card", levels.card), ("Floating", levels.floating), ("Dialog", levels.dialog)].map(
            |(name, level)| {
                col()
                    .size(136.0, 72.0)
                    .center()
                    .radius(k.radius.md)
                    .fill(level.surface)
                    .border(1.0, c.border_base)
                    .child(text(name).font(k.ty.ui).color(c.text_strong))
                    .child(label("Quiet text".to_owned()))
            },
        );
    let charts = values.charts;
    let named =
        ["1", "2", "3", "4", "5"].into_iter().zip(charts.series).chain([("Gain", charts.gain), ("Loss", charts.loss)]);
    let charts = named.map(|(name, fill)| {
        col().gap(4.0).child(row().size(72.0, 48.0).radius(k.radius.md).fill(fill)).child(label(name.to_owned()))
    });
    let scales = values.scales;
    let scales =
        [("Midnight", scales.midnight), ("Orange", scales.orange), ("Slate", scales.slate)].map(|(name, steps)| {
            let swatches = steps.into_iter().zip(1..).map(|(fill, step)| {
                col()
                    .gap(4.0)
                    .child(row().size(44.0, 40.0).radius(k.radius.sm).fill(fill).border(1.0, c.border_base))
                    .child(label(format!("{step}")))
            });
            col().gap(6.0).child(text(name).font(k.ty.ui).color(c.text_strong)).child(flex(4.0).children(swatches))
        });
    let b = values.breakpoints;
    let m = values.motion;
    let numbers = col()
        .gap(4.0)
        .child(label(format!("Breakpoints: {}, {}, {} and {}", b.small, b.medium, b.large, b.extra_large)))
        .child(label(format!("Durations in seconds: {}, {}, {} and {}", m.micro, m.standard, m.expand, m.page)));
    col()
        .gap(24.0)
        .child(group(k, "Spacing", col().gap(8.0).children(steps)))
        .child(group(k, "Text styles", col().gap(8.0).children(styles)))
        .child(group(k, "Levels of depth", flex(16.0).children(levels)))
        .child(group(k, "Chart colours", flex(12.0).children(charts)))
        .child(group(k, "Colour scales", col().gap(16.0).children(scales)))
        .child(group(k, "Layout and motion", numbers))
}

pub(super) fn callouts(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let all = [
        (CalloutVariant::Info, "A new version is ready"),
        (CalloutVariant::Success, "Published"),
        (CalloutVariant::Warning, "Unsaved changes"),
        (CalloutVariant::Danger, "The upload failed"),
        (CalloutVariant::Neutral, "Drafts are private"),
    ];
    col().w(440.0).gap(12.0).children(all.map(|(variant, title)| {
        Callout::new().variant(variant).title(title).description("One sentence says what to do next.").build(k)
    }))
}

pub(super) fn description_list(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let list =
        DescriptionList::new().label("Package").item("Version", "1.4.2").item("Size", "3.1 MB").item("Licence", "MIT");
    col().w(360.0).child(list.build(k))
}

pub(super) fn settings_row(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let switch = Switch::new(s.more.alerts)
        .label("Notifications")
        .hide_label()
        .on_toggle(|s: &mut G| s.more.alerts = !s.more.alerts);
    let first = ListRow::new("Notifications")
        .key("alerts")
        .description("Send a message when someone mentions you.")
        .trailing(switch.build(k));
    let second = ListRow::new("Language").key("language").description("English");
    col().w(440.0).gap(4.0).child(first.build(k)).child(second.build(k))
}

pub(super) fn waiting(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let circles = flex(16.0).children([0.25, 0.6, 1.0].map(|v| ProgressCircle::new(v).label("Progress").build(k)));
    let skeleton =
        col().w(280.0).gap(10.0).child(Skeleton::new().circle(40.0).build(k)).child(Skeleton::new().lines(3).build(k));
    col().gap(24.0).child(group(k, "Progress circle", circles)).child(group(k, "Skeleton", skeleton))
}

pub(super) fn range_slider(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let (low, high) = s.more.slider;
    RangeSlider::new("range", low, high)
        .range(0.0..=100.0)
        .step(1.0)
        .label("Range")
        .low_label("From")
        .high_label("To")
        .width(280.0)
        .on_change(|s: &mut G, handle, value, _| match handle {
            RangeHandle::Low => s.more.slider.0 = value,
            RangeHandle::High => s.more.slider.1 = value,
        })
        .build(k)
}

pub(super) fn dates(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let due = DateField::new(&s.more.due).label("Due date").on_edit(|s: &mut G| &mut s.more.due).build(k, layer);
    let start = TimeField::new(&s.more.start).label("Start time").on_edit(|s: &mut G| &mut s.more.start).build(k);
    let day = DatePicker::new(&s.more.day).on_edit(|s: &mut G| &mut s.more.day).on_select(|_: &mut G, _| {}).build(k);
    col().gap(24.0).child(flex(16.0).child(due).child(start)).child(group(k, "Calendar", day))
}

pub(super) fn color_picker(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let brand = ["#1d3352", "#e05232", "#546a82"].map(|hex| Hsv::from_hex(hex).expect("a colour"));
    ColorPicker::new(s.more.colour)
        .label("Colour")
        .size(240.0, 150.0)
        .swatches(brand)
        .on_change(|s: &mut G, hsv, _| s.more.colour = hsv)
        .on_commit(|s: &mut G, hsv, _| s.more.colour = hsv)
        .hex_field(&s.more.hex, |s: &mut G| &mut s.more.hex)
        .build(k)
}

pub(super) fn number_pad(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let shown =
        if s.more.pin.is_empty() { "Enter 4 digits".to_owned() } else { "•".repeat(s.more.pin.chars().count()) };
    let pad = NumberPad::bind(&s.more.pin, |s: &mut G| &mut s.more.pin).max_len(4).build(k);
    col().w(260.0).gap(12.0).child(text(shown).font(k.ty.body).color(k.c.text_base)).child(pad)
}

pub(super) fn copy_button(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let button = || CopyButton::new("projectious.work").bind(&s.more.copy, |s: &mut G| &mut s.more.copy);
    flex(12.0).child(button().build(k)).child(button().show_label(true).label("Copy address").build(k))
}

pub(super) fn find_bar(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    FindBar::new(&s.more.query)
        .appearance(FindBarAppearance::Floating)
        .matches(Some(s.more.hit), 3)
        .on_edit(|s: &mut G| &mut s.more.query)
        .on_step(|s: &mut G, forward, _| s.more.hit = (s.more.hit + if forward { 1 } else { 2 }) % 3)
        .on_close(|_: &mut G, _| {})
        .build(k)
}

pub(super) fn tabs(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const TABS: [(&str, &str); 4] = [("home", "Overview"), ("plan", "Roadmap"), ("team", "Team"), ("set", "Settings")];
    let strip = |key: &str, orientation| {
        TabStrip::new(key.to_owned(), orientation)
            .tabs(TABS.map(|(id, title)| TabItem::new(id, title).icon(&ic::SIDEBAR)))
            .active(Some(TABS[s.more.tab].0))
            .close_icon(&ic::XMARK_SMALL)
            .on_select(|s: &mut G, id, _| s.more.tab = TABS.iter().position(|(tab, _)| *tab == id).unwrap_or(0))
            .build(k)
    };
    let across = row()
        .w(640.0)
        .h(44.0)
        .px(8.0)
        .center_y()
        .radius(k.radius.md)
        .fill(k.c.bg_deep)
        .child(strip("across", TabOrientation::Horizontal));
    let down = col().size(240.0, 200.0).child(strip("down", TabOrientation::Vertical));
    col().gap(24.0).child(across).child(down)
}

pub(super) fn menubar(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let menu = |key: &str, items: &[&str]| {
        items.iter().fold(Menu::new(key.to_owned()), |menu, item| menu.item(MenuItem::new(*item)))
    };
    Menubar::new("menubar")
        .label("Main menu")
        .menu(MenubarMenu::new("File", menu("file", &["New", "Open", "Save"])))
        .menu(MenubarMenu::new("Edit", menu("edit", &["Undo", "Redo", "Find"])))
        .menu(MenubarMenu::new("Help", menu("help", &["Documentation", "About"])))
        .open(s.more.menu.as_deref())
        .on_open_change(|s: &mut G, open| s.more.menu = open.map(str::to_owned))
        .build(k, layer)
}

pub(super) fn charts(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let bars = BarChart::new("bars")
        .label("Files by language")
        .bar("Rust", 412.0)
        .bar("TypeScript", 180.0)
        .bar("Markdown", 64.0)
        .horizontal();
    let lines = LineChart::new("lines")
        .label("Load")
        .labels(["Mon", "Tue", "Wed", "Thu", "Fri"])
        .series("CPU", [12.0, 30.0, 22.0, 41.0, 35.0])
        .series("Memory", [40.0, 42.0, 45.0, 44.0, 50.0])
        .format(|v| format!("{v:.0}%"))
        .hovered(s.more.hovered)
        .on_hover(|s: &mut G, i| s.more.hovered = i);
    col().w(560.0).gap(24.0).child(group(k, "Bars", bars.build(&looks::chart(k)))).child(group(
        k,
        "Lines",
        lines.build(&looks::chart(k)),
    ))
}

/// Code and terminal output: dark in every appearance, with the brand's light companions below.
pub(super) fn code(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const SOURCE: &str = "/// Greets someone.\nfn greet(name: &str) -> String {\n    let times = 2;\n    format!(\"hello, {name}\").repeat(times)\n}";
    let page = col().w(560.0).gap(24.0);
    if s.neutral {
        let code = CodeView::new(SOURCE).language("rust").first_line(1).build(k);
        let log = AnsiLogView::new(&s.more.log).build(k);
        return page.child(group(k, "Code", code)).child(group(k, "Terminal output", log));
    }
    let options = ThemeOptions::new().with_preferences(looks::of_view(s, k));
    let kit = |panel, tone| options.panel_kit(panel, tone, &KitEnv::new(k.dark));
    let code = |tone| {
        CodeView::new(SOURCE)
            .language("rust")
            .first_line(1)
            .syntax_theme(syntax_theme(tone))
            .build(&kit(Panel::Code, tone))
    };
    let log = |tone| AnsiLogView::new(&s.more.log).palette(ansi_palette(tone)).build(&kit(Panel::Terminal, tone));
    page.child(group(k, "Code", code(PanelTone::Dark).key("code-dark")))
        .child(group(k, "Terminal output", log(PanelTone::Dark).key("log-dark")))
        .child(group(k, "Code, light variant", code(PanelTone::Light).key("code-light")))
        .child(group(k, "Terminal output, light variant", log(PanelTone::Light).key("log-light")))
}
