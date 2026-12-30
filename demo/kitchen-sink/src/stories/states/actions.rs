//! Buttons and links.

use rune_kit::{
    Button, ButtonVariant, ControlSize, CopyButton, IconButton, IconButtonVariant, Link, LinkUnderline, LinkVariant,
};
use rune_theme_projectious::icons as t;

use super::*;
use crate::pose::{Pose, posed};
use crate::stories::helpers::STATES;

fn title(state: &str) -> String {
    crate::stories::cap_first(state)
}

pub(in crate::stories) fn button(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use ButtonVariant::*;
    let variants = [
        ("Neutral", Neutral),
        ("Submit", Submit),
        ("Contrast", Contrast),
        ("Outline", Outline),
        ("Ghost", Ghost),
        ("Ghost, muted", GhostMuted),
        ("Ghost, faint", GhostFaint),
        ("Warning", Warning),
        ("Danger", Danger),
    ];
    let mut sheet = Sheet::new(k);
    for (name, variant) in variants {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            sheet = sheet.state(&title(state), Button::new("Save").variant(variant).state(forced).build(k));
        }
        if variant == Neutral {
            sheet = sheet.state("Loading", Button::new("Save").variant(Loading).build(k));
        }
    }
    let size = |size| Button::new("Save").control_size(size).build(k);
    sheet
        .part("Sizes")
        .states([
            ("Small", size(ControlSize::Small)),
            ("Regular", size(ControlSize::Regular)),
            ("Large", size(ControlSize::Large)),
        ])
        .done()
}

pub(in crate::stories) fn icon_button(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use IconButtonVariant::*;
    let mut sheet = Sheet::new(k);
    for (name, variant) in [("Neutral", Neutral), ("Submit", Submit), ("Contrast", Contrast), ("Ghost", Ghost)] {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            let button = IconButton::new(&t::PLUS).label("Add").variant(variant).state(forced);
            sheet = sheet.state(&title(state), button.build(k));
        }
    }
    sheet.done()
}

pub(in crate::stories) fn copy_button(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let button = || CopyButton::new("projectious.work").label("Copy");
    Sheet::new(k)
        .states([
            ("Default", button().build(k)),
            ("Hover", posed(button().build(k), k, Pose::Hover)),
            ("Pressed", posed(button().build(k), k, Pose::Pressed)),
            ("Focus", posed(button().build(k), k, Pose::Focus)),
            ("Copied", button().copied(true).build(k)),
            ("With label", button().show_label(true).build(k)),
        ])
        .done()
}

pub(in crate::stories) fn link(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let underline = s.preferences.link_underline(k);
    let link = |variant| Link::new("Read the guide").variant(variant).underline(underline).on_press(nothing);
    let mut sheet = Sheet::new(k);
    for (name, variant) in
        [("Accent", LinkVariant::Accent), ("Neutral", LinkVariant::Neutral), ("Muted", LinkVariant::Muted)]
    {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            sheet = sheet.state(&title(state), link(variant).state(forced).build(k));
        }
        sheet = sheet.state("Underlined", link(variant).underline(LinkUnderline::Always).build(k));
    }
    sheet.done()
}
