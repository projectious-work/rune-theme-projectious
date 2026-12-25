//! The causes for which the generator stops, with the messages of `theme-foundation@v3`
//! and `chart-colours@v2`.

/// Largest input file that the generator parses, in bytes.
pub(crate) const MAX_BYTES: u64 = 1_048_576;

/// Why the generator stopped. `Display` is the message without its `error: ` prefix.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("src/brand.rs: not up to date; fix: run cargo run -p xtask -- brand-tokens")]
    Stale,
    #[error("{file}: cannot be read: {}", one_line(.reason))]
    Unreadable { file: &'static str, reason: String },
    #[error("{file}: not valid TOML: {}", one_line(.reason))]
    InvalidToml { file: &'static str, reason: String },
    #[error("brand/source.toml: {key} is missing or invalid")]
    InvalidSource { key: &'static str },
    #[error("{file}: larger than {MAX_BYTES} bytes")]
    TooLarge { file: &'static str },
    #[error("{file}: SHA-256 is {actual}, but brand/source.toml has {recorded}")]
    HashMismatch {
        file: &'static str,
        actual: String,
        recorded: String,
    },
    #[error("brand/tokens.json: not valid JSON: {}", one_line(.reason))]
    InvalidJson { reason: String },
    #[error("brand/brand.yaml: not valid YAML: {}", one_line(.reason))]
    InvalidYaml { reason: String },
    #[error(
        "brand/brand.yaml: {source_path} is {value}, but brand/tokens.json has {export_value} at {export_path}"
    )]
    Mismatch {
        source_path: &'static str,
        value: String,
        export_path: &'static str,
        export_value: String,
    },
    #[error("{file}: {path} is missing or not a valid {kind}")]
    InvalidToken {
        file: &'static str,
        path: &'static str,
        kind: &'static str,
    },
    #[error("brand/supplement.toml: {} is missing or invalid", one_line(.name))]
    InvalidSupplement { name: String },
    #[error("brand/charts.toml: {} is missing or invalid", one_line(.name))]
    InvalidCharts { name: String },
    #[error("src/brand.rs: cannot be written: {}", one_line(.reason))]
    Unwritable { reason: String },
    #[error("usage: xtask brand-tokens [--check]")]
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

/// Parser messages can span lines and quote the input; the generator prints one line.
pub(crate) fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_one_line_whatever_the_reason_contains() {
        let error = Error::InvalidYaml {
            reason: "first\nsecond\r\n\tthird\u{1b}[31m".into(),
        };
        assert_eq!(
            error.to_string(),
            "brand/brand.yaml: not valid YAML: first second third [31m"
        );
    }

    #[test]
    fn only_wrong_usage_has_status_2() {
        assert_eq!(Error::Usage.status(), 2);
        assert_eq!(Error::Stale.status(), 1);
    }
}
