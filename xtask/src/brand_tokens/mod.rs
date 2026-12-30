//! Generates `src/brand.rs` from the brand snapshot (ADR-0002).
//!
//! The order of the steps and the causes of failure are those of `theme-foundation@v9`; only the
//! first cause is reported.

mod charts;
mod error;
mod panels;
mod render;
pub(crate) mod source;
mod supplement;
mod tokens;
mod values;

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _};
use std::path::Path;

use sha2::{Digest as _, Sha256};
use yaml_rust2::{Yaml, YamlLoader};

pub(crate) use error::{Error, MAX_BYTES, one_line};
use panels::{PANELS, Tones};
use render::{Toned, Value};
use tokens::{
    FILL_TOKENS, Kind, List, MEASURES, Measure, Measured, PUBLIC_LISTS, PUBLIC_MEASURES,
    PUBLIC_TOKENS, Place, Places, SCALES, Scale, TOKENS, Token, Unit,
};

const SOURCE: &str = "brand/source.toml";
const SUPPLEMENT: &str = "brand/supplement.toml";
const CHARTS: &str = "brand/charts.toml";
const YAML: &str = "brand/brand.yaml";
const JSON: &str = "brand/tokens.json";
const FONTS: [&str; 6] = [
    "brand/fonts/plus-jakarta-sans-latin-variable.woff2",
    "brand/fonts/source-sans-3-latin-variable.woff2",
    "brand/fonts/ibm-plex-mono-latin-400.woff2",
    "brand/fonts/licenses/plus-jakarta-sans-OFL.txt",
    "brand/fonts/licenses/source-sans-3-OFL.txt",
    "brand/fonts/licenses/ibm-plex-mono-OFL.txt",
];
const OUTPUT: &str = "src/brand.rs";

/// Reads the numbers of a [`tokens::Measure`] from its CSS text.
type Parse = fn(&str) -> Option<Vec<f64>>;

/// What to do with the generated text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Write it to the generated file.
    Write,
    /// Compare it with the generated file and write nothing.
    Check,
}

/// Generates the brand values of the workspace at `root`.
pub(crate) fn run(root: &Path, mode: Mode) -> Result<(), Error> {
    let source = source::read(&toml_file(root, SOURCE)?)?;

    let [yaml_hash, json_hash, font_hashes @ ..] = &source.sha256;
    let yaml = yaml(&verified(root, YAML, yaml_hash)?)?;
    let json = json(&verified(root, JSON, json_hash)?)?;
    // The theme crate embeds the fonts itself; here only their origin is checked.
    for (file, hash) in FONTS.into_iter().zip(font_hashes) {
        verified(root, file, hash)?;
    }
    let tokens = colours_and_radii(&yaml, &json, TOKENS)?;
    let measures = measured(&yaml, &json, MEASURES)?;
    let supplement = supplement::read(&toml_file(root, SUPPLEMENT)?)?;
    let charts = charts::read(&toml_file(root, CHARTS)?)?;

    let public = render::Public {
        tokens: [PUBLIC_TOKENS, FILL_TOKENS]
            .iter()
            .map(|tokens| colours_and_radii(&yaml, &json, tokens))
            .collect::<Result<Vec<_>, _>>()?
            .concat(),
        lists: PUBLIC_LISTS
            .iter()
            .map(|list| Ok((list, numbers(&yaml, &json, list)?)))
            .collect::<Result<Vec<_>, Error>>()?,
        measures: measured(&yaml, &json, PUBLIC_MEASURES)?,
        charts,
        panels: PANELS
            .iter()
            .map(|tones| panel(&yaml, &json, tones))
            .collect::<Result<_, _>>()?,
        // Last, so that a value with two sources is reported at the more specific one.
        scales: SCALES
            .iter()
            .map(|scale| Ok((scale, steps(&yaml, &json, scale)?)))
            .collect::<Result<Vec<_>, Error>>()?,
    };

    let text = render::brand_rs(&source, &tokens, &measures, &supplement, &public);
    let output = root.join(OUTPUT);
    match mode {
        Mode::Check => check(&output, &text),
        Mode::Write => write(&output, &text).map_err(|error| Error::Unwritable {
            reason: error.to_string(),
        }),
    }
}

