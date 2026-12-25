//! `brand/charts.toml`: the colours of charts, which no brand release has yet (`chart-colours@v2`).

use toml::{Table, Value};

use super::error::Error;

/// Number of series colours in each appearance.
pub(crate) const SERIES: usize = 5;
const APPEARANCES: [&str; 3] = ["light", "navy", "deep"];
const NAMES: [&str; 3] = ["series", "gain", "loss"];

/// The colours of one appearance, as six lower-case digits.
#[derive(Debug, Default)]
pub(crate) struct Chart {
    pub(crate) series: [String; SERIES],
    pub(crate) gain: String,
    pub(crate) loss: String,
}

/// The checked colours for Light, Navy Dark and Deep Dark.
pub(crate) type Charts = [Chart; APPEARANCES.len()];

/// Checks the colours in the order of the appearances and of [`NAMES`], then reports other entries.
pub(crate) fn read(file: &Table) -> Result<Charts, Error> {
    let mut charts = Charts::default();
    for (appearance, chart) in APPEARANCES.into_iter().zip(&mut charts) {
        let member = |name| file.get(appearance)?.get(name);
        let one = |name| {
            member(name)
                .and_then(colour)
                .ok_or_else(|| invalid(format!("{appearance}.{name}")))
        };
        let series: Option<Vec<String>> = member("series")
            .and_then(Value::as_array)
            .and_then(|list| list.iter().map(colour).collect());
        chart.series = series
            .and_then(|list| list.try_into().ok())
            .ok_or_else(|| invalid(format!("{appearance}.series")))?;
        chart.gain = one("gain")?;
        chart.loss = one("loss")?;
    }
    for (key, table) in file {
        if !APPEARANCES.contains(&key.as_str()) {
            return Err(invalid(key.clone()));
        }
        let mut names = table.as_table().into_iter().flat_map(Table::keys);
        if let Some(name) = names.find(|name| !NAMES.contains(&name.as_str())) {
            return Err(invalid(format!("{key}.{name}")));
        }
    }
    Ok(charts)
}

fn invalid(name: String) -> Error {
    Error::InvalidCharts { name }
}

/// The digits of `#` and six lower-case hexadecimal digits.
fn colour(value: &Value) -> Option<String> {
    let digits = value.as_str()?.strip_prefix('#')?;
    let valid = |b| matches!(b, b'0'..=b'9' | b'a'..=b'f');
    (digits.len() == 6 && digits.bytes().all(valid)).then(|| digits.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHARTS: &str = include_str!("../../../brand/charts.toml");

    fn cause(charts: &str) -> Option<String> {
        match read(&charts.parse().unwrap()) {
            Ok(_) => None,
            Err(Error::InvalidCharts { name }) => Some(name),
            Err(other) => panic!("unexpected cause: {other}"),
        }
    }

    #[test]
    fn the_committed_colours_are_valid() {
        let [light, _, deep] = read(&CHARTS.parse().unwrap()).unwrap();
        assert_eq!(light.series[0], "2664c2");
        assert_eq!(deep.loss, "ee3774");
    }

    #[test]
    fn a_missing_invalid_or_unknown_entry_is_named() {
        for (valid, wrong, name) in [
            ("[light]", "[day]", "light.series"),
            ("\"#2664c2\", ", "", "light.series"),
            ("\"#2664c2\"", "\"#2664C2\"", "light.series"),
            ("\"#2664c2\"", "\"#2664c2\", \"#2664c2\"", "light.series"),
            ("gain = \"#6cc090\"", "", "navy.gain"),
            ("loss = \"#ee3774\"", "loss = \"ee3774\"", "navy.loss"),
            ("[deep]", "profit = 1\n[deep]", "navy.profit"),
            ("[deep]", "[dusk]\n[deep]", "dusk"),
        ] {
            assert!(CHARTS.contains(valid), "{valid}");
            let changed = CHARTS.replacen(valid, wrong, 1);
            assert_eq!(cause(&changed).as_deref(), Some(name), "{wrong}");
        }
    }
}
