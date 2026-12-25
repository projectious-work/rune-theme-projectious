//! `brand/source.toml`: where the snapshot comes from.

use toml::{Table, Value};

use super::error::Error;

/// The files of the snapshot in `brand/`, in the order of the record: the brand's source and its token
/// export, then the fonts and their licences.
pub(crate) const FILES: [&str; 8] = [
    "brand.yaml",
    "tokens.json",
    "fonts/plus-jakarta-sans-latin-variable.woff2",
    "fonts/source-sans-3-latin-variable.woff2",
    "fonts/ibm-plex-mono-latin-400.woff2",
    "fonts/licenses/plus-jakarta-sans-OFL.txt",
    "fonts/licenses/source-sans-3-OFL.txt",
    "fonts/licenses/ibm-plex-mono-OFL.txt",
];

/// The source of the icons in `brand/icons/`. Its entries are read by `brand_icons` and skipped here.
pub(crate) const TABLER: &str = "tabler";

/// The checked source record.
#[derive(Debug)]
pub(crate) struct Source {
    pub(crate) tag: String,
    pub(crate) commit: String,
    /// SHA-256 of each of [`FILES`], in the same order.
    pub(crate) sha256: [String; FILES.len()],
}

/// Checks the record, key by key in the order of the specification.
pub(crate) fn read(record: &Table) -> Result<Source, Error> {
    let mut sources = tables(record, "source");
    sources.retain(|source| source.get("id").and_then(Value::as_str) != Some(TABLER));
    let mut files = tables(record, "file");
    files.retain(|file| file.get("source").and_then(Value::as_str) != Some(TABLER));

    each(&sources, "source.id", "id", |id| id == "brand")?;
    let [source] = sources.as_slice() else {
        return Err(Error::InvalidSource { key: "source.id" });
    };
    each(&sources, "source.repository", "repository", is_https_url)?;
    let tag = text(source, "source.tag", "tag", is_tag)?;
    let commit = text(source, "source.commit", "commit", |t| is_hex(t, 40))?;

    each(&files, "file.source", "source", |id| id == "brand")?;
    let Ok(files) = <[Table; FILES.len()]>::try_from(files) else {
        return Err(Error::InvalidSource { key: "file.name" });
    };
    for (file, expected) in files.iter().zip(FILES) {
        text(file, "file.name", "name", |name| name == expected)?;
    }
    each(&files, "file.path", "path", is_relative_path)?;
    each(&files, "file.sha256", "sha256", |t| is_hex(t, 64))?;
    let sha256 = files.map(|file| file["sha256"].as_str().unwrap_or_default().to_owned());

    Ok(Source {
        tag,
        commit,
        sha256,
    })
}

/// The entries of the list `name`. An entry that is no table becomes an empty one, which lacks
/// every key.
pub(crate) fn tables(record: &Table, name: &str) -> Vec<Table> {
    let entries = record.get(name).and_then(Value::as_array);
    entries
        .into_iter()
        .flatten()
        .map(|entry| entry.as_table().cloned().unwrap_or_default())
        .collect()
}

/// Requires at least one entry, and in each a text at `member` that `valid` accepts.
fn each(
    entries: &[Table],
    key: &'static str,
    member: &str,
    valid: impl Fn(&str) -> bool,
) -> Result<(), Error> {
    if entries.is_empty() {
        return Err(Error::InvalidSource { key });
    }
    entries
        .iter()
        .try_for_each(|entry| text(entry, key, member, &valid).map(drop))
}

fn text(
    entry: &Table,
    key: &'static str,
    member: &str,
    valid: impl Fn(&str) -> bool,
) -> Result<String, Error> {
    entry
        .get(member)
        .and_then(Value::as_str)
        .filter(|text| valid(text))
        .map(str::to_owned)
        .ok_or(Error::InvalidSource { key })
}

pub(crate) fn is_https_url(text: &str) -> bool {
    text.strip_prefix("https://").is_some_and(|rest| {
        !rest.is_empty() && !rest.starts_with('/') && rest.chars().all(|c| c.is_ascii_graphic())
    })
}

pub(crate) fn is_tag(text: &str) -> bool {
    text.strip_prefix('v').is_some_and(|version| {
        let parts: Vec<_> = version.split('.').collect();
        parts.len() == 3
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
    })
}

pub(crate) fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `text` names a file inside a repository, on every system.
pub(crate) fn is_relative_path(text: &str) -> bool {
    !text.contains(['\\', ':'])
        && !text.contains(char::is_control)
        && text.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = include_str!("../../../brand/source.toml");

    fn cause(record: &str) -> Option<&'static str> {
        match read(&record.parse().unwrap()) {
            Ok(_) => None,
            Err(Error::InvalidSource { key }) => Some(key),
            Err(other) => panic!("unexpected cause: {other}"),
        }
    }

    #[test]
    fn the_committed_record_is_valid() {
        let source = read(&RECORD.parse().unwrap()).unwrap();
        assert_eq!(source.tag, "v3.0.2");
        assert_eq!(source.commit, "b8b6b4eb4f91df25b9c2d5231f4edce4cea1ddd6");
        assert!(source.sha256[0].starts_with("aef7a42d"));
        assert!(source.sha256[1].starts_with("6938a2f5"));
    }

    #[test]
    fn each_key_is_checked_for_its_format() {
        for (valid, invalid, key) in [
            ("id = \"brand\"", "id = \"other\"", "source.id"),
            (
                "https://github.com",
                "http://github.com",
                "source.repository",
            ),
            ("v3.0.2", "3.0.2", "source.tag"),
            ("v3.0.2", "v3.0", "source.tag"),
            ("v3.0.2", "v3.0.2-rc1", "source.tag"),
            ("\"b8b6b4", "\"B8b6b4", "source.commit"),
            ("\"b8b6b4", "\"", "source.commit"),
            ("source = \"brand\"", "source = \"other\"", "file.source"),
            ("\"brand.yaml\"", "\"other.yaml\"", "file.name"),
            ("\"tokens.json\"", "\"brand.yaml\"", "file.name"),
            ("\"src/data/", "\"/src/data/", "file.path"),
            ("\"src/data/", "\"src/../data/", "file.path"),
            ("\"6938a2", "\"6938A2", "file.sha256"),
            ("\"fonts/ibm", "\"fonts/IBM", "file.name"),
        ] {
            assert_eq!(
                cause(&RECORD.replacen(valid, invalid, 1)),
                Some(key),
                "{invalid}"
            );
        }
    }

    #[test]
    fn missing_and_additional_entries_are_reported() {
        assert_eq!(cause(""), Some("source.id"));
        let (source, files) = RECORD.split_once("[[file]]").unwrap();
        assert_eq!(cause(source), Some("file.source"));
        assert_eq!(
            cause(&format!("{source}{source}[[file]]{files}")),
            Some("source.id")
        );
        let first_file = files.split_once("[[file]]").unwrap().0;
        assert_eq!(
            cause(&format!("{source}[[file]]{first_file}")),
            Some("file.name")
        );
        assert_eq!(
            cause(&format!("{RECORD}[[file]]{first_file}")),
            Some("file.name")
        );
    }

    #[test]
    fn the_first_invalid_key_in_the_order_of_the_specification_is_reported() {
        let record = RECORD
            .replacen("\"src/data/", "\"/src/data/", 1)
            .replacen("\"6938a2", "\"", 1)
            .replacen("\"tokens.json\"", "\"x\"", 1);
        assert_eq!(cause(&record), Some("file.name"));
    }
}
