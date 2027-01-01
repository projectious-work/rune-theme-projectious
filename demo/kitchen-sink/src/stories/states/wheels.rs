//! The wheels of `states--wheel-picker`, which roll on after a flick, as on a phone.
//!
//! Rune `6e57ad7` has such a movement (`momentum_poll`), but its spring ends every flick after about half a second. So
//! Rune tells where a drag ends and how fast it was, and [`Wheels::tick`] moves the wheel from there. Rune's spring does the
//! rest: the last step onto a row, the stop at the first and last row, and the steps of keys and of a mouse wheel.

use std::cell::Cell;

use rune::{El, Haptic, Tx};
use rune_kit::{
    DateValue, DateWheel, DateWheelState, HourCycle, Kit, TimeValue, TimeWheel, TimeWheelState, WheelOption,
    WheelPhase, WheelPicker, WheelPickerState,
};

use super::{Sheet, fields};
use crate::G;
use crate::pose::{Pose, posed};

/// The friction that grows with the speed, per second: a list on a phone loses 0.2 % of its speed in a millisecond.
const DRAG: f64 = 2.0;

/// The friction that stays the same, in rows per second squared. It brings a slow wheel to a stop.
const BRAKE: f64 = 4.0;

/// Rows per second. A slower release goes to the nearest row, and a faster one does not roll further.
const FLICK: std::ops::RangeInclusive<f64> = 1.0..=150.0;

/// A part of a row that nobody sees. Rune's spring covers it and then reports the row as chosen.
const NEAR: f64 = 0.01;

/// Seconds without a movement after which a wheel counts as left alone.
const LEFT_ALONE: f64 = 0.2;

/// The first and the last year of a date wheel without limits of its own.
const YEARS: (i32, i32) = (1900, 2100);

/// Seconds until a wheel with this speed stands still.
fn time_to_rest(speed: f64) -> f64 {
    (1.0 + DRAG * speed / BRAKE).ln() / DRAG
}

/// The speed of a wheel that stands still after this time.
fn speed_before_rest(time: f64) -> f64 {
    BRAKE / DRAG * ((DRAG * time).exp() - 1.0)
}

/// The rows that a wheel still covers in the time before it stands still.
fn rows_before_rest(time: f64) -> f64 {
    BRAKE / DRAG.powi(2) * ((DRAG * time).exp() - 1.0 - DRAG * time)
}

/// The time in which a wheel covers exactly these rows before it stands still.
fn time_for_rows(rows: f64) -> f64 {
    let (mut low, mut high) = (0.0, time_to_rest(*FLICK.end()) + 1.0);
    for _ in 0..40 {
        let middle = (low + high) / 2.0;
        if rows_before_rest(middle) < rows { low = middle } else { high = middle }
    }
    low
}

/// The rows of a wheel.
struct Rows {
    count: usize,
    /// The last row is followed by the first one.
    endless: bool,
    disabled: Option<usize>,
    /// The row of the value, where the value is kept apart from the wheel.
    chosen: Option<usize>,
}

impl Rows {
    fn last(&self) -> f64 {
        self.count as f64 - 1.0
    }

    fn nearest(&self, place: f64) -> Option<usize> {
        if self.endless {
            return Some(place.round().rem_euclid(self.count as f64) as usize);
        }
        let away = |row: &usize| (*row as f64 - place).abs();
        (0..self.count).filter(|row| self.disabled != Some(*row)).min_by(|a, b| away(a).total_cmp(&away(b)))
    }
}

/// A wheel that rolls on.
#[derive(Clone, Copy)]
struct Roll {
    /// Where it comes to rest, and when.
    place: f64,
    at: f64,
    /// 1 towards the last row, -1 towards the first one.
    way: f64,
}

/// What one wheel does between two frames.
#[derive(Clone, Copy, Default)]
struct Motion {
    roll: Option<Roll>,
    /// Its place and speed after the last frame. Another one means that a person has moved it.
    seen: (f64, f64),
    /// Since when it stands between two rows.
    alone: Option<f64>,
}

impl Motion {
    /// Moves a wheel to its place at the time `now`. True while it is not at rest.
    fn step(&mut self, wheel: &mut WheelPickerState, rows: &Rows, calm: bool, now: f64, tx: &mut Tx) -> bool {
        let moved = self.seen != (wheel.offset(), wheel.velocity());
        if moved {
            (self.roll, self.alone) = (None, None);
        }
        match wheel.phase() {
            WheelPhase::Dragging => return false,
            WheelPhase::Settling if !moved => return true,
            WheelPhase::Settling => {
                if calm {
                    wheel.target_index().into_iter().for_each(|row| finish(wheel, row, rows, 0.0, now));
                } else if wheel.velocity().abs() > *FLICK.start() {
                    self.roll = Roll::start(wheel, rows, now);
                }
                if self.roll.is_none() {
                    return true;
                }
            }
            WheelPhase::Idle => {}
        }
        match self.roll {
            Some(roll) => {
                if !roll.step(wheel, rows, now, tx) {
                    self.roll = None;
                }
                true
            }
            None => self.settle(wheel, rows, calm, now),
        }
    }

