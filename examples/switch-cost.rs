//! Measures how long a change of the appearance takes, without a window.
//!
//! `cargo run --release --example switch-cost` changes the choice 100 times in the view of the
//! example `consumer-minimal`. Each time counts from the replacement of the `KitTheme` to the end
//! of the next frame. Drawing on the GPU is not included.

#[path = "consumer-minimal.rs"]
#[expect(dead_code, reason = "this example uses the view, but opens no window")]
mod consumer_minimal;

use std::time::{Duration, Instant};

use consumer_minimal::{State, view};
use rune::{Env, Runtime};
use rune_theme_projectious::AppearanceChoice;

const CHANGES: usize = 100;
const FRAME_SECONDS: f64 = 1.0 / 60.0;

fn main() {
    let mut app = Runtime::new(State::default(), view, (480.0, 480.0), Env::new(false, 1.0));
    app.frame(0.0);

    // The application starts with the first choice, so the first change goes to the second one.
    let choices = AppearanceChoice::all().iter().cycle().skip(1);
    let mut times: Vec<Duration> = choices
        .take(CHANGES)
        .map(|&choice| {
            let start = Instant::now();
            app.update(|state, tx| {
                state.choose(choice);
                tx.instant();
            });
            app.frame(FRAME_SECONDS);
            start.elapsed()
        })
        .collect();

    times.sort_unstable();
    let milliseconds = |time: Duration| time.as_secs_f64() * 1000.0;
    let middle = CHANGES / 2;
    let median = f64::midpoint(milliseconds(times[middle - 1]), milliseconds(times[middle]));
    println!("median: {median:.2} ms");
    println!("max: {:.2} ms", milliseconds(times[CHANGES - 1]));
}
