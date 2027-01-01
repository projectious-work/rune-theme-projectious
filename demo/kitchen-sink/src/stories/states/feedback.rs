//! Progress, scrolling, and lists that are moved by hand.

use rune::{Tx, text};
use rune_kit::swipe_row::{SwipeAction, SwipeActionTone, SwipeEvent, SwipeRow, SwipeSide, SwipeState};
use rune_kit::{
    DateValue, DateWheel, DateWheelState, HourCycle, ListRow, Loader, NumberPad, Progress, ProgressCircle,
    ScrollBarStyle, ScrollOverflow, Skeleton, SortableItem, SortableList, SortableState, Spinner, TimeValue, TimeWheel,
    TimeWheelState, WheelOption, WheelPhase, WheelPicker, WheelPickerState,
};

use super::*;
use crate::pose::{Pose, posed, posed_nth};
use crate::stories::scroll_bar::scroll_feed_with;

/// What the parts that are moved by hand remember.
pub struct Gestures {
    closed: SwipeState<u8>,
    before: SwipeState<u8>,
    after: SwipeState<u8>,
    sortable: SortableState,
    wheel: WheelPickerState,
    focused_wheel: WheelPickerState,
    disabled_wheel: WheelPickerState,
    options: Vec<WheelOption<u8>>,
    date: DateWheelState,
    time: TimeWheelState,
    /// Where the wheels were when one last moved between its rows, and when that was.
    turned: Option<([f64; 7], f64)>,
    pin: String,
}

impl Default for Gestures {
    fn default() -> Self {
        let open = |side, width| {
            let mut state = SwipeState::new();
            let _ = state.step(SwipeEvent::Open { id: 0, side, width });
            state
        };
        Gestures {
            closed: SwipeState::new(),
            before: open(SwipeSide::Leading, 80.0),
            after: open(SwipeSide::Trailing, 160.0),
            sortable: SortableState::new(),
            wheel: WheelPickerState::at(2),
            focused_wheel: WheelPickerState::at(2),
            disabled_wheel: WheelPickerState::at(2),
            options: (1..=6)
                .map(|n| WheelOption { value: n, label: format!("{n} people"), disabled: n == 5 })
                .collect(),
            date: DateWheelState::new(fields::day(15)),
            time: TimeWheelState::new(TimeValue::hm(9, 30).expect("a time")),
            turned: None,
            pin: String::new(),
        }
    }
}

/// Seconds without a movement after which a wheel counts as left alone.
const LEFT_ALONE: f64 = 0.2;

/// The first and the last year of a date wheel without limits of its own.
const YEARS: (i32, i32) = (1900, 2100);

/// The row nearest to the middle, if the wheel stopped without choosing it. `chosen` is the row of the value, where
/// the value is kept apart from the wheel.
fn not_chosen(wheel: &WheelPickerState, chosen: Option<usize>) -> Option<usize> {
    let row = wheel.selected_index().filter(|_| wheel.phase() == WheelPhase::Idle)?;
    let between = (wheel.offset() - wheel.offset().round()).abs() > 1e-4;
    (between || chosen.is_some_and(|chosen| chosen != row)).then_some(row)
}

impl Gestures {
    /// For each wheel, in the order of `turned`, the row that it stopped at without choosing it.
    fn left(&self) -> [Option<usize>; 7] {
        let (date, time) = (self.date.value(), self.time.value());
        [
            not_chosen(&self.wheel, None),
            not_chosen(&self.focused_wheel, None),
            not_chosen(&self.date.year, usize::try_from(date.year() - YEARS.0).ok()),
            not_chosen(&self.date.month, Some(usize::from(date.month()) - 1)),
            not_chosen(&self.date.day, Some(usize::from(date.day()) - 1)),
            not_chosen(&self.time.hour, Some(usize::from(time.hour()))),
            not_chosen(&self.time.minute, Some(usize::from(time.minute()))),
        ]
    }

    /// Whether [`settle`](Self::settle) has something to do. It runs before the movement arrives, so the view has to ask for
    /// one more frame.
    pub fn unsettled(&self) -> bool {
        self.left().iter().any(Option::is_some)
    }

