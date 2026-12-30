//! Parts that hold text and small facts.

use rune_kit::notes::Note;
use rune_kit::{
    Accordion, AccordionItem, Badge, BadgeVariant, Button, Callout, CalloutVariant, Card, Collapsible, ControlSize,
    DescriptionList, DescriptionListLayout, Divider, Keybind, KeybindVariant, List, ListItem, ListRow, RollingText,
    State, body_text,
};
use rune_theme_projectious::icons as t;

use super::*;
use crate::pose::{Pose, posed};

pub(in crate::stories) fn badge(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use BadgeVariant::*;
    let all = [
        ("Neutral", Neutral),
        ("Accent", Accent),
        ("Subtle", Subtle),
        ("Success", Success),
        ("Warning", Warning),
        ("Danger", Danger),
    ];
    Sheet::new(k)
        .part("Compact")
        .states(all.map(|(name, variant)| (name, Badge::new("Draft").variant(variant).build(k))))
        .part("Standard")
        .states(all.map(|(name, variant)| (name, Badge::new("Draft").variant(variant).standard().build(k))))
        .part("High contrast")
        .states(all.map(|(name, variant)| (name, Badge::new("Draft").variant(variant).high_contrast().build(k))))
        .part("With an icon")
        .state("Neutral", Badge::new("Draft").icon(&t::FILE_TEXT).build(k))
        .done()
}

pub(in crate::stories) fn divider(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let down = row().h(40.0).gap(12.0).items_stretch();
    Sheet::new(k)
        .wide("Horizontal", 240.0, Divider::horizontal().build(k))
        .state(
            "Vertical",
            down.child(body_text(k, "Left")).child(Divider::vertical().build(k)).child(body_text(k, "Right")),
        )
        .done()
}

pub(in crate::stories) fn callout(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use CalloutVariant::*;
    let all = [("Info", Info), ("Success", Success), ("Warning", Warning), ("Danger", Danger), ("Neutral", Neutral)];
    let one = |variant| Callout::new().variant(variant).title("Two files changed").description("Look at them first.");
    let mut sheet = Sheet::new(k).part("Card");
    for (name, variant) in all {
        sheet = sheet.wide(name, 320.0, one(variant).build(k));
    }
    sheet = sheet.part("Banner");
    for (name, variant) in all {
        sheet = sheet.wide(name, 320.0, one(variant).banner().build(k));
    }
    sheet.part("Can be closed").wide("Info", 320.0, one(Info).on_close(nothing).build(k)).done()
}

pub(in crate::stories) fn card(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let card = || Card::new().title("Release", Some(&t::ROCKET)).description("Version 1.4.2 is ready.");
    Sheet::new(k)
        .wide("Default", 300.0, card().build(k))
        .wide("With an accent", 300.0, card().accent(k.c.bg_accent).build(k))
        .wide("With an action", 300.0, card().action(Button::new("Publish").build(k)).build(k))
        .done()
        .child(body_text(
            k,
            "The line at the side is a fixed part of Rune's component. The other cards on this page do without it.",
        ))
}

pub(in crate::stories) fn accordion(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let accordion = |open: bool, disabled: bool| {
        Accordion::new()
            .width(300.0)
            .item(
                AccordionItem::new("What is included?")
                    .key("first")
                    .expanded(open)
                    .disabled(disabled)
                    .child(body_text(k, "Fonts, icons and colours."))
                    .on_toggle(nothing),
            )
            .item(AccordionItem::new("What does it cost?").key("second").disabled(disabled).on_toggle(nothing))
            .build(k)
    };
    Sheet::new(k)
        .states([
            ("Closed", accordion(false, false)),
            ("Open", accordion(true, false)),
            ("Hover", posed(accordion(false, false), k, Pose::Hover)),
            ("Focus", posed(accordion(false, false), k, Pose::Focus)),
            ("Disabled", accordion(false, true)),
        ])
        .done()
}

pub(in crate::stories) fn collapsible(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let part =
        |open: bool| Collapsible::new("Details", open).child(body_text(k, "Three files, 41 lines.")).on_toggle(nothing);
    Sheet::new(k)
        .wide("Closed", 260.0, part(false).build(k))
        .wide("Open", 260.0, part(true).build(k))
        .wide("Hover", 260.0, part(false).state(State::Hover).build(k))
        .wide("Focus", 260.0, posed(part(false).build(k), k, Pose::Focus))
        .wide("Disabled", 260.0, part(false).disabled(true).build(k))
        .wide("Ghost", 260.0, part(true).ghost().build(k))
        .done()
}

