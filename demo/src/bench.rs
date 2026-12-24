//! Measures appearance changes in the real window.

use rune::time::Instant;
use rune::{PresentedOutcome, Tx};
use rune_theme_projectious::AppearanceChoice;

use crate::stats::Summary;
use crate::{State, checks, platform};

const CHANGES: usize = 90;
const FRAMES: usize = 180;

/// Only the dark appearances: changing between light and dark on every frame would make the whole
/// window flash, which can cause seizures (*WCAG 2.2*, criterion 2.3.1).
const CYCLE: [AppearanceChoice; 2] = [AppearanceChoice::NavyDark, AppearanceChoice::DeepDark];

/// Progress of the measurement.
#[derive(Default)]
pub(crate) struct Bench {
    phase: Phase,
    before: AppearanceChoice,
    changes: Vec<f64>,
    frames: Vec<f64>,
    discarded: usize,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Phase {
    #[default]
    Idle,
    Changes,
    Frames,
    Done,
}

impl Bench {
    pub(crate) fn started(&self) -> bool {
        self.phase != Phase::Idle
    }

    pub(crate) fn running(&self) -> bool {
        matches!(self.phase, Phase::Changes | Phase::Frames)
    }

    /// Completed share, from 0 to 1.
    pub(crate) fn progress(&self) -> f32 {
        (self.changes.len() + self.frames.len()) as f32 / (CHANGES + FRAMES) as f32
    }
}

/// Starts a new measurement, unless one is running.
pub(crate) fn start(state: &mut State, tx: &mut Tx) {
    if state.bench.running() {
        return;
    }
    state.report = None;
    state.bench = Bench {
        phase: Phase::Changes,
        before: state.choice,
        ..Bench::default()
    };
    change(state, tx);
}

/// Changes the appearance and measures until the new frame has been shown.
fn change(state: &mut State, tx: &mut Tx) {
    let start = Instant::now();
    state.choose(CYCLE[state.bench.changes.len() % CYCLE.len()]);
    tx.instant();
    tx.after_presented(move |state: &mut State, outcome, tx| {
        let time = elapsed(start, outcome);
        state.bench.discarded += usize::from(outcome == PresentedOutcome::Discarded);
        state.bench.changes.push(time);
        if state.bench.changes.len() < CHANGES {
            change(state, tx);
        } else {
            state.bench.phase = Phase::Frames;
            state.pick(state.bench.before, tx);
            frame(tx, None);
        }
    });
}

/// Draws frame after frame with a moving progress bar and measures the time between them.
fn frame(tx: &mut Tx, previous: Option<Instant>) {
    tx.instant();
    tx.after_presented(move |state: &mut State, outcome, tx| {
        let shown = match outcome {
            PresentedOutcome::Presented(Some(at)) => at,
            _ => Instant::now(),
        };
        if let Some(previous) = previous {
            state.bench.frames.push(milliseconds(previous, shown));
        }
        if state.bench.frames.len() < FRAMES {
            frame(tx, Some(shown));
        } else {
            finish(state);
        }
    });
}

fn finish(state: &mut State) {
    state.bench.phase = Phase::Done;
    let checks = checks::headless_report();
    let machine = state.machine.borrow();
    let mut lines = vec![
        format!(
            "theme-demo {}, {} build",
            env!("CARGO_PKG_VERSION"),
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
        ),
        format!("platform: {}", platform::describe()),
        format!("renderer: {}", machine.renderer),
        format!("window: {}", machine.size),
        checks.text,
    ];
    for (name, times) in [
        ("change to frame on screen", &state.bench.changes),
        ("time between frames", &state.bench.frames),
    ] {
        if let Some(summary) = Summary::of(times) {
            lines.push(format!("{name}: {}", summary.line()));
        }
    }
    lines.push(format!("frames not shown: {}", state.bench.discarded));
    drop(machine);
    let report = lines.join("\n");
    platform::publish(&report);
    state.report = Some(report);
}

fn elapsed(start: Instant, outcome: PresentedOutcome) -> f64 {
    match outcome {
        PresentedOutcome::Presented(Some(at)) => milliseconds(start, at),
        _ => milliseconds(start, Instant::now()),
    }
}

fn milliseconds(from: Instant, to: Instant) -> f64 {
    to.saturating_duration_since(from).as_secs_f64() * 1000.0
}
