//! Checks and measurements that need no window: they give comparable numbers on every platform.

use rune::time::Instant;
use rune::{Color, Env, Runtime, TextEdit, WheelEvent};
use rune_kit::{Kit, KitEnv};
use rune_theme_projectious::{Appearance, AppearanceChoice, BRAND_RELEASE, ThemeOptions};

use crate::stats::Summary;
use crate::{State, WINDOW, view};

/// Result of the checks as text to paste into an issue or a chat.
pub struct Report {
    /// The report, one fact on each line.
    pub text: String,
    /// Whether every check passed.
    pub passed: bool,
}

struct Lines {
    lines: Vec<String>,
    failed: usize,
}

impl Lines {
    fn check(&mut self, name: &str, passed: bool, detail: &str) {
        let result = if passed { "PASS" } else { "FAIL" };
        self.failed += usize::from(!passed);
        self.lines.push(format!("{result}  {name}: {detail}"));
    }
}

fn name(appearance: Appearance) -> String {
    format!("{appearance:?}")
}

fn choice_for(appearance: Appearance) -> AppearanceChoice {
    match appearance {
        Appearance::NavyDark => AppearanceChoice::NavyDark,
        Appearance::DeepDark => AppearanceChoice::DeepDark,
        _ => AppearanceChoice::Light,
    }
}

fn kit(appearance: Appearance) -> Kit {
    let env = KitEnv::new(appearance.is_dark());
    ThemeOptions::new()
        .with_appearance(choice_for(appearance))
        .kit(&env)
}

/// *WCAG 2.2* contrast ratio of two opaque colours.
fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (a.luminance(), b.luminance());
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Checks the theme and measures the processor time of a change without a window.
#[must_use]
pub fn headless_report() -> Report {
    let mut out = Lines {
        lines: Vec::new(),
        failed: 0,
    };
    out.lines.push(format!("brand release: {BRAND_RELEASE}"));

    for &appearance in Appearance::all() {
        let kit = kit(appearance);
        out.lines.push(format!(
            "{}: page {} text {} accent {} focus {}",
            name(appearance),
            kit.c.page.hex(),
            kit.c.text_base.hex(),
            kit.c.icon_accent.hex(),
            kit.c.border_focus.hex()
        ));
        out.check(
            &format!("{} dark flag", name(appearance)),
            kit.dark == appearance.is_dark(),
            &kit.dark.to_string(),
        );
        for (label, colour, minimum) in [
            ("text on page", kit.c.text_base, 4.5),
            ("muted text on page", kit.c.text_muted, 4.5),
            ("focus ring on page", kit.c.border_focus, 3.0),
        ] {
            let ratio = contrast(colour, kit.c.page);
            out.check(
                &format!("{} {label}", name(appearance)),
                ratio >= minimum,
                &format!("{ratio:.2}:1, needs {minimum}:1"),
            );
        }
    }

    let follows = !AppearanceChoice::System.resolve(false).is_dark()
        && AppearanceChoice::System.resolve(true).is_dark()
        && AppearanceChoice::DeepDark.resolve(false).is_dark();
    out.check(
        "choice rules",
        follows,
        "System follows the system, Deep Dark does not",
    );

    let (state_kept, frames) = switch_without_window(60);
    out.check(
        "state after 60 changes",
        state_kept,
        "text, switch and scroll position",
    );
    if let Some(summary) = Summary::of(&frames) {
        out.lines.push(format!(
            "change without window (CPU only): {}",
            summary.line()
        ));
    }

    let passed = out.failed == 0;
    out.lines.push(if passed {
        "result: all checks passed".to_owned()
    } else {
        format!("result: {} check(s) FAILED", out.failed)
    });
    Report {
        text: out.lines.join("\n"),
        passed,
    }
}

/// Changes the appearance `count` times in a runtime without a window. Returns whether the state
/// stayed the same, and the time of each change in milliseconds.
fn switch_without_window(count: usize) -> (bool, Vec<f64>) {
    let state = State {
        name: TextEdit::new("Ada"),
        notify: true,
        ..State::default()
    };
    let env = Env::new(false, 2.0);
    let mut runtime = Runtime::new(state, view, WINDOW, env);
    runtime.frame(0.0);
    let top = |runtime: &Runtime<State>| {
        runtime
            .presented("section-buttons")
            .map(|(rect, _)| rect[1])
    };
    let unscrolled = top(&runtime);
    runtime.wheel_event(
        WheelEvent::new(0.0, -300.0)
            .at(WINDOW.0 / 2.0, WINDOW.1 / 2.0)
            .precise(true),
    );
    for _ in 0..30 {
        runtime.frame(1.0 / 60.0);
    }
    let position = top(&runtime);

    let choices = AppearanceChoice::all();
    let mut times = Vec::with_capacity(count);
    for index in 0..count {
        let start = Instant::now();
        runtime.state.choose(choices[index % choices.len()]);
        runtime.invalidate();
        runtime.frame(1.0 / 60.0);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let kept = runtime.state.name.text == "Ada"
        && runtime.state.notify
        && position.is_some()
        && position != unscrolled
        && top(&runtime) == position;
    (kept, times)
}

#[cfg(test)]
mod tests {
    use super::headless_report;

    #[test]
    fn every_check_passes() {
        let report = headless_report();
        assert!(report.passed, "{}", report.text);
    }
}
