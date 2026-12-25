//! Generates `src/icons.rs` from the copies of Tabler icons in `brand/icons/` (`icons@v1`).

mod render;
mod source;
mod svg;

use std::fmt::Display;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::Path;

use crate::brand_tokens::{self, Mode};

const OUTPUT: &str = "src/icons.rs";
/// Largest icon or licence, in bytes.
const MAX_BYTES: u64 = 16_384;

/// Why the generator stopped. `Display` is the message without its `error: ` prefix.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("{OUTPUT}: does not match brand/icons; fix: cargo run -p xtask -- brand-icons")]
    Stale,
    #[error("brand/{file}: {reason}")]
    Invalid { file: String, reason: String },
    #[error("{OUTPUT}: {}", brand_tokens::one_line(.0))]
    Output(String),
    #[error("usage: xtask brand-icons [--check]")]
    Usage,
}

impl Error {
    /// The exit status that belongs to the cause.
    pub(crate) fn status(&self) -> u8 {
        match self {
            Self::Usage => 2,
            _ => 1,
        }
    }
}

fn invalid(file: &str, reason: impl Display) -> Error {
    Error::Invalid {
        file: file.to_owned(),
        reason: brand_tokens::one_line(&reason.to_string()),
    }
}

/// How the paths of an icon are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Outline,
    Filled,
}

/// A checked icon: its Tabler name and its paths as SVG elements.
#[derive(Debug)]
struct Icon {
    name: String,
    style: Style,
    paths: String,
}

/// Generates the icons of the workspace at `root`.
pub(crate) fn run(root: &Path, mode: Mode) -> Result<(), Error> {
    let record = bytes(root, source::FILE, brand_tokens::MAX_BYTES)?;
    let source = source::read(&record)?;
    verified(root, source::LICENCE, &source.licence_sha256)?;
    let icons = source
        .icons
        .iter()
        .map(|entry| {
            let file = entry.file();
            let bytes = verified(root, &file, &entry.sha256)?;
            let paths = svg::paths(&bytes, entry.style).map_err(|reason| invalid(&file, reason))?;
            Ok(Icon {
                name: entry.name.clone(),
                style: entry.style,
                paths,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;

    let text = render::icons_rs(&source, &icons);
    let output = root.join(OUTPUT);
    let failed = |error: io::Error| Error::Output(error.to_string());
    match mode {
        Mode::Write => brand_tokens::write(&output, &text).map_err(failed),
        Mode::Check => match fs::read(&output) {
            Ok(current) if current == text.as_bytes() => Ok(()),
            Ok(_) => Err(Error::Stale),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Error::Stale),
            Err(error) => Err(failed(error)),
        },
    }
}

/// The bytes of a file in `brand/` that is not larger than `limit`.
fn bytes(root: &Path, file: &str, limit: u64) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    File::open(root.join("brand").join(file))
        .and_then(|input| input.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|error| invalid(file, format!("cannot be read: {error}")))?;
    if bytes.len() as u64 > limit {
        return Err(invalid(file, format!("larger than {limit} bytes")));
    }
    Ok(bytes)
}

/// The bytes of a copied file whose SHA-256 is the recorded one.
fn verified(root: &Path, file: &str, recorded: &str) -> Result<Vec<u8>, Error> {
    let bytes = bytes(root, file, MAX_BYTES)?;
    let actual = brand_tokens::sha256(&bytes);
    if actual != recorded {
        let reason = format!("SHA-256 is {actual}, but brand/source.toml has {recorded}");
        return Err(invalid(file, reason));
    }
    Ok(bytes)
}
