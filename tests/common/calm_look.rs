//! What `calm-look@v1` changes in the files of `theme-foundation`, which allows it (TFN-034).

use toml::{Table, Value};

use super::base_components::{added, list, same_fields};

const FOLDER: &str = "docs/specs/calm-look/v1";

/// The path of a file of `calm-look@v1`.
pub fn path(file: &str) -> String {
    format!("{FOLDER}/{file}")
}

/// Applies the changes to `file` of `theme-foundation`. `read` reads a file of the repository.
pub fn apply(file: &str, table: &mut Table, read: impl Fn(&str) -> Table) {
    let own = |file: &str| read(&path(file));
    match file {
        "fixtures/brand-values.toml" => {
            let added = added(&own(file), "brand", &["constant", "replaces"]);
            let replaced = |field: &Value| {
                let mut fields = added.iter().map(|entry| &entry["fields"]);
                fields.any(|fields| fields.as_array().expect("a list").contains(field))
            };
            let brand = list(table, "brand");
            for entry in brand.iter_mut() {
                let old = entry["fields"].as_array_mut().expect("a list");
                old.retain(|field| !replaced(field));
            }
            brand.extend(added);
        }
        "fixtures/contrast.toml" => {
            let pairs = added(&own(file), "pair", &["replaces"]);
            let old = list(table, "pair");
            old.retain(|entry| !pairs.iter().any(|other| same_fields(entry, other)));
            old.extend(pairs);
        }
        "interfaces.toml" => {
            list(table, "item").extend(added(&own(file), "item", &[]));
            let deviations = added(&own(file), "deviation", &["effect", "requirements"]);
            let coverage = table["coverage"].as_table_mut().expect("a table");
            list(coverage, "deviations").extend(deviations);
        }
        _ => {}
    }
}
