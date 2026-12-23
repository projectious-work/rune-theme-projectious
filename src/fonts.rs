//! The brand's fonts, as files of the pinned brand release (`assets/fonts/`), under the SIL Open Font
//! License 1.1. They cover Latin; other scripts come from the system.

/// The font files of Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono, for `AppSpec::fonts`.
///
/// They are WOFF2 files, which Rune reads only with its Cargo feature `woff2`. Without it, Rune drops
/// them with a message, and text appears in the system's fonts.
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/plus-jakarta-sans-latin-variable.woff2"),
    include_bytes!("../assets/fonts/source-sans-3-latin-variable.woff2"),
    include_bytes!("../assets/fonts/ibm-plex-mono-latin-400.woff2"),
];

/// The families for running and monospaced text, for `AppSpec::families`.
///
/// Rune reads them as CSS lists. The brand's file of Source Sans 3 has the family name of its default
/// weight, ExtraLight, although it holds every weight; the second name is for an installed copy.
pub const FAMILIES: (&str, &str) = (
    "'Source Sans 3 ExtraLight', 'Source Sans 3'",
    "IBM Plex Mono",
);
