//! Development tool of `rune-theme-projectious`.
//!
//! `cargo run --locked -p xtask -- brand-tokens` writes `src/brand.rs` from the brand snapshot in
//! `brand/`; with `--check` it only compares. It uses the current directory as the workspace root.

mod brand_tokens;

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use brand_tokens::{Error, Mode};

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let result = parse(&arguments).and_then(|mode| brand_tokens::run(Path::new("."), mode));
    // A closed output stream must not turn a finished run into a panic, so write errors are dropped.
    match result {
        Ok(()) => {
            writeln!(std::io::stdout(), "brand values: ok").ok();
            ExitCode::SUCCESS
        }
        Err(error) => {
            writeln!(std::io::stderr(), "error: {error}").ok();
            ExitCode::from(error.status())
        }
    }
}

fn parse(arguments: &[std::ffi::OsString]) -> Result<Mode, Error> {
    match arguments {
        [command] if command == "brand-tokens" => Ok(Mode::Write),
        [command, option] if command == "brand-tokens" && option == "--check" => Ok(Mode::Check),
        _ => Err(Error::Usage),
    }
}