    /// Brings a wheel that was left between two rows onto the nearest one.
    ///
    /// Rune `6e57ad7` does this when the movement on a trackpad ends, but browsers do not report that end.
    fn settle(&mut self, wheel: &mut WheelPickerState, rows: &Rows, calm: bool, now: f64) -> bool {
        let Some(row) = not_chosen(wheel, rows.chosen) else { return false };
        if now >= *self.alone.get_or_insert(now) + LEFT_ALONE {
            let away = if calm { 0.0 } else { wheel.offset() - row as f64 };
            finish(wheel, row, rows, away, now);
            self.alone = None;
        }
        true
    }
}

/// Lets Rune's spring take a wheel onto a row that is `away` rows from its place. Only a spring that moves reports the row.
fn finish(wheel: &mut WheelPickerState, row: usize, rows: &Rows, away: f64, now: f64) {
    wheel.set_offset(row as f64 + if away.abs() < NEAR { NEAR.copysign(away) } else { away });
    wheel.start_glide(row, rows.count, rows.endless, now);
}

impl Roll {
    /// A roll that begins with the speed of the wheel and ends on a row, or beyond the first or last one.
    fn start(wheel: &WheelPickerState, rows: &Rows, now: f64) -> Option<Self> {
        let (from, way) = (wheel.offset(), wheel.velocity().signum());
        let free = from + way * rows_before_rest(time_to_rest(wheel.velocity().abs().min(*FLICK.end())));
        let place = if rows.endless {
            free.round()
        } else if (-0.5..=rows.last() + 0.5).contains(&free) {
            rows.nearest(free)? as f64
        } else {
            free
        };
        let left = (place - from) * way;
        (left > NEAR).then(|| Roll { place, at: now + time_for_rows(left), way })
    }

    /// Moves the wheel. False when Rune's spring has taken over.
    fn step(self, wheel: &mut WheelPickerState, rows: &Rows, now: f64, tx: &mut Tx) -> bool {
        let time = (self.at - now).max(0.0);
        let left = rows_before_rest(time);
        let place = self.place - self.way * left;
        if !rows.endless && !(0.0..=rows.last()).contains(&place) {
            // It runs against the end and springs back.
            wheel.set_offset(place.clamp(0.0, rows.last()));
            let speed = (-self.way * speed_before_rest(time)) as f32;
            wheel.finish_drag(speed, 1.0, rows.count, false, true, now, |row| rows.disabled == Some(row));
            return false;
        }
        let Some(row) = rows.nearest(place) else { return false };
        if left <= NEAR {
            finish(wheel, row, rows, -self.way * NEAR, now);
            return false;
        }
        if wheel.selected_index() != Some(row) {
            tx.haptic(Haptic::Selection);
        }
        wheel.snap_to_index(row);
        wheel.set_offset(if rows.endless { place.rem_euclid(rows.count as f64) } else { place });
        true
    }
}

/// The row nearest to the middle, if the wheel stands still without having chosen it.
fn not_chosen(wheel: &WheelPickerState, chosen: Option<usize>) -> Option<usize> {
    let row = wheel.selected_index().filter(|_| wheel.phase() == WheelPhase::Idle)?;
    let between = (wheel.offset() - wheel.offset().round()).abs() > 1e-4;
    (between || chosen.is_some_and(|chosen| chosen != row)).then_some(row)
}

/// The wheels that turn, in the order of `Wheels::motions`.
const TURNING: [&str; 7] = ["wheel", "focus", "date-year", "date-month", "date-day", "time-hour", "time-minute"];

/// What the wheels remember.
pub struct Wheels {
    wheel: WheelPickerState,
    focused: WheelPickerState,
    disabled: WheelPickerState,
    options: Vec<WheelOption<u8>>,
    date: DateWheelState,
    time: TimeWheelState,
    motions: [Motion; TURNING.len()],
    /// Less motion is asked for. The view knows it and sets it here.
    pub calm: Cell<bool>,
}

impl Default for Wheels {
    fn default() -> Self {
        Wheels {
            wheel: WheelPickerState::at(2),
            focused: WheelPickerState::at(2),
            disabled: WheelPickerState::at(2),
            options: (1..=6)
                .map(|n| WheelOption { value: n, label: format!("{n} people"), disabled: n == 5 })
                .collect(),
            date: DateWheelState::new(fields::day(15)),
            time: TimeWheelState::new(TimeValue::hm(9, 30).expect("a time")),
            motions: Default::default(),
            calm: Cell::new(false),
        }
    }
}

