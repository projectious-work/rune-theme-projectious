//! The window: a bar with the choices, and a page of sample components.

use rune::{Color, Cx, El, ScrollSpec, Tx, col, el, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, Callout, CalloutVariant, Card, Checkbox, Divider,
    Field, Kit, KitCx, Link, ListRow, Progress, RadioGroup, RadioItem, SegmentedControl, Slider,
    Switch, TextInput,
};
use rune_theme_projectious::AppearanceChoice;

use crate::{State, bench};

const PLANS: [&str; 3] = ["Personal", "Team", "Company"];

fn choice_name(choice: AppearanceChoice) -> &'static str {
    match choice {
        AppearanceChoice::System => "System",
        AppearanceChoice::Light => "Light",
        AppearanceChoice::NavyDark => "Navy Dark",
        AppearanceChoice::DeepDark => "Deep Dark",
        _ => "Other",
    }
}

pub(crate) fn view(state: &State, cx: &mut Cx<State>) -> El {
    note_machine(state, cx);
    cx.with_kit(&state.theme, |cx| {
        let kit = cx.kit();
        let k = &*kit;
        let page = col()
            .w_full()
            .max_w(960.0)
            .gap(24.0)
            .padding(24.0)
            .child(results(state, k))
            .child(section(k, "colours", "Brand colours", swatches(k)))
            .child(section(
                k,
                "buttons",
                "Buttons and badges",
                buttons(state, k),
            ))
            .child(section(k, "form", "Form", form(state, k)))
            .child(section(k, "messages", "Messages", messages(k)))
            .child(section(k, "list", "List", list(k)));
        col()
            .w_full()
            .h_full()
            .fill(k.c.page)
            .child(bar(state, k))
            .child(Divider::horizontal().build(k))
            .child(
                col()
                    .key("page")
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .child(col().w_full().items_center().child(page)),
            )
    })
}

fn note_machine(state: &State, cx: &Cx<State>) {
    let gpu = cx.gpu_adapter_info().map_or_else(
        || "no GPU adapter".to_owned(),
        |gpu| format!("{} ({:?}) {}", gpu.name, gpu.backend, gpu.driver_info),
    );
    let mut machine = state.machine.borrow_mut();
    machine.renderer = format!("{:?}, {gpu}", cx.renderer_kind());
    let (width, height) = cx.window_size();
    machine.size = format!("{width:.0} x {height:.0} points");
}

fn bar(state: &State, k: &Kit) -> El {
    let choices = AppearanceChoice::all();
    let names: Vec<&str> = choices.iter().copied().map(choice_name).collect();
    let selected = choices.iter().position(|choice| *choice == state.choice);
    row()
        .w_full()
        .center_y()
        .gap(16.0)
        .padding(16.0)
        .fill(k.c.bg_base)
        .child(
            text("projectious.work theme")
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .grow(1.0),
        )
        .child(
            SegmentedControl::new(&names, selected)
                .key("appearance")
                .label("Appearance")
                .fit()
                .on_pick(move |state: &mut State, index, tx: &mut Tx| {
                    state.pick(choices[index], tx)
                })
                .build(k),
        )
}

fn section(k: &Kit, key: &str, title: &str, content: El) -> El {
    col()
        .key(format!("section-{key}"))
        .w_full()
        .gap(12.0)
        .child(
            text(title.to_owned())
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(content)
}

fn boxed(k: &Kit, content: El) -> El {
    content
        .w_full()
        .padding(16.0)
        .radius(k.radius.lg)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_base)
}

fn results(state: &State, k: &Kit) -> El {
    let running = state.bench.running();
    let label = if running {
        "Measuring…"
    } else {
        "Run checks and timing"
    };
    let mut buttons = row().gap(8.0).child(
        Button::new(label)
            .variant(ButtonVariant::Submit)
            .disabled(running)
            .on_press(bench::start)
            .build(k)
            .key("run"),
    );
    if state.report.is_some() {
        buttons = buttons.child(
            Button::new("Copy results")
                .on_press(|state: &mut State, tx: &mut Tx| {
                    if let Some(report) = &state.report {
                        tx.copy(report.clone());
                    }
                })
                .build(k)
                .key("copy"),
        );
    }
    let mut content = col().gap(12.0).child(buttons);
    if running {
        content = content.child(
            Progress::new(Some(state.bench.progress()))
                .label("Progress")
                .build(k),
        );
    }
    let shown = match &state.report {
        Some(report) => report.as_str(),
        None if running => {
            "Measuring changes between the two dark appearances. Please leave the window in front."
        }
        None => "No results yet. The measurement takes a few seconds.",
    };
    content = content.child(
        text(shown.to_owned())
            .key("report")
            .font(k.ty.mono)
            .color(k.c.text_muted)
            .wrap()
            .w_full()
            .selectable(true),
    );
    section(k, "results", "Test results", boxed(k, content))
}

