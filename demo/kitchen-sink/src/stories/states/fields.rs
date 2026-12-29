//! Controls that take text, numbers and dates.

use rune::TextEdit;
use rune_kit::{
    ColorPicker, DateField, DateFieldState, DatePicker, DatePickerState, DateTimeField, DateTimeFieldState,
    DateTimeValue, DateValue, Field, FindBar, FindBarAppearance, Hsv, NumberField, NumberFieldState, ShortcutRecorder,
    ShortcutRecorderState, State, TextArea, TextField, TextInput, TimeField, TimeFieldState, TimeValue,
};

use super::*;
use crate::pose::{Pose, posed, posed_nth};

const FORCED: [(&str, State); 4] =
    [("Default", State::Rest), ("Hover", State::Hover), ("Focus", State::Focus), ("Disabled", State::Disabled)];

pub(in crate::stories) fn text_field(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let empty = TextEdit::new("");
    let filled = TextEdit::new("Ada Lovelace");
    let input = |edit| TextInput::new(edit).label("Name").placeholder("First and last name").width(Some(200.0));
    let mut sheet = Sheet::new(k).part("Filled in");
    for (name, state) in FORCED {
        sheet = sheet.state(name, input(&filled).state(state).build(k));
    }
    sheet
        .state("Invalid", input(&filled).invalid(true).build(k))
        .state("Read-only", input(&filled).read_only(true).build(k))
        .part("Empty")
        .state("Default", input(&empty).build(k))
        .state("Disabled", input(&empty).state(State::Disabled).build(k))
        .part("With its label")
        .wide("Default", 260.0, TextField::new("Name", &filled).build(k))
        .wide("Disabled", 260.0, TextField::new("Name", &filled).disabled(true).build(k))
        .done()
}

pub(in crate::stories) fn text_area(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let empty = TextEdit::new("");
    let filled = TextEdit::new("We move on Friday.\nPlease pack your desk.");
    let area = |edit| TextArea::new(edit).label("Message").placeholder("Write a message").width(Some(240.0));
    let mut sheet = Sheet::new(k);
    for (name, state) in FORCED {
        sheet = sheet.state(name, area(&filled).state(state).build(k));
    }
    sheet
        .state("Empty", area(&empty).build(k))
        .state("Invalid", area(&filled).invalid(true).build(k))
        .state("Read-only", area(&filled).read_only(true).build(k))
        .done()
}

pub(in crate::stories) fn number_field(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let (value, none) = (NumberFieldState::new(Some(12.0)), NumberFieldState::new(None));
    let field = |state| NumberField::new(state).label("Amount").stepper(true).width(Some(140.0));
    let mut sheet = Sheet::new(k);
    for (name, state) in FORCED {
        sheet = sheet.state(name, field(&value).state(state).build(k));
    }
    sheet
        .state("Empty", field(&none).allow_empty(true).placeholder("None").build(k))
        .state("Invalid", field(&value).invalid(true).build(k))
        .state("Read-only", field(&value).read_only(true).build(k))
        .state("With unit", field(&value).suffix("kg").build(k))
        .done()
}

pub(super) fn day(day: u8) -> DateValue {
    DateValue::new(2026, 4, day).expect("a day in April")
}

pub(in crate::stories) fn date_picker(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let chosen = DatePickerState::new(Some(day(15)));
    let picker = || {
        DatePicker::new(&chosen)
            .today(day(9))
            .is_disabled(|date| date.day() > 24)
            .on_edit(|s: &mut G| &mut s.states.day)
            .on_select(|_: &mut G, _| {})
    };
    let due = DateFieldState::new(Some(day(15)));
    let mut sheet = Sheet::new(k)
        .state("Today, chosen and disabled days", picker().build(k))
        .state("A day hovered", posed_nth(picker().build(k), k, Pose::Hover, 20))
        .part("Field");
    for (name, state) in FORCED {
        sheet = sheet.state(name, DateField::new(&due).label("Due date").state(state).build(k, &mut Vec::new()));
    }
    sheet.state("Invalid", DateField::new(&due).label("Due date").invalid(true).build(k, &mut Vec::new())).done()
}

pub(in crate::stories) fn time_field(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let start = TimeFieldState::new(TimeValue::hm(9, 30));
    let both = DateTimeFieldState::new(Some(DateTimeValue::new(day(15), TimeValue::hm(9, 30).expect("a time"))));
    let mut sheet = Sheet::new(k).part("Time");
    for (name, state) in FORCED {
        sheet = sheet.state(name, TimeField::new(&start).label("Start").state(state).build(k));
    }
    sheet = sheet
        .state("Invalid", TimeField::new(&start).label("Start").invalid(true).build(k))
        .state("Read-only", TimeField::new(&start).label("Start").read_only(true).build(k))
        .part("Date and time");
    for (name, state) in FORCED {
        sheet = sheet.state(name, DateTimeField::new(&both).label("Start").state(state).build(k));
    }
    sheet.done()
}

pub(in crate::stories) fn field(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let edit = TextEdit::new("ada@example");
    let input = |invalid| TextInput::new(&edit).label("E-mail").invalid(invalid).width(None).build(k).w_full();
    let field = |invalid| Field::new().label("E-mail").control(input(invalid));
    Sheet::new(k)
        .wide("Default", 260.0, field(false).build(k))
        .wide("With help", 260.0, field(false).info().suffix("Only for this order.").build(k))
        .wide("Error", 260.0, field(true).error("Enter a complete address.").build(k))
        .done()
}

pub(in crate::stories) fn find_bar(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let (query, empty) = (TextEdit::new("theme"), TextEdit::new(""));
    let bar = |edit| {
        FindBar::new(edit)
            .appearance(FindBarAppearance::Floating)
            .on_step(|_: &mut G, _, _| {})
            .on_close(|_: &mut G, _| {})
    };
    Sheet::new(k)
        .wide("Empty", 420.0, bar(&empty).build(k))
        .wide("Found", 420.0, bar(&query).matches(Some(1), 3).build(k))
        .wide("Nothing found", 420.0, bar(&query).matches(None, 0).build(k))
        .done()
}

pub(in crate::stories) fn color_picker(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let brand = ["#1d3352", "#e05232", "#546a82"].map(|hex| Hsv::from_hex(hex).expect("a colour"));
    let hex = TextEdit::new("#e05232");
    let picker = || {
        ColorPicker::new(brand[1])
            .label("Colour")
            .size(220.0, 130.0)
            .swatches(brand)
            .hex_field(&hex, |s: &mut G| &mut s.states.hex)
    };
    Sheet::new(k).states([("Default", picker().build(k)), ("Disabled", picker().disabled(true).build(k))]).done()
}

pub(in crate::stories) fn shortcut_recorder(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let set = ShortcutRecorderState::new("ctrl+shift+space".parse().ok());
    let none = ShortcutRecorderState::new(None);
    let recorder = |key: &str, state: &ShortcutRecorderState| {
        ShortcutRecorder::new(key, state, |s: &mut G| &mut s.states.shortcut).label("Open search").width(200.0)
    };
    Sheet::new(k)
        .states([
            ("Default", recorder("set", &set).build(k)),
            ("Focus", posed(recorder("focus", &set).build(k), k, Pose::Focus)),
            ("Empty", recorder("empty", &none).build(k)),
            ("Disabled", recorder("disabled", &set).disabled(true).build(k)),
            ("Try it", recorder("try", &s.states.shortcut).build(k)),
        ])
        .done()
}