pub(in crate::stories) fn description_list(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let list = || {
        DescriptionList::new()
            .label("Package")
            .item("Version", "1.4.2")
            .item("Licence", "MIT")
            .item_mono("Tag", "v1.4.2")
    };
    Sheet::new(k)
        .wide("Side by side", 280.0, list().build(k))
        .wide("Stacked", 280.0, list().layout(DescriptionListLayout::Stacked).build(k))
        .wide("With lines", 280.0, list().dividers(true).build(k))
        .done()
}

pub(in crate::stories) fn keybind(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let keys = |variant| Keybind::new(&["⌘", "⇧", "P"]).variant(variant).build(k);
    Sheet::new(k)
        .states([
            ("Neutral", keys(KeybindVariant::Neutral)),
            ("Ghost", keys(KeybindVariant::Ghost)),
            ("One key", Keybind::new(&["Esc"]).build(k)),
        ])
        .done()
}

pub(in crate::stories) fn list(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let item = |name: &str| ListItem::new(name).on_select(|_: &mut G, _| {});
    let list = || {
        List::new()
            .item(item("Berlin").group("Germany").selected(true))
            .item(item("Hamburg").group("Germany"))
            .item(item("Paris").group("France"))
    };
    Sheet::new(k)
        .wide("First chosen", 260.0, list().build(k))
        .wide("Second active", 260.0, list().active(Some(1)).build(k))
        .wide("With lines", 260.0, list().divider().build(k))
        .wide("Empty", 260.0, List::new().empty_message("Nothing found").build(k))
        .done()
}

pub(in crate::stories) fn list_row(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let row = |name: &str| {
        ListRow::new("Notifications").key(name.to_owned()).description("When someone mentions you").on_press(nothing)
    };
    Sheet::new(k)
        .wide("Default", 300.0, row("default").build(k))
        .wide("Hover", 300.0, posed(row("hover").build(k), k, Pose::Hover))
        .wide("Pressed", 300.0, posed(row("pressed").build(k), k, Pose::Pressed))
        .wide("Focus", 300.0, posed(row("focus").build(k), k, Pose::Focus))
        .wide("Selected", 300.0, row("selected").selected(true).build(k))
        .wide("Disabled", 300.0, row("disabled").disabled(true).build(k))
        .wide("With an arrow", 300.0, row("arrow").chevron().build(k))
        .wide("Small", 300.0, row("small").control_size(ControlSize::Small).build(k))
        .done()
}

pub(in crate::stories) fn rolling_text(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let text = if s.is("states-roll") { "1,024 files" } else { "987 files" };
    let rolling = |key: &str| RollingText::new(key, text).font(k.ty.body).color(k.c.text_strong);
    Sheet::new(k)
        .state("At rest", rolling("plain").build(k))
        .state("Muted", rolling("muted").color(k.c.text_muted).build(k))
        .state("Change it", Button::new("Change").on_press(|s: &mut G| s.flip("states-roll")).build(k))
        .done()
}

pub(in crate::stories) fn note(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const FACTS: &str = "```facts\nVersion: {verified} 1.4.2\nLicence: MIT\n```";
    const STEPS: &str = "```steps\n{built} Download\n{proposed} Install\n```";
    const COMPARE: &str = "```compare\nBefore: Rune's own colours.\nAfter: The brand's colours.\n```";
    const SIZE: &str = "```size\nsrc +120 −30 · tests +45 −0 · 4 files\n```";
    const CALLOUT: &str = "> [!note]\n> Read this first.";
    const CODE: &str = "```rust title=\"add.rs\" {2}\nfn add(a: u8, b: u8) -> u8 {\n    a + b\n}\n```";
    const PLAIN: &str = "A **note** with a [link](https://projectious.work) and `code`.";
    let all = [
        ("Text", PLAIN),
        ("Facts", FACTS),
        ("Comparison", COMPARE),
        ("Steps", STEPS),
        ("Size", SIZE),
        ("Callout", CALLOUT),
        ("Code", CODE),
    ];
    let sheet = Sheet::new(k);
    all.into_iter()
        .fold(sheet, |sheet, (name, source)| sheet.wide(name, 360.0, Note::new(source).key(name).build(k)))
        .done()
}