fn colours_and_radii(
    yaml: &Yaml,
    json: &serde_json::Value,
    tokens: &[Token],
) -> Result<Vec<(&'static str, Value)>, Error> {
    tokens
        .iter()
        .map(|token| Ok((token.name, value(yaml, json, &token.places)?)))
        .collect()
}

/// The dark colours of `tones`, then the light ones.
fn panel(yaml: &Yaml, json: &serde_json::Value, tones: &'static Tones) -> Result<Toned, Error> {
    let colours = |places: &[Place]| {
        let colour = |place| agreed(yaml, json, place, "colour", values::colour);
        places.iter().map(colour).collect::<Result<Vec<_>, _>>()
    };
    Ok((tones, [colours(tones.dark)?, colours(tones.light)?]))
}

fn measured(
    yaml: &Yaml,
    json: &serde_json::Value,
    measures: &'static [Measure],
) -> Result<Vec<Measured>, Error> {
    measures
        .iter()
        .map(|measure| {
            let (kind, parse): (_, Parse) = match measure.kind {
                Kind::Shadow => ("shadow", values::shadow),
                Kind::Duration => ("duration", values::duration),
                Kind::Curve => ("curve", values::curve),
                Kind::Length => ("length", values::length),
            };
            let numbers = |place| agreed(yaml, json, place, kind, parse);
            let numbers = measure.places.iter().map(numbers);
            Ok((measure, numbers.collect::<Result<_, _>>()?))
        })
        .collect()
}

fn numbers(yaml: &Yaml, json: &serde_json::Value, list: &List) -> Result<Vec<f64>, Error> {
    let number = |place: &Place| match list.unit {
        Unit::Rim => agreed(yaml, json, place, "light edge", values::rim),
        Unit::Number => agreed_number(yaml, json, place),
    };
    list.places.iter().map(number).collect()
}

fn check(output: &Path, text: &str) -> Result<(), Error> {
    match fs::read(output) {
        Ok(current) if current == text.as_bytes() => Ok(()),
        Ok(_) => Err(Error::Stale),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(Error::Stale),
        Err(error) => Err(unreadable(OUTPUT, &error)),
    }
}

/// Replaces the file in one step, so that a failure leaves the old one unchanged.
pub(crate) fn write(output: &Path, text: &str) -> io::Result<()> {
    // A rename would also replace a file that is write-protected.
    match OpenOptions::new().write(true).open(output) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let new = output.with_extension("rs.new");
    fs::write(&new, text)
        .and_then(|()| fs::rename(&new, output))
        .inspect_err(|_| {
            // The first error is the one to report.
            fs::remove_file(&new).ok();
        })
}

fn unreadable(file: &'static str, error: &io::Error) -> Error {
    Error::Unreadable {
        file,
        reason: error.to_string(),
    }
}

/// The bytes of an input file that is not larger than the limit.
fn bytes(root: &Path, file: &'static str) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    File::open(root.join(file))
        .and_then(|input| input.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| unreadable(file, &error))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Error::TooLarge { file });
    }
    Ok(bytes)
}

fn toml_file(root: &Path, file: &'static str) -> Result<toml::Table, Error> {
    let invalid = |reason: String| Error::InvalidToml { file, reason };
    let bytes = bytes(root, file)?;
    let text = str::from_utf8(&bytes).map_err(|error| invalid(error.to_string()))?;
    text.parse()
        .map_err(|error: toml::de::Error| invalid(error.to_string()))
}

/// The bytes of a snapshot file whose SHA-256 is the recorded one.
fn verified(root: &Path, file: &'static str, recorded: &str) -> Result<Vec<u8>, Error> {
    let bytes = bytes(root, file)?;
    let actual = sha256(&bytes);
    if actual != recorded {
        return Err(Error::HashMismatch {
            file,
            actual,
            recorded: recorded.to_owned(),
        });
    }
    Ok(bytes)
}