    /// Brings a wheel that was left between two rows onto the nearest one. True when it has done so.
    ///
    /// Rune `6e57ad7` does this when the movement on a trackpad ends, but browsers do not report that end.
    pub fn settle(&mut self, now: f64, tx: &mut Tx) -> bool {
        let left = self.left();
        if left.iter().all(Option::is_none) {
            self.turned = None;
            return false;
        }

        let Gestures { date, time, .. } = self;
        let places = [&self.wheel, &self.focused_wheel, &date.year, &date.month, &date.day, &time.hour, &time.minute]
            .map(WheelPickerState::offset);
        let since = self.turned.filter(|(before, _)| *before == places).map_or(now, |(_, since)| since);
        if now < since + LEFT_ALONE {
            self.turned = Some((places, since));
            tx.wake_at(since + LEFT_ALONE);
            return false;
        }

        let [wheel, focused, year, month, day, hour, minute] = left;
        self.turned = None;
        if let Some(row) = wheel {
            self.wheel.snap_to_index(row);
        }
        if let Some(row) = focused {
            self.focused_wheel.snap_to_index(row);
        }
        let first = DateValue::new(YEARS.0, 1, 1).expect("a date");
        let last = DateValue::new(YEARS.1, 12, 31).expect("a date");
        if let Some(row) = year {
            self.date.set_year(YEARS.0 + row as i32, first, last);
        }
        if let Some(row) = month {
            self.date.set_month(row as u8 + 1, first, last);
        }
        if let Some(row) = day {
            self.date.set_day(row as u8 + 1, first, last);
        }
        if let Some(row) = hour {
            self.time.set_hour_24(row as u8);
        }
        if let Some(row) = minute {
            self.time.set_minute_with_rollover(row as u8, 1, false, HourCycle::H24);
        }
        true
    }
}

pub(in crate::stories) fn progress(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let bar = |value| Progress::new(value).label("Upload");
    Sheet::new(k)
        .wide("Empty", 240.0, bar(Some(0.0)).build(k))
        .wide("Half", 240.0, bar(Some(0.5)).build(k))
        .wide("Full", 240.0, bar(Some(1.0)).build(k))
        .wide("Unknown length", 240.0, bar(None).build(k))
        .wide("With its value", 240.0, bar(Some(0.4)).show_value().build(k))
        .done()
}

pub(in crate::stories) fn progress_circle(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let circle = |value| ProgressCircle::new(value).label("Upload").build(k);
    Sheet::new(k).states([("Empty", circle(0.0)), ("Half", circle(0.5)), ("Full", circle(1.0))]).done()
}

pub(in crate::stories) fn spinner(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    Sheet::new(k)
        .states([
            ("Default", Spinner::new().build(k)),
            ("Large", Spinner::new().size(32.0).build(k)),
            ("Accent", Spinner::new().color(k.c.icon_accent).build(k)),
        ])
        .done()
}

pub(in crate::stories) fn loader(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    Sheet::new(k)
        .states([
            ("Default", Loader::new().build(k)),
            ("Large", Loader::new().size(32.0).build(k)),
            ("Paused", Loader::new().paused(true).build(k)),
        ])
        .done()
}

pub(in crate::stories) fn skeleton(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    Sheet::new(k)
        .state("Block", Skeleton::new().size(160.0, 60.0).build(k))
        .state("Circle", Skeleton::new().circle(40.0).build(k))
        .wide("Lines", 240.0, Skeleton::new().lines(3).build(k))
        .done()
}

fn long(k: &Kit) -> Vec<El> {
    (1..=20)
        .map(|n| {
            text(format!("Entry {n}")).font(k.ty.ui).color(k.c.text_base).px(10.0).py(4.0).key(format!("entry-{n}"))
        })
        .collect()
}

pub(in crate::stories) fn scroll_bar(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let list = |thumb, track: bool| {
        let style = ScrollBarStyle::native(thumb, k.c.border_strong).inside().always_visible();
        let style = if track { style.track(k.c.layer_02) } else { style };
        scroll_feed_with(k, 24, None, style)
    };
    Sheet::new(k)
        .wide("At rest", 360.0, list(k.c.border_base, false))
        .wide("Hover", 360.0, list(k.c.border_strong, false))
        .wide("With a track", 360.0, list(k.c.border_base, true))
        .done()
}

