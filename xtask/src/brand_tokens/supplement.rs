//! `brand/supplement.toml`: brand values that the release states only in prose or in a style sheet.

use toml::{Table, Value};

use super::error::Error;
use super::source::is_relative_path;
use super::values::in_range;

/// The entries behind a constant of `brand.rs`, and the format that they must have.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Entry {
    /// A number in the accepted range.
    Number(&'static str),
    /// A number from 0 to 1.
    Opacity(&'static str),
    /// One colour for every appearance.
    Colour(&'static str),
    /// Two entries, `<name>.light` and `<name>.dark`; both dark appearances share the second.
    Shades(&'static str),
}

/// A checked value; colours are six lower-case digits.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Supplied {
    Number(f64),
    Colour(String),
    Shades { light: String, dark: String },
}

/// The entries the supplement must have, in the order in which they are checked, each with its constant in
/// `brand.rs`: those of `theme-foundation@v8`, then those of `accessibility-preferences@v1`.
pub(crate) const ENTRIES: [(Entry, &str); 23] = [
    (
        Entry::Number("control-height.regular"),
        "CONTROL_HEIGHT_REGULAR",
    ),
    (
        Entry::Number("control-height.large"),
        "CONTROL_HEIGHT_LARGE",
    ),
    (
        Entry::Number("control-height.extra-large"),
        "CONTROL_HEIGHT_EXTRA_LARGE",
    ),
    (Entry::Shades("contrast.text"), "CONTRAST_TEXT"),
    (
        Entry::Shades("contrast.text-secondary"),
        "CONTRAST_TEXT_SECONDARY",
    ),
    (Entry::Shades("contrast.edge"), "CONTRAST_EDGE"),
    (Entry::Shades("contrast.link"), "CONTRAST_LINK"),
    (
        Entry::Shades("contrast.accent-text"),
        "CONTRAST_ACCENT_TEXT",
    ),
    (Entry::Shades("contrast.accent"), "CONTRAST_ACCENT"),
    (Entry::Shades("contrast.success"), "CONTRAST_SUCCESS"),
    (Entry::Shades("contrast.warning"), "CONTRAST_WARNING"),
    (Entry::Shades("contrast.danger"), "CONTRAST_DANGER"),
    (Entry::Shades("contrast.info"), "CONTRAST_INFO"),
    (Entry::Shades("contrast.focus"), "CONTRAST_FOCUS"),
    (Entry::Colour("transparency.scrim"), "OPAQUE_SCRIM"),
    (
        Entry::Opacity("transparency.scrim-opacity"),
        "OPAQUE_SCRIM_OPACITY",
    ),
    (
        Entry::Number("contrast.focus-width"),
        "CONTRAST_FOCUS_WIDTH",
    ),
    (Entry::Number("text-size.large"), "TEXT_SIZE_LARGE"),
    (Entry::Number("text-size.larger"), "TEXT_SIZE_LARGER"),
    (Entry::Number("text-size.huge"), "TEXT_SIZE_HUGE"),
    (Entry::Number("text-size.double"), "TEXT_SIZE_DOUBLE"),
    (
        Entry::Number("text-spacing.line-height"),
        "LOOSE_LINE_HEIGHT",
    ),
    (Entry::Number("text-spacing.letters"), "LOOSE_LETTERS"),
];
const KEYS: [&str; 4] = ["name", "value", "path", "line"];

impl Entry {
    /// The name without `.light` and `.dark`.
    pub(crate) fn name(self) -> &'static str {
        let (Self::Number(name) | Self::Opacity(name) | Self::Colour(name) | Self::Shades(name)) =
            self;
        name
    }

    /// The names of its entries in the file.
    fn names(self) -> Vec<String> {
        match self {
            Self::Shades(name) => vec![format!("{name}.light"), format!("{name}.dark")],
            _ => vec![self.name().to_owned()],
        }
    }
}

/// The checked values, in the order of [`ENTRIES`].
pub(crate) type Supplement = Vec<Supplied>;

/// Checks the known names first, then reports entries with another name or without one.
pub(crate) fn read(supplement: &Table) -> Result<Supplement, Error> {
    let entries: &[Value] = supplement
        .get("value")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);

    let supplied = ENTRIES
        .iter()
        .map(|(entry, _)| supplied(entries, *entry))
        .collect::<Result<Vec<_>, Error>>()?;

    let known: Vec<String> = ENTRIES
        .iter()
        .flat_map(|(entry, _)| entry.names())
        .collect();
    for entry in entries {
        match name(entry) {
            Some(name) if known.iter().any(|known| known == name) => {}
            Some(unknown) => return Err(invalid(unknown)),
            None => return Err(invalid("value")),
        }
    }
    Ok(supplied)
}

fn supplied(entries: &[Value], entry: Entry) -> Result<Supplied, Error> {
    let number = |name, largest| {
        let number = one(entries, name).and_then(number);
        let number = number.filter(|number| *number <= largest);
        number.map(Supplied::Number).ok_or_else(|| invalid(name))
    };
    let colour = |name: &str| {
        let colour = one(entries, name).and_then(colour);
        colour.ok_or_else(|| invalid(name))
    };
    match entry {
        Entry::Number(name) => number(name, f64::MAX),
        Entry::Opacity(name) => number(name, 1.0),
        Entry::Colour(name) => colour(name).map(Supplied::Colour),
        Entry::Shades(name) => Ok(Supplied::Shades {
            light: colour(&format!("{name}.light"))?,
            dark: colour(&format!("{name}.dark"))?,
        }),
    }
}

