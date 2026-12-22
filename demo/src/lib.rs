//! Demo of the projectious.work theme for Rune, for the desktop and the browser.
//!
//! It shows Rune Kit components in each appearance, and a results box with checks and timings that
//! can be copied.

mod bench;
mod checks;
mod stats;
mod view;

use std::cell::RefCell;

use rune::{App, AppSpec, TextEdit, Tx};
use rune_kit::KitTheme;
use rune_theme_projectious::{AppearanceChoice, ThemeOptions};

use bench::Bench;
pub use checks::{Report, headless_report};
use view::view;

const WINDOW: (f32, f32) = (1080.0, 820.0);

/// Facts about the window that only the view can read.
#[derive(Default)]
struct Machine {
    renderer: String,
    size: String,
}

struct State {
    choice: AppearanceChoice,
    theme: KitTheme,
    name: TextEdit,
    notify: bool,
    remember: bool,
    plan: usize,
    volume: f32,
    presses: u32,
    bench: Bench,
    report: Option<String>,
    machine: RefCell<Machine>,
}

impl Default for State {
    fn default() -> Self {
        let choice = AppearanceChoice::default();
        Self {
            choice,
            theme: ThemeOptions::new().with_appearance(choice).kit_theme(),
            name: TextEdit::new(""),
            notify: true,
            remember: false,
            plan: 0,
            volume: 0.6,
            presses: 0,
            bench: Bench::default(),
            report: None,
            machine: RefCell::default(),
        }
    }
}

impl State {
    fn choose(&mut self, choice: AppearanceChoice) {
        self.choice = choice;
        self.theme = ThemeOptions::new().with_appearance(choice).kit_theme();
    }

    fn pick(&mut self, choice: AppearanceChoice, tx: &mut Tx) {
        self.choose(choice);
        tx.set_color_scheme(choice.color_scheme());
    }
}

/// Opens the demo. In the browser, the page calls this once when the module has loaded.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    let spec = AppSpec {
        poll: Some(poll),
        ..AppSpec::new("projectious.work theme demo", WINDOW, State::default, view)
    };
    App::new(spec).run();
}

/// Starts the measurement by itself when asked to, once the first frames are on the screen.
fn poll(state: &mut State, clock: f64, tx: &mut Tx) -> bool {
    if state.bench.started() || !platform::autorun() {
        return false;
    }
    if clock < 1.5 {
        tx.wake_after(std::time::Duration::from_millis(250));
        return false;
    }
    bench::start(state, tx);
    true
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    /// Set by `scripts/demo-macos.sh`.
    pub(crate) fn autorun() -> bool {
        std::env::var_os("THEME_DEMO_AUTORUN").is_some()
    }

    pub(crate) fn describe() -> String {
        format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
    }

    /// The script finds the report between these two lines.
    pub(crate) fn publish(report: &str) {
        println!(
            "----- BEGIN THEME DEMO REPORT -----\n{report}\n----- END THEME DEMO REPORT -----"
        );
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen(inline_js = "
        export function userAgent() { return navigator.userAgent; }
        export function publish(report) { console.log(report); window.__themeDemoReport = report; }
    ")]
    extern "C" {
        #[wasm_bindgen(js_name = userAgent)]
        fn user_agent() -> String;
        #[wasm_bindgen(js_name = publish)]
        fn publish_js(report: &str);
    }

    /// Open the page with `?autorun` to start the measurement by itself.
    pub(crate) fn autorun() -> bool {
        rune::web::current_url().is_some_and(|url| url.contains("autorun"))
    }

    pub(crate) fn describe() -> String {
        format!("web, {}", user_agent())
    }

    pub(crate) fn publish(report: &str) {
        publish_js(report);
    }
}