pub(in crate::stories) fn scroll_overflow(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let strip = |key: &str| {
        let viewport = row().scroll_x().scroll_edge_fade(24.0).child(row().key("list").children(long(k)));
        ScrollOverflow::new(key, viewport).fill(k.c.layer_01).build(k).w(300.0).h(32.0)
    };
    Sheet::new(k).state("More at the end", strip("strip")).done()
}

pub(in crate::stories) fn sortable_list(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    let items = ["Plan", "Build", "Check", "Publish"].into_iter().enumerate().map(|(i, name)| {
        SortableItem::new(name, name, ListRow::new(name).key(name).selected(i == 1).build(k))
            .selected(i == 1)
            .draggable(i != 3)
    });
    let list = SortableList::new("states-steps")
        .label("Steps")
        .items(items)
        .gap(4.0)
        .state(&s.states.gestures.sortable, |s: &mut G| &mut s.states.gestures.sortable)
        .on_move(|_: &mut G, _| {})
        .build_layered(k, layer);
    Sheet::new(k).wide("Second selected, last fixed", 260.0, list).done()
}

pub(in crate::stories) fn swipe_row(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let gestures = &s.states.gestures;
    let one = |key: &str, state| {
        let content = ListRow::new("Release notes").description("Swipe to either side").build(k).h(52.0);
        SwipeRow::new(key, 0u8, state, content)
            .label("Release notes")
            .leading(SwipeAction::new("read", "Read").tone(SwipeActionTone::Accent))
            .trailing(SwipeAction::new("later", "Later").tone(SwipeActionTone::Warning))
            .trailing(SwipeAction::new("delete", "Delete").danger())
            .bind(|s: &mut G| &mut s.states.gestures.closed)
            .build(k)
    };
    Sheet::new(k)
        .wide("Closed", 320.0, one("closed", &gestures.closed))
        .wide("Open to the right", 320.0, one("before", &gestures.before))
        .wide("Open to the left", 320.0, one("after", &gestures.after))
        .done()
}

pub(in crate::stories) fn wheel_picker(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let gestures = &s.states.gestures;
    let wheel = |key: &str, state| WheelPicker::new(state, &gestures.options).key(key).label("Table for").width(160.0);
    // Without `on_edit` a wheel takes the scrolling but does not turn.
    let chosen = wheel("wheel", &gestures.wheel).on_edit(|s: &mut G| &mut s.states.gestures.wheel);
    let focused = wheel("focus", &gestures.focused_wheel).on_edit(|s: &mut G| &mut s.states.gestures.focused_wheel);
    let date = DateWheel::new(&gestures.date).key("date").on_edit(|s: &mut G| &mut s.states.gestures.date);
    let time = TimeWheel::new(&gestures.time).key("time").on_edit(|s: &mut G| &mut s.states.gestures.time);
    Sheet::new(k)
        .states([
            ("Third chosen, fifth disabled", chosen.build(k)),
            ("Focus", posed(focused.build(k), k, Pose::Focus)),
            ("Disabled", wheel("disabled", &gestures.disabled_wheel).disabled(true).build(k)),
        ])
        .part("Date and time")
        .states([("Date", date.build(k)), ("Time", time.build(k))])
        .done()
}

pub(in crate::stories) fn number_pad(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    use rune_kit::number_pad::PadAppearance;
    let pad = |appearance| {
        NumberPad::bind(&s.states.gestures.pin, |s: &mut G| &mut s.states.gestures.pin).appearance(appearance)
    };
    let mut sheet = Sheet::new(k);
    for (name, appearance) in
        [("Plain", PadAppearance::Plain), ("Tinted", PadAppearance::Tinted), ("Minimal", PadAppearance::Minimal)]
    {
        sheet = sheet.wide(name, 200.0, pad(appearance).build(k));
    }
    sheet
        .wide("Key hovered", 200.0, posed_nth(pad(PadAppearance::Plain).build(k), k, Pose::Hover, 0))
        .wide("Key focused", 200.0, posed_nth(pad(PadAppearance::Plain).build(k), k, Pose::Focus, 0))
        .wide("Disabled", 200.0, pad(PadAppearance::Plain).disabled(true).build(k))
        .done()
}
