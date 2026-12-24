#![forbid(unsafe_code)]

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    kitchen_sink::measure::prepare();
    kitchen_sink::build_app().run();
}
