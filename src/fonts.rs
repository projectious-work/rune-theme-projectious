//! The brand's fonts, as files of the pinned brand release (`brand/fonts/`), under the SIL Open Font
//! License 1.1. Plus Jakarta Sans covers Latin only, the other two are the complete
//! files of their makers; other scripts come from the system.

/// The font files of Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono, for `AppSpec::fonts`.
///
/// They are WOFF2 files, which Rune reads only with its Cargo feature `woff2`. Without it, Rune drops
/// them with a message, and text appears in the system's fonts.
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
