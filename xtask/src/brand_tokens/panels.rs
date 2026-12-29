//! The brand's colours of code and terminal panels (`base-components@v1`).
//!
//! They do not follow the appearance: a panel is dark unless the application chooses the light one.

use super::tokens::Place;

/// One constant with a dark and a light colour, or several of them.
#[derive(Debug)]
pub(crate) struct Tones {
    pub(crate) name: &'static str,
    /// The places of the dark colours.
    pub(crate) dark: &'static [Place],
    /// As many places of the light colours.
    pub(crate) light: &'static [Place],
}

const fn place(source: &'static str, export: &'static str) -> Place {
    Place { source, export }
}

/// Every colour of a panel that the generator reads from the snapshot.
pub(crate) const PANELS: &[Tones] = &[
    Tones {
        name: "CODE_SURFACE",
        dark: &[place("syntaxScopes.surface", "scale.midnight.deep.2")],
        light: &[place("syntaxLight.surface", "syntax.light.surface")],
    },
    Tones {
        name: "CODE_PLAIN",
        dark: &[place("syntax[token=Plain].hex", "syntax.dark.plain")],
        light: &[place(
            "syntaxLight.roles[role=Plain].hex",
            "syntax.light.plain",
        )],
    },
    Tones {
        name: "CODE_KEYWORD",
        dark: &[place("syntax[token=Keywords].hex", "syntax.dark.keywords")],
        light: &[place(
            "syntaxLight.roles[role=Keywords].hex",
            "syntax.light.keywords",
        )],
    },
    Tones {
        name: "CODE_TYPE",
        dark: &[place(
            "syntax[token=Types and classes].hex",
            "syntax.dark.typesAndClasses",
        )],
        light: &[place(
            "syntaxLight.roles[role=Types and classes].hex",
            "syntax.light.typesAndClasses",
        )],
    },
    Tones {
        name: "CODE_FUNCTION",
        dark: &[place(
            "syntax[token=Functions].hex",
            "syntax.dark.functions",
        )],
        light: &[place(
            "syntaxLight.roles[role=Functions].hex",
            "syntax.light.functions",
        )],
    },
    Tones {
        name: "CODE_STRING",
        dark: &[place("syntax[token=Strings].hex", "syntax.dark.strings")],
        light: &[place(
            "syntaxLight.roles[role=Strings].hex",
            "syntax.light.strings",
        )],
    },
    Tones {
        name: "CODE_NUMBER",
        dark: &[place("syntax[token=Numbers].hex", "syntax.dark.numbers")],
        light: &[place(
            "syntaxLight.roles[role=Numbers].hex",
            "syntax.light.numbers",
        )],
    },
    Tones {
        name: "CODE_OPERATOR",
        dark: &[place(
            "syntax[token=Operators].hex",
            "syntax.dark.operators",
        )],
        light: &[place(
            "syntaxLight.roles[role=Operators].hex",
            "syntax.light.operators",
        )],
    },
    Tones {
        name: "CODE_COMMENT",
        dark: &[place("syntax[token=Comments].hex", "syntax.dark.comments")],
        light: &[place(
            "syntaxLight.roles[role=Comments].hex",
            "syntax.light.comments",
        )],
    },
    Tones {
        name: "TERMINAL_SURFACE",
        dark: &[place("terminal.surface", "terminal.dark.surface")],
        light: &[place("terminalLight.surface", "terminal.light.surface")],
    },
    Tones {
        name: "TERMINAL_TEXT",
        dark: &[place(
            "terminal.chrome[role=Foreground].hex",
            "terminal.dark.foreground",
        )],
        light: &[place(
            "terminalLight.chrome.foreground",
            "terminal.light.foreground",
        )],
    },
    Tones {
        name: "TERMINAL_COLOURS",
        dark: &[
            place("terminal.ansi.1.normal", "terminal.dark.ansi0"),
            place("terminal.ansi.2.normal", "terminal.dark.ansi1"),
            place("terminal.ansi.3.normal", "terminal.dark.ansi2"),
            place("terminal.ansi.4.normal", "terminal.dark.ansi3"),
            place("terminal.ansi.5.normal", "terminal.dark.ansi4"),
            place("terminal.ansi.6.normal", "terminal.dark.ansi5"),
            place("terminal.ansi.7.normal", "terminal.dark.ansi6"),
            place("terminal.ansi.8.normal", "terminal.dark.ansi7"),
            place("terminal.ansi.1.bright", "terminal.dark.ansi8"),
            place("terminal.ansi.2.bright", "terminal.dark.ansi9"),
            place("terminal.ansi.3.bright", "terminal.dark.ansi10"),
            place("terminal.ansi.4.bright", "terminal.dark.ansi11"),
            place("terminal.ansi.5.bright", "terminal.dark.ansi12"),
            place("terminal.ansi.6.bright", "terminal.dark.ansi13"),
            place("terminal.ansi.7.bright", "terminal.dark.ansi14"),
            place("terminal.ansi.8.bright", "terminal.dark.ansi15"),
        ],
        light: &[
            place("terminalLight.ansi.1.hex", "terminal.light.ansi0"),
            place("terminalLight.ansi.2.hex", "terminal.light.ansi1"),
            place("terminalLight.ansi.3.hex", "terminal.light.ansi2"),
            place("terminalLight.ansi.4.hex", "terminal.light.ansi3"),
            place("terminalLight.ansi.5.hex", "terminal.light.ansi4"),
            place("terminalLight.ansi.6.hex", "terminal.light.ansi5"),
            place("terminalLight.ansi.7.hex", "terminal.light.ansi6"),
            place("terminalLight.ansi.8.hex", "terminal.light.ansi7"),
            place("terminalLight.ansi.9.hex", "terminal.light.ansi8"),
            place("terminalLight.ansi.10.hex", "terminal.light.ansi9"),
            place("terminalLight.ansi.11.hex", "terminal.light.ansi10"),
            place("terminalLight.ansi.12.hex", "terminal.light.ansi11"),
            place("terminalLight.ansi.13.hex", "terminal.light.ansi12"),
            place("terminalLight.ansi.14.hex", "terminal.light.ansi13"),
            place("terminalLight.ansi.15.hex", "terminal.light.ansi14"),
            place("terminalLight.ansi.16.hex", "terminal.light.ansi15"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::super::tokens::{FILL_TOKENS, Places};
    use super::*;

    const FIXTURE: &str =
        include_str!("../../../docs/specs/base-components/v1/fixtures/brand-values.toml");

    fn text(value: &toml::Value, key: &str) -> String {
        value[key].as_str().unwrap().to_owned()
    }

    fn place(value: &toml::Value) -> [String; 2] {
        ["source", "export"].map(|key| text(value, key))
    }

    fn own(place: &Place) -> [String; 2] {
        [place.source, place.export].map(str::to_owned)
    }

    #[test]
    fn the_panels_are_those_of_the_fixture_in_its_order() {
        let fixture: toml::Table = FIXTURE.parse().unwrap();
        let places = |entry: &toml::Value, tone: &str| -> Vec<_> {
            entry[tone].as_array().unwrap().iter().map(place).collect()
        };
        let expected: Vec<_> = fixture["tones"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (text(e, "name"), places(e, "dark"), places(e, "light")))
            .collect();
        let own = |places: &[Place]| places.iter().map(own).collect::<Vec<_>>();
        let actual: Vec<_> = PANELS
            .iter()
            .map(|t| (t.name.to_owned(), own(t.dark), own(t.light)))
            .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn the_accent_fill_is_that_of_the_fixture() {
        let fixture: toml::Table = FIXTURE.parse().unwrap();
        let expected: Vec<_> = fixture["brand"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let places = ["light", "navy", "deep"].map(|key| place(&e[key]));
                (text(e, "constant"), places)
            })
            .collect();
        let actual: Vec<_> = FILL_TOKENS
            .iter()
            .map(|token| match &token.places {
                Places::Colours(places) => (token.name.to_owned(), places.each_ref().map(own)),
                Places::Radius(_) => panic!("{} is no colour", token.name),
            })
            .collect();
        assert_eq!(actual, expected);
    }
}
