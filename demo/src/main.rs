//! Desktop entry point of the demo.

fn main() {
    if std::env::args().any(|arg| arg == "--check") {
        let report = theme_demo::headless_report();
        println!("{}", report.text);
        std::process::exit(i32::from(!report.passed));
    }
    theme_demo::start();
}
