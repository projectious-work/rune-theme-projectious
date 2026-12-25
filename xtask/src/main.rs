//! Development tool of `rune-theme-projectious`.
//!
//! `cargo run --locked -p xtask -- brand-tokens` writes `src/brand.rs` from the brand snapshot in
//! `brand/`, and `brand-icons` writes `src/icons.rs` from `brand/icons/`; with `--check` they only
//! compare. Both use the current directory as the workspace root.

mod brand_icons;
mod brand_tokens;

use std::ffi::OsString;
use std::fmt::Display;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use brand_tokens::Mode;

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let root = Path::new(".");
    match arguments.split_first() {
        Some((command, options)) if command == "brand-icons" => {
            let result = mode(options)
                .ok_or(brand_icons::Error::Usage)
                .and_then(|mode| brand_icons::run(root, mode));
            report("brand icons: ok", result.map_err(|e| (e.status(), e)))
        }
        command => {
            let options = command.filter(|(command, _)| *command == "brand-tokens");
            let result = options
                .and_then(|(_, options)| mode(options))
                .ok_or(brand_tokens::Error::Usage)
                .and_then(|mode| brand_tokens::run(root, mode));
            report("brand values: ok", result.map_err(|e| (e.status(), e)))
        }
    }
}

/// What the options after a command ask for; `None` if they are wrong.
fn mode(options: &[OsString]) -> Option<Mode> {
    match options {
        [] => Some(Mode::Write),
        [option] if option == "--check" => Some(Mode::Check),
        _ => None,
    }
}

/// Prints the outcome and returns its exit status.
fn report(success: &str, result: Result<(), (u8, impl Display)>) -> ExitCode {
    // A closed output stream must not turn a finished run into a panic, so write errors are dropped.
    match result {
        Ok(()) => {
            writeln!(std::io::stdout(), "{success}").ok();
            ExitCode::SUCCESS
        }
        Err((status, error)) => {
            writeln!(std::io::stderr(), "error: {error}").ok();
            ExitCode::from(status)
        }
    }
}