/// The SHA-256 of `bytes` in lower-case digits.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn yaml(bytes: &[u8]) -> Result<Yaml, Error> {
    let invalid = |reason: String| Error::InvalidYaml { reason };
    let text = str::from_utf8(bytes).map_err(|error| invalid(error.to_string()))?;
    let documents = YamlLoader::load_from_str(text).map_err(|error| invalid(error.to_string()))?;
    // An empty file has no document; its values are then reported as missing.
    Ok(documents.into_iter().next().unwrap_or(Yaml::Null))
}

/// The digits of the steps of a scale, for Light, Navy Dark and Deep Dark.
fn steps(yaml: &Yaml, json: &serde_json::Value, scale: &Scale) -> Result<[Vec<String>; 3], Error> {
    let ramp = |places: &[Place; 12]| {
        let step = |place| agreed(yaml, json, place, "colour", values::colour);
        places.iter().map(step).collect::<Result<Vec<_>, _>>()
    };
    let [light, navy, deep] = &scale.places;
    Ok([ramp(light)?, ramp(navy)?, ramp(deep)?])
}

fn json(bytes: &[u8]) -> Result<serde_json::Value, Error> {
    serde_json::from_slice(bytes).map_err(|error| Error::InvalidJson {
        reason: error.to_string(),
    })
}

fn value(yaml: &Yaml, json: &serde_json::Value, places: &Places) -> Result<Value, Error> {
    match places {
        Places::Colours([light, navy, deep]) => {
            let shade = |place: &Place| {
                let digits = agreed(yaml, json, place, "colour", values::colour)?;
                Ok((place.source, digits))
            };
            Ok(Value::Colours([shade(light)?, shade(navy)?, shade(deep)?]))
        }
        Places::Radius(place) => {
            let radius = agreed(yaml, json, place, "radius", values::radius)?;
            Ok(Value::Radius(place.source, radius))
        }
    }
}

/// The value that the brand's source and its export both have at `place`.
fn agreed<T>(
    yaml: &Yaml,
    json: &serde_json::Value,
    place: &Place,
    kind: &'static str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<T, Error> {
    let invalid = |file, path| Error::InvalidToken { file, path, kind };
    let in_source = values::in_yaml(yaml, place.source);
    let (in_source, value) = in_source
        .and_then(|text| Some((text, parse(text)?)))
        .ok_or_else(|| invalid(YAML, place.source))?;
    let in_export = values::in_json(json, place.export)
        .filter(|text| parse(text).is_some())
        .ok_or_else(|| invalid(JSON, place.export))?;
    if !in_source.eq_ignore_ascii_case(in_export) {
        return Err(Error::Mismatch {
            source_path: place.source,
            value: in_source.to_owned(),
            export_path: place.export,
            export_value: in_export.to_owned(),
        });
    }
    Ok(value)
}

/// The number that the source and the export both have at `place`. The source writes a length without
/// its unit, so the two are compared as numbers.
fn agreed_number(yaml: &Yaml, json: &serde_json::Value, place: &Place) -> Result<f64, Error> {
    let invalid = |file, path| Error::InvalidToken {
        file,
        path,
        kind: "number",
    };
    let in_source =
        values::number_in_yaml(yaml, place.source).ok_or_else(|| invalid(YAML, place.source))?;
    let in_export = values::in_json(json, place.export)
        .and_then(values::number)
        .ok_or_else(|| invalid(JSON, place.export))?;
    // Both are read from decimal text, so equal numbers have equal bits.
    if in_source.to_bits() != in_export.to_bits() {
        return Err(Error::Mismatch {
            source_path: place.source,
            value: in_source.to_string(),
            export_path: place.export,
            export_value: in_export.to_string(),
        });
    }
    Ok(in_source)
}