fn name(entry: &Value) -> Option<&str> {
    entry.get("name")?.as_str()
}

fn invalid(name: &str) -> Error {
    Error::InvalidSupplement { name: name.into() }
}

/// The value of the only entry with this name, if its other members are valid.
fn one<'a>(entries: &'a [Value], wanted: &str) -> Option<&'a Value> {
    let mut matching = entries.iter().filter(|entry| name(entry) == Some(wanted));
    let (Some(entry), None) = (matching.next(), matching.next()) else {
        return None;
    };
    let entry = entry.as_table()?;
    let known = entry.keys().all(|key| KEYS.contains(&key.as_str()));
    let path = entry.get("path")?.as_str().is_some_and(is_relative_path);
    let line = entry
        .get("line")?
        .as_integer()
        .is_some_and(|line| line >= 1);
    entry.get("value").filter(|_| known && path && line)
}

fn number(value: &Value) -> Option<f64> {
    let number = match value {
        Value::Integer(number) => i32::try_from(*number).ok().map(f64::from),
        Value::Float(number) => Some(*number),
        _ => None,
    };
    number.filter(|number| in_range(*number))
}

/// `#` and six lower-case digits.
fn colour(value: &Value) -> Option<String> {
    let digits = value.as_str()?.strip_prefix('#')?;
    let valid = digits.len() == 6
        && digits
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    valid.then(|| digits.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUPPLEMENT: &str = include_str!("../../../brand/supplement.toml");

    fn cause(supplement: &str) -> Option<String> {
        match read(&supplement.parse().unwrap()) {
            Ok(_) => None,
            Err(Error::InvalidSupplement { name }) => Some(name),
            Err(other) => panic!("unexpected cause: {other}"),
        }
    }

    #[test]
    fn the_committed_supplement_holds_every_value() {
        let values = read(&SUPPLEMENT.parse().unwrap()).unwrap();
        assert_eq!(values.len(), ENTRIES.len());
        assert_eq!(values[..3], [32.0, 40.0, 48.0].map(Supplied::Number));
        let secondary = Supplied::Shades {
            light: "1e2b38".to_owned(),
            dark: "e2e9f2".to_owned(),
        };
        assert_eq!(values[4], secondary);
        assert_eq!(values[14], Supplied::Colour("142438".to_owned()));
        assert_eq!(values[15], Supplied::Number(0.94));
    }

    #[test]
    fn a_colour_and_an_opacity_have_a_format_of_their_own() {
        for (valid, invalid, name) in [
            (
                "\"#1e2b38\"",
                "\"#1E2B38\"",
                "contrast.text-secondary.light",
            ),
            ("\"#1e2b38\"", "\"1e2b38\"", "contrast.text-secondary.light"),
            ("\"#e2e9f2\"", "\"#e2e9f\"", "contrast.text-secondary.dark"),
            ("\"#142438\"", "0.5", "transparency.scrim"),
            ("value = 0.94", "value = 1.01", "transparency.scrim-opacity"),
            ("text-size.large\"", "text-size.small\"", "text-size.large"),
        ] {
            assert!(SUPPLEMENT.contains(valid), "{valid}");
            let changed = SUPPLEMENT.replacen(valid, invalid, 1);
            assert_eq!(cause(&changed).as_deref(), Some(name), "{invalid}");
        }
    }

    #[test]
    fn a_member_with_a_wrong_format_names_its_entry() {
        for (valid, invalid) in [
            ("value = 32", "value = -1"),
            ("value = 32", "value = 10000"),
            ("value = 32", "value = nan"),
            ("value = 32", "value = \"2\""),
            ("value = 32", ""),
            ("path = \"src/", "path = \"../src/"),
            ("path = \"src/", "path = \"/src/"),
            ("line = 27", "line = 0"),
            ("line = 27", "line = 1.5"),
            ("line = 27", ""),
            ("line = 27", "line = 27\nnote = \"x\""),
        ] {
            let changed = SUPPLEMENT.replacen(valid, invalid, 1);
            assert_eq!(
                cause(&changed).as_deref(),
                Some("control-height.regular"),
                "{invalid}"
            );
        }
    }

    #[test]
    fn missing_repeated_unknown_and_nameless_entries_are_reported() {
        assert_eq!(cause("").as_deref(), Some("control-height.regular"));
        assert_eq!(
            cause("value = 1").as_deref(),
            Some("control-height.regular")
        );

        let regular = SUPPLEMENT.find("[[value]]").unwrap();
        let (regular, rest) = SUPPLEMENT[regular..]
            .split_at(SUPPLEMENT[regular + 1..].find("[[value]]").unwrap() + 1);
        let entry =
            |name: &str| format!("[[value]]\n{name}\nvalue = 1.5\npath = \"a.md\"\nline = 1\n");
        let other = entry("name = \"other\"");
        let nameless = entry("");
        assert_eq!(cause(&format!("{rest}{regular}")), None);
        for (supplement, name) in [
            (regular.to_owned(), "control-height.large"),
            (
                format!("{regular}{rest}{regular}"),
                "control-height.regular",
            ),
            (format!("{other}{regular}"), "control-height.large"),
            (format!("{other}{regular}{rest}"), "other"),
            (format!("{nameless}{regular}{rest}"), "value"),
        ] {
            assert_eq!(cause(&supplement).as_deref(), Some(name), "{supplement}");
        }
    }
}
