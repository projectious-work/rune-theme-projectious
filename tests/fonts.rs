//! The brand's fonts in Rune with its feature `woff2` (`font-registration@v1`: FRG-002, FRG-004, FRG-005,
//! FRG-010). `tests/consumer.rs` covers an application without the feature.

mod common;

use rune::text::{TextSystem, font_epoch};
use rune::tok::Family;
use rune_theme_projectious::{FAMILIES, register_fonts};

/// One test, because Rune keeps its fonts for the whole process.
#[test]
fn registered_fonts_are_found_and_registering_again_changes_nothing() {
    let system = || TextSystem::for_window(&[], FAMILIES);
    let before = system().resolved_family(Family::Named("Plus Jakarta Sans"));
    assert_eq!(before, None, "the test needs a system without the font");

    assert_eq!(register_fonts(), Ok(()));
    let system = system();
    let spec = common::toml("docs/specs/font-registration/v1/interfaces.toml");
    let used = [
        Family::Named("Plus Jakarta Sans"),
        Family::Sans,
        Family::Mono,
    ];
    for (font, family) in common::list(&spec, "font").into_iter().zip(used) {
        let found = system.resolved_family(family);
        assert_eq!(found.as_deref(), Some(common::string(font, "family")));
    }

    let epoch = font_epoch();
    assert_eq!(register_fonts(), Ok(()));
    assert_eq!(font_epoch(), epoch);
}

#[test]
fn the_documentation_shows_the_call() {
    let spec = common::toml("docs/specs/font-registration/v1/interfaces.toml");
    let documentation = spec["documentation"].as_table();
    let documentation = documentation.unwrap_or_else(|| panic!("no table documentation"));
    for page in common::strings(documentation, "pages") {
        let page = common::text(page);
        for fact in common::strings(documentation, "facts") {
            assert!(page.contains(fact), "no {fact}");
        }
    }
}
