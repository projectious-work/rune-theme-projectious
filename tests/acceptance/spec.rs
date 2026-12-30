//! Reads the contract of `theme-foundation@v9`.

#[path = "../common/base_components.rs"]
pub mod base_components;
#[path = "../common/calm_look.rs"]
pub mod calm_look;

use std::fs;
use std::path::Path;

use toml::{Table, Value};

pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn read(path: &str) -> String {
    fs::read_to_string(repository().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn table(path: &str) -> Table {
    toml::from_str(&read(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// A file of `theme-foundation` with the changes that `base-components@v1` and `calm-look@v1` make to
/// it (TFN-034).
pub fn foundation(file: &str) -> Table {
    let mut contract = table(&format!("docs/specs/theme-foundation/v9/{file}"));
    base_components::apply(file, &mut contract, table);
    calm_look::apply(file, &mut contract, table);
    contract
}

pub fn interfaces() -> Table {
    foundation("interfaces.toml")
}

pub fn text(value: &Value) -> &str {
    value.as_str().expect("a text")
}

pub fn list(value: &Value) -> &[Value] {
    value.as_array().expect("a list")
}

pub fn texts(value: &Value) -> Vec<String> {
    list(value)
        .iter()
        .map(|item| text(item).to_owned())
        .collect()
}