impl Wheels {
    /// The row of the value of each wheel, where the value is kept apart from the wheel.
    fn chosen(&self) -> [Option<usize>; TURNING.len()] {
        let (date, time) = (self.date.value(), self.time.value());
        [
            None,
            None,
            usize::try_from(date.year() - YEARS.0).ok(),
            Some(usize::from(date.month()) - 1),
            Some(usize::from(date.day()) - 1),
            Some(usize::from(time.hour())),
            Some(usize::from(time.minute())),
        ]
    }

    fn turning(&mut self) -> [(&mut WheelPickerState, Rows); TURNING.len()] {
        let date = self.date.value();
        let days = DateValue::days_in_month(date.year(), date.month());
        let [_, _, year, month, day, hour, minute] = self.chosen();
        let people = || Rows { count: 6, endless: false, disabled: Some(4), chosen: None };
        let endless = |count, chosen| Rows { count, endless: true, disabled: None, chosen };
        let years = (YEARS.1 - YEARS.0) as usize + 1;
        [
            (&mut self.wheel, people()),
            (&mut self.focused, people()),
            (&mut self.date.year, Rows { count: years, endless: false, disabled: None, chosen: year }),
            (&mut self.date.month, endless(12, month)),
            (&mut self.date.day, endless(days.into(), day)),
            (&mut self.time.hour, endless(24, hour)),
            (&mut self.time.minute, endless(60, minute)),
        ]
    }

    /// Whether a wheel stands between two rows. [`tick`](Self::tick) runs before the movement of a trackpad arrives, so the
    /// view has to ask for one more frame.
    pub fn unsettled(&self) -> bool {
        let (date, time) = (&self.date, &self.time);
        [&self.wheel, &self.focused, &date.year, &date.month, &date.day, &time.hour, &time.minute]
            .into_iter()
            .zip(self.chosen())
            .any(|(wheel, chosen)| not_chosen(wheel, chosen).is_some())
    }

    /// Moves the wheels that roll or settle. True while one of them does, so that the view is built again.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let (calm, mut motions) = (self.calm.get(), self.motions);
        let mut moving = false;
        for (motion, (wheel, rows)) in motions.iter_mut().zip(self.turning()) {
            moving |= motion.step(wheel, &rows, calm, now, tx);
        }
        // Rune's spring. It also changes the date and the time when a wheel comes to rest.
        self.wheel.poll(now, tx);
        self.focused.poll(now, tx);
        self.date.poll(now, None, None, tx);
        self.time.poll(now, HourCycle::H24, 1, None, None, tx);
        for (motion, (wheel, _)) in motions.iter_mut().zip(self.turning()) {
            motion.seen = (wheel.offset(), wheel.velocity());
        }
        self.motions = motions;
        if moving {
            tx.wake_at(now);
        }
        moving
    }

    /// Stops a wheel that rolls.
    fn hold(&mut self, n: usize) {
        self.motions[n].roll = None;
    }
}

/// A finger or the mouse on a wheel that rolls stops it.
fn held(mut part: El) -> El {
    if let Some(n) = TURNING.iter().position(|key| part.key.as_deref() == Some(*key)) {
        return part.on_any_press(move |s: &mut G, _, at, _| {
            if (0.0..=at.w).contains(&at.x) && (0.0..=at.h).contains(&at.y) {
                s.states.wheels.hold(n);
            }
        });
    }
    part.children = std::mem::take(&mut part.children).into_iter().map(held).collect();
    part
}

pub(in crate::stories) fn wheel_picker(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let wheels = &s.states.wheels;
    let wheel = |key: &str, state| {
        WheelPicker::new(state, &wheels.options).key(key).label("Table for").width(160.0).momentum_poll(true)
    };
    // Without `on_edit` a wheel takes the scrolling but does not turn.
    let chosen = wheel("wheel", &wheels.wheel).on_edit(|s: &mut G| &mut s.states.wheels.wheel);
    let focused = wheel("focus", &wheels.focused).on_edit(|s: &mut G| &mut s.states.wheels.focused);
    let date =
        DateWheel::new(&wheels.date).key("date").momentum_poll(true).on_edit(|s: &mut G| &mut s.states.wheels.date);
    let time =
        TimeWheel::new(&wheels.time).key("time").momentum_poll(true).on_edit(|s: &mut G| &mut s.states.wheels.time);
    Sheet::new(k)
        .states([
            ("Third chosen, fifth disabled", held(chosen.build(k))),
            ("Focus", held(posed(focused.build(k), k, Pose::Focus))),
            ("Disabled", wheel("disabled", &wheels.disabled).disabled(true).build(k)),
        ])
        .part("Date and time")
        .states([("Date", held(date.build(k))), ("Time", held(time.build(k)))])
        .done()
}
