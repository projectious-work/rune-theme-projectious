//! The brand's fonts, as files of the pinned brand release (`brand/fonts/`), under the SIL Open Font
//! License 1.1. They are the complete files of their makers; scripts that a file lacks come from the
//! system.

use std::error::Error;
use std::fmt;

/// The font files of Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono.
///
/// [`register_fonts`] gives them to Rune and says which it could not read. Alternatively, an
/// application hands them over itself, in `AppSpec::fonts`; then Rune drops a file that it cannot read,
/// and the application does not learn of it.
///
/// They are WOFF2 files, which Rune reads only with its Cargo feature `woff2`.
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../brand/fonts/plus-jakarta-sans-latin-variable.woff2"),
    include_bytes!("../brand/fonts/source-sans-3-latin-variable.woff2"),
    include_bytes!("../brand/fonts/ibm-plex-mono-latin-400.woff2"),
];

/// The families for running and monospaced text, for `AppSpec::families`.
///
/// Rune reads them as CSS lists. The brand's variable file of Source Sans 3 has the family name
/// `SourceSans3VF`; the second name is for an installed copy.
pub const FAMILIES: (&str, &str) = ("'SourceSans3VF', 'Source Sans 3'", "IBM Plex Mono");

/// For each file of [`FONTS`], the name of the font and the family name in the file, by which
/// [`FAMILIES`] and the theme find it.
const NAMES: [(&str, &str); 3] = [
    ("Plus Jakarta Sans", "Plus Jakarta Sans"),
    ("Source Sans 3", "SourceSans3VF"),
    ("IBM Plex Mono", "IBM Plex Mono"),
];

/// Gives the brand's fonts to Rune, for all windows of the application.
///
/// Call it once at the start, before the first window opens, and set `AppSpec::families` to
/// [`FAMILIES`]. Leave `AppSpec::fonts` for fonts of your own. Another call changes nothing and
/// gives the same result.
///
/// # Errors
///
/// [`UnregisteredFonts`] names the fonts that Rune could not register. The others are registered, and
/// the theme works without the missing ones: their text appears in another font. The usual cause is
/// that the application does not turn on Rune's Cargo feature `woff2`; then all three are missing.
///
/// ```
/// if let Err(error) = rune_theme_projectious::register_fonts() {
///     eprintln!("warning: {error}");
/// }
/// ```
pub fn register_fonts() -> Result<(), UnregisteredFonts> {
    register(FONTS)
}

/// Registers `files`, which belong to [`NAMES`] in this order.
fn register(files: &[&'static [u8]]) -> Result<(), UnregisteredFonts> {
    let missing: Vec<&'static str> = NAMES
        .iter()
        .zip(files)
        .filter(|((_, family), file)| {
            let registered = rune::text::add_static_font(file);
            // A file with another family name would be registered, but nobody would find it.
            !registered
                .iter()
                .any(|name| name.eq_ignore_ascii_case(family))
        })
        .map(|((font, _), _)| *font)
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(UnregisteredFonts { fonts: missing })
    }
}

/// The error of [`register_fonts`]: brand fonts that Rune could not register.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnregisteredFonts {
    fonts: Vec<&'static str>,
}

impl UnregisteredFonts {
    /// The names of the missing fonts, at least one, in the order of [`FONTS`]: `Plus Jakarta Sans`,
    /// `Source Sans 3`, `IBM Plex Mono`.
    #[must_use]
    pub fn fonts(&self) -> &[&'static str] {
        &self.fonts
    }
}

impl fmt::Display for UnregisteredFonts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Rune could not register the brand fonts {}; it reads them only with its Cargo feature `woff2`",
            self.fonts.join(", ")
        )
    }
}

impl Error for UnregisteredFonts {}

#[cfg(test)]
mod tests {
    use super::{FONTS, NAMES, register};

    /// The start of a WOFF2 file without its content.
    const DAMAGED: &[u8] = b"wOF2 and nothing that follows";

    fn missing(files: [&'static [u8]; 3]) -> Vec<&'static str> {
        register(&files).map_or_else(|error| error.fonts().to_vec(), |()| Vec::new())
    }

    #[test]
    fn every_file_has_its_name() {
        assert_eq!(FONTS.len(), NAMES.len());
    }

    #[test]
    fn only_the_damaged_files_are_reported_in_order() {
        let [heading, text, code] = [FONTS[0], FONTS[1], FONTS[2]];
        assert_eq!(missing([heading, DAMAGED, code]), ["Source Sans 3"]);
        assert_eq!(
            missing([DAMAGED, text, &[]]),
            ["Plus Jakarta Sans", "IBM Plex Mono"]
        );
        assert_eq!(missing([DAMAGED; 3]), NAMES.map(|(font, _)| font));
        assert!(missing([heading, text, code]).is_empty());
    }

    #[test]
    fn a_file_with_another_family_name_is_reported() {
        assert_eq!(missing([FONTS[0], FONTS[2], FONTS[2]]), ["Source Sans 3"]);
    }
}
