//! The Tabler entries of `brand/source.toml`.

use toml::{Table, Value};

use super::{Error, Style, invalid};
use crate::brand_tokens::source::{TABLER, is_hex, is_https_url, is_tag, tables};

/// The record, relative to `brand/`.
pub(super) const FILE: &str = "source.toml";
/// Tabler's licence, relative to `brand/`.
pub(super) const LICENCE: &str = "icons/LICENSE";

/// The checked entries.
#[derive(Debug)]
pub(super) struct Source {
    pub(super) tag: String,
    pub(super) commit: String,
    pub(super) licence_sha256: String,
    /// Outline icons before filled ones, each sorted by name.
    pub(super) icons: Vec<Entry>,
}

/// The record of one icon.
#[derive(Debug)]
pub(super) struct Entry {
    pub(super) style: Style,
    pub(super) name: String,
    pub(super) sha256: String,
}

impl Entry {
    /// The copy, relative to `brand/`; also the path in the Tabler repository.
    pub(super) fn file(&self) -> String {
        let folder = match self.style {
            Style::Outline => "outline",
            Style::Filled => "filled",
        };
        format!("icons/{folder}/{}.svg", self.name)
    }

    /// Outline before filled, then by name.
    fn order(&self) -> (bool, &str) {
        (self.style == Style::Filled, &self.name)
    }
}

pub(super) fn read(bytes: &[u8]) -> Result<Source, Error> {
    let record: Table = str::from_utf8(bytes)
        .map_err(|error| wrong(error.to_string()))?
        .parse()
        .map_err(|error: toml::de::Error| wrong(format!("not valid TOML: {error}")))?;

    let sources = tables(&record, "source");
    let mut sources = sources.iter().filter(|s| member(s, "id") == Some(TABLER));
    let (Some(source), None) = (sources.next(), sources.next()) else {
        return Err(wrong("needs one source tabler"));
    };
    text(source, "repository", is_https_url)?;
    let tag = text(source, "tag", is_tag)?;
    let commit = text(source, "commit", |t| is_hex(t, 40))?;

    let files = tables(&record, "file");
    let mut files = files.iter().filter(|f| member(f, "source") == Some(TABLER));
    let licence = files
        .next()
        .filter(|file| {
            member(file, "name") == Some(LICENCE) && member(file, "path") == Some("LICENSE")
        })
        .ok_or_else(|| wrong("the first file of tabler is not icons/LICENSE"))?;
    let icons = files.map(entry).collect::<Result<Vec<_>, Error>>()?;
    if let Some(pair) = icons.windows(2).find(|p| p[0].order() >= p[1].order()) {
        return Err(wrong(format!("{} is not in order", pair[1].file())));
    }
    Ok(Source {
        tag,
        commit,
        licence_sha256: hash(licence)?,
        icons,
    })
}

fn entry(file: &Table) -> Result<Entry, Error> {
    let path = member(file, "name").unwrap_or_default();
    let styles = [
        ("icons/outline/", Style::Outline),
        ("icons/filled/", Style::Filled),
    ];
    let found = styles.into_iter().find_map(|(folder, style)| {
        let name = path.strip_prefix(folder)?.strip_suffix(".svg")?;
        is_name(name).then(|| (style, name.to_owned()))
    });
    match found {
        Some((style, name)) if member(file, "path") == Some(path) => Ok(Entry {
            style,
            name,
            sha256: hash(file)?,
        }),
        _ => Err(wrong(format!("the entry `{path}` is no icon of tabler"))),
    }
}

/// Whether `name` can become a Rust name: words of lower-case letters and digits with `-` between.
fn is_name(name: &str) -> bool {
    let word = |word: &str| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    };
    name.starts_with(|c: char| c.is_ascii_lowercase()) && name.split('-').all(word)
}

fn hash(file: &Table) -> Result<String, Error> {
    text(file, "sha256", |t| is_hex(t, 64))
}

fn member<'a>(entry: &'a Table, key: &str) -> Option<&'a str> {
    entry.get(key).and_then(Value::as_str)
}

fn text(entry: &Table, key: &str, valid: impl Fn(&str) -> bool) -> Result<String, Error> {
    member(entry, key)
        .filter(|text| valid(text))
        .map(str::to_owned)
        .ok_or_else(|| wrong(format!("{key} of tabler is missing or invalid")))
}

fn wrong(reason: impl std::fmt::Display) -> Error {
    invalid(FILE, reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = include_str!("../../../brand/source.toml");

    fn reason(record: &str) -> String {
        read(record.as_bytes()).unwrap_err().to_string()
    }

    #[test]
    fn the_committed_record_is_valid() {
        let source = read(RECORD.as_bytes()).unwrap();
        assert_eq!(source.tag, "v3.62.0");
        assert_eq!(source.icons.len(), 138);
        assert_eq!(source.icons[0].file(), "icons/outline/accessible.svg");
    }

    #[test]
    fn each_wrong_member_is_named() {
        for (valid, wrong, expected) in [
            (
                "id = \"tabler\"",
                "id = \"other\"",
                "needs one source tabler",
            ),
            ("v3.62.0", "3.62.0", "tag of tabler is missing or invalid"),
            (
                "169bd1f5",
                "169BD1F5",
                "commit of tabler is missing or invalid",
            ),
            (
                "https://github.com/tabler",
                "http://github.com/tabler",
                "repository of tabler is missing or invalid",
            ),
            (
                "name = \"icons/LICENSE\"",
                "name = \"icons/COPYING\"",
                "the first file of tabler is not icons/LICENSE",
            ),
            (
                "name = \"icons/outline/bell.svg\"",
                "name = \"icons/outline/../bell.svg\"",
                "the entry `icons/outline/../bell.svg` is no icon of tabler",
            ),
            (
                "path = \"icons/outline/bell.svg\"",
                "path = \"icons/outline/ball.svg\"",
                "the entry `icons/outline/bell.svg` is no icon of tabler",
            ),
        ] {
            let record = RECORD.replacen(valid, wrong, 1);
            assert_eq!(reason(&record), format!("brand/source.toml: {expected}"));
        }
        let twice = RECORD.replace("outline/bell.svg", "outline/article.svg");
        assert_eq!(
            reason(&twice),
            "brand/source.toml: icons/outline/article.svg is not in order"
        );
        assert!(reason("a = ").starts_with("brand/source.toml: not valid TOML: "));
    }
}
