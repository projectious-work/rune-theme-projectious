//! `brand/supplement.toml`: brand values that the release states only in prose.

use toml::{Table, Value};

use super::error::Error;
use super::source::is_relative_path;
use super::values::in_range;

/// The names the supplement must have, in the order in which they are checked.
const NAMES: [&str; 2] = ["focus-ring.width", "focus-ring.offset"];
const KEYS: [&str; 4] = ["name", "value", "path", "line"];

/// The checked supplement, in Rune units.
#[derive(Debug, PartialEq)]
pub(crate) struct Supplement {
    pub(crate) focus_ring_width: f64,
    pub(crate) focus_ring_offset: f64,
}

/// Checks the known names first, then reports entries with another name or without one.
pub(crate) fn read(supplement: &Table) -> Result<Supplement, Error> {
    let entries: &[Value] = supplement
        .get("value")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);
    let name = |entry: &Value| Some(entry.get("name")?.as_str()?.to_owned());

    let [focus_ring_width, focus_ring_offset] = NAMES.map(|wanted| {
        let mut matching = entries
            .iter()
            .filter(|entry| name(entry).as_deref() == Some(wanted));
        match (matching.next().and_then(value), matching.next()) {
            (Some(value), None) => Ok(value),
            _ => Err(invalid(wanted)),
        }
    });
    let supplement = Supplement {
        focus_ring_width: focus_ring_width?,
        focus_ring_offset: focus_ring_offset?,
    };

    for entry in entries {
        match name(entry) {
            Some(known) if NAMES.contains(&known.as_str()) => {}
            Some(unknown) => return Err(invalid(&unknown)),
            None => return Err(invalid("value")),
        }
    }
    Ok(supplement)
}

fn invalid(name: &str) -> Error {
    Error::InvalidSupplement { name: name.into() }
}

/// The number of an entry whose other members are valid too.
fn value(entry: &Value) -> Option<f64> {
    let entry = entry.as_table()?;
    let known = entry.keys().all(|key| KEYS.contains(&key.as_str()));
    let path = entry.get("path")?.as_str().is_some_and(is_relative_path);
    let line = entry
        .get("line")?
        .as_integer()
        .is_some_and(|line| line >= 1);
    let number = match entry.get("value")? {
        Value::Integer(number) => i32::try_from(*number).ok().map(f64::from),
        Value::Float(number) => Some(*number),
        _ => None,
    };
    number.filter(|number| known && path && line && in_range(*number))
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
    fn the_committed_supplement_holds_both_values() {
        let expected = Supplement {
            focus_ring_width: 2.0,
            focus_ring_offset: 2.0,
        };
        assert_eq!(read(&SUPPLEMENT.parse().unwrap()).unwrap(), expected);
    }

    #[test]
    fn a_member_with_a_wrong_format_names_its_entry() {
        for (valid, invalid) in [
            ("value = 2", "value = -1"),
            ("value = 2", "value = 10000"),
            ("value = 2", "value = nan"),
            ("value = 2", "value = \"2\""),
            ("value = 2", ""),
            ("path = \"src/", "path = \"../src/"),
            ("path = \"src/", "path = \"/src/"),
            ("line = 126", "line = 0"),
            ("line = 126", "line = 1.5"),
            ("line = 126", ""),
            ("line = 126", "line = 126\nnote = \"x\""),
        ] {
            let changed = SUPPLEMENT.replacen(valid, invalid, 1);
            assert_eq!(
                cause(&changed).as_deref(),
                Some("focus-ring.width"),
                "{invalid}"
            );
        }
    }

    #[test]
    fn missing_repeated_unknown_and_nameless_entries_are_reported() {
        assert_eq!(cause("").as_deref(), Some("focus-ring.width"));
        assert_eq!(cause("value = 1").as_deref(), Some("focus-ring.width"));

        let entry =
            |name: &str| format!("[[value]]\n{name}\nvalue = 1.5\npath = \"a.md\"\nline = 1\n");
        let width = entry("name = \"focus-ring.width\"");
        let offset = entry("name = \"focus-ring.offset\"");
        let other = entry("name = \"other\"");
        let nameless = entry("");
        assert_eq!(cause(&format!("{offset}{width}")), None);
        for (supplement, name) in [
            (width.clone(), "focus-ring.offset"),
            (format!("{width}{offset}{width}"), "focus-ring.width"),
            (format!("{other}{width}"), "focus-ring.offset"),
            (format!("{other}{width}{offset}"), "other"),
            (format!("{nameless}{width}{offset}"), "value"),
        ] {
            assert_eq!(cause(&supplement).as_deref(), Some(name), "{supplement}");
        }
    }
}