fn swatches(k: &Kit) -> El {
    let swatch = |name: &str, colour: Color| {
        col()
            .gap(4.0)
            .child(
                el().size(96.0, 48.0)
                    .radius(k.radius.md)
                    .fill(colour)
                    .border(1.0, k.c.border_base),
            )
            .child(text(name.to_owned()).font(k.ty.small).color(k.c.text_base))
            .child(text(colour.hex()).font(k.ty.mono).color(k.c.text_muted))
    };
    row()
        .flex_wrap()
        .gap(16.0)
        .child(swatch("Page", k.c.page))
        .child(swatch("Surface", k.c.bg_base))
        .child(swatch("Text", k.c.text_base))
        .child(swatch("Muted text", k.c.text_muted))
        .child(swatch("Accent", k.c.bg_accent))
        .child(swatch("Focus", k.c.border_focus))
        .child(swatch("Success", k.c.success.icon))
        .child(swatch("Warning", k.c.warning.icon))
        .child(swatch("Danger", k.c.danger.icon))
        .child(swatch("Info", k.c.info.icon))
}

fn buttons(state: &State, k: &Kit) -> El {
    let press = |state: &mut State| state.presses += 1;
    let mut actions = row().flex_wrap().gap(8.0);
    for (label, variant) in [
        ("Submit", ButtonVariant::Submit),
        ("Contrast", ButtonVariant::Contrast),
        ("Neutral", ButtonVariant::Neutral),
        ("Outline", ButtonVariant::Outline),
        ("Ghost", ButtonVariant::Ghost),
        ("Warning", ButtonVariant::Warning),
        ("Danger", ButtonVariant::Danger),
    ] {
        actions = actions.child(
            Button::new(label)
                .variant(variant)
                .on_press(press)
                .build(k)
                .key(label),
        );
    }
    actions = actions.child(Button::new("Disabled").disabled(true).build(k));
    let mut badges = row().flex_wrap().gap(8.0);
    for (label, variant) in [
        ("Neutral", BadgeVariant::Neutral),
        ("Accent", BadgeVariant::Accent),
        ("Subtle", BadgeVariant::Subtle),
        ("Success", BadgeVariant::Success),
        ("Warning", BadgeVariant::Warning),
        ("Danger", BadgeVariant::Danger),
    ] {
        badges = badges.child(Badge::new(label).variant(variant).build(k));
    }
    col().gap(12.0).child(actions).child(badges).child(
        text(format!("Pressed {} times", state.presses))
            .font(k.ty.small)
            .color(k.c.text_muted),
    )
}

fn form(state: &State, k: &Kit) -> El {
    let mut plans = RadioGroup::new().key("plan").label("Plan").horizontal();
    for (index, plan) in PLANS.into_iter().enumerate() {
        plans = plans.item(
            RadioItem::new(plan, state.plan == index)
                .key(plan)
                .on_select(move |state: &mut State| state.plan = index),
        );
    }
    let content = col()
        .gap(16.0)
        .child(
            Field::new()
                .label("Name")
                .control(
                    TextInput::new(&state.name)
                        .placeholder("Type here, then change the appearance")
                        .on_edit(|state: &mut State| &mut state.name)
                        .build(k)
                        .key("name"),
                )
                .build(k),
        )
        .child(plans.build(k))
        .child(
            Switch::new(state.notify)
                .key("notify")
                .label("Notifications")
                .on_toggle(|state: &mut State| state.notify = !state.notify)
                .build(k),
        )
        .child(
            Checkbox::new(state.remember)
                .label("Remember this device")
                .on_toggle(|state: &mut State| state.remember = !state.remember)
                .build(k),
        )
        .child(
            Slider::new("volume", state.volume)
                .value_text(format!("{:.0} %", state.volume * 100.0))
                .on_change(|state: &mut State, value, _| state.volume = value)
                .build(k)
                .label("Volume"),
        );
    boxed(k, content)
}

fn messages(k: &Kit) -> El {
    let mut content = col().gap(12.0);
    for (title, variant) in [
        ("Information", CalloutVariant::Info),
        ("Saved", CalloutVariant::Success),
        ("Check this", CalloutVariant::Warning),
        ("Not saved", CalloutVariant::Danger),
    ] {
        content = content.child(
            Callout::new()
                .variant(variant)
                .title(title)
                .description("A short explanation in one sentence.")
                .build(k),
        );
    }
    content.child(
        Card::new()
            .title("Card", None)
            .description("Text in a card, with a link below.")
            .action(
                Link::new("projectious.work")
                    .on_press(|_: &mut State, tx: &mut Tx| {
                        // Without a browser there is nothing to do; the demo goes on.
                        let _ = tx.open_url("https://projectious.work");
                    })
                    .build(k),
            )
            .build(k),
    )
}

fn list(k: &Kit) -> El {
    let mut rows = col();
    for number in 1..=20 {
        rows = rows.child(
            ListRow::new(format!("Row {number}"))
                .key(format!("row-{number}"))
                .description("Two lines of sample text")
                .build(k),
        );
    }
    boxed(k, rows)
}
