//! Controls that pick a value without typing.

use rune_kit::{
    Checkbox, Combobox, ComboboxOption, PopupItem, PopupList, RadioGroup, RadioItem, RangeSlider, SegmentedControl,
    Select, SelectAppearance, Slider, Switch,
};

use super::*;
use crate::pose::{Pose, posed};
use crate::stories::helpers::STATES;

fn title(state: &str) -> String {
    crate::stories::cap_first(state)
}

pub(in crate::stories) fn checkbox(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let mut sheet = Sheet::new(k);
    for (name, checked, mixed) in [("Off", false, false), ("On", true, false), ("Partly on", false, true)] {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            let checkbox = Checkbox::new(checked).indeterminate(mixed).label("Weekly report").state(forced);
            sheet = sheet.state(&title(state), checkbox.build(k));
        }
    }
    let described = Checkbox::new(true).label("Weekly report").description("Every Monday at 8:00.");
    sheet.part("More").state("With description", described.build(k)).done()
}

pub(in crate::stories) fn radio(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let mut sheet = Sheet::new(k);
    for (name, chosen) in [("Not chosen", false), ("Chosen", true)] {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            sheet = sheet.state(&title(state), RadioItem::new("Monthly", chosen).state(forced).build(k));
        }
    }
    let group = || {
        RadioGroup::new().label("Billing").item(RadioItem::new("Monthly", true)).item(RadioItem::new("Yearly", false))
    };
    sheet
        .part("Group")
        .states([
            ("Default", group().build(k)),
            ("Invalid", group().invalid(true).build(k)),
            ("Disabled", group().disabled(true).build(k)),
        ])
        .done()
}

pub(in crate::stories) fn switch(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let mut sheet = Sheet::new(k);
    for (name, on) in [("Off", false), ("On", true)] {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            sheet = sheet.state(&title(state), Switch::new(on).label("Alerts").state(forced).build(k));
        }
    }
    sheet.done()
}

pub(in crate::stories) fn slider(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let slider = |key: &str| Slider::new(key, 60.0).range(0.0..=100.0).label("Volume").width(180.0);
    let mut sheet = Sheet::new(k);
    for (state, forced) in STATES {
        sheet = sheet.state(&title(state), slider(state).state(forced).build(k));
    }
    sheet.state("Mixed values", slider("mixed").mixed(true).build(k)).done()
}

pub(in crate::stories) fn range_slider(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let mut sheet = Sheet::new(k);
    for (state, forced) in STATES {
        let slider = RangeSlider::new(state, 20.0, 70.0).range(0.0..=100.0).label("Price").width(180.0);
        sheet = sheet.state(&title(state), slider.state(forced).build(k));
    }
    sheet.done()
}

pub(in crate::stories) fn segmented_control(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const VIEWS: [&str; 3] = ["Day", "Week", "Month"];
    let mut sheet = Sheet::new(k);
    for (name, part) in [("Chosen part", 0), ("Other part", 1)] {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            let control = SegmentedControl::new(&VIEWS, Some(0)).label("View").fit().segment_state(part, forced);
            sheet = sheet.state(&title(state), control.on_pick(|_: &mut G, _, _| {}).build(k));
        }
    }
    sheet.done()
}

const CITIES: [&str; 4] = ["Berlin", "Hamburg", "Leipzig", "Munich"];

pub(in crate::stories) fn select(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let select = |key: String, appearance| {
        Select::new(key, &CITIES).label("City").placeholder("Pick a city").appearance(appearance)
    };
    let mut sheet = Sheet::new(k);
    for (name, appearance) in [("In a line", SelectAppearance::Inline), ("As a field", SelectAppearance::Field)] {
        sheet = sheet.part(name);
        for (state, forced) in STATES {
            let one = select(format!("{name}-{state}"), appearance).current(Some("Berlin")).state(forced);
            sheet = sheet.state(&title(state), one.trigger(k));
        }
        sheet = sheet
            .state("Empty", select(format!("{name}-empty"), appearance).trigger(k))
            .state("Invalid", select(format!("{name}-invalid"), appearance).invalid(true).trigger(k));
    }
    let mut above = Vec::new();
    let open = select("open".into(), SelectAppearance::Field).current(Some("Berlin")).open(true);
    let trigger = open.build(k, &mut above);
    sheet.part("Open").wide("Open", 300.0, opened(trigger, above, 200.0)).done()
}

pub(in crate::stories) fn combobox(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let options = CITIES.map(|city| ComboboxOption::new(city, city));
    let combobox = |key: &str| {
        Combobox::new(key, &s.states.closed, &options, |s: &mut G| &mut s.states.closed)
            .label("City")
            .placeholder("Pick a city")
    };
    let trigger = |key: &str| combobox(key).current(Some("Berlin")).build_trigger(k);
    let mut above = Vec::new();
    let open = Combobox::new("open", &s.states.open, &options, |s: &mut G| &mut s.states.open)
        .label("City")
        .current(Some("Berlin"))
        .build(k, &mut above);
    Sheet::new(k)
        .states([
            ("Default", trigger("default")),
            ("Hover", posed(trigger("hover"), k, Pose::Hover)),
            ("Focus", posed(trigger("focus"), k, Pose::Focus)),
            ("Empty", combobox("empty").build_trigger(k)),
            ("Disabled", combobox("disabled").current(Some("Berlin")).disabled(true).build_trigger(k)),
        ])
        .part("Open")
        .wide("Open", 300.0, opened(open, above, 230.0))
        .done()
}

pub(in crate::stories) fn popup_list(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let list = |key: &str| PopupList::<G>::new(key, "nowhere").label("Commands");
    let entries = || {
        [
            PopupItem::section_header("write", "Write"),
            PopupItem::new("heading", "Heading").description("A title for a section"),
            PopupItem::new("list", "List"),
            PopupItem::divider("line"),
            PopupItem::new("image", "Image").disabled(true),
        ]
    };
    Sheet::new(k)
        .wide("Second entry active", 300.0, list("active").items(entries()).active(Some(2)).build_list(k))
        .wide("Empty", 300.0, list("empty").empty_message("Nothing found").build_list(k))
        .done()
}
