//! What `base-components@v1` changes in the files of `theme-foundation`, which allows it (TFN-034).

use toml::{Table, Value};

const FOLDER: &str = "docs/specs/base-components/v1";

/// The path of a file of `base-components@v1`.
pub fn path(file: &str) -> String {
    format!("{FOLDER}/{file}")
}

pub(super) fn list<'a>(table: &'a mut Table, name: &str) -> &'a mut Vec<Value> {
    let list = table.get_mut(name).and_then(Value::as_array_mut);
    list.unwrap_or_else(|| panic!("no list {name}"))
}

/// The entries of one list of `own`, each without the keys that only this specification has.
pub(super) fn added(own: &Table, name: &str, left_out: &[&str]) -> Vec<Value> {
    let entries = own[name].as_array().expect("a list").iter();
    entries
        .map(|entry| {
            let mut entry = entry.as_table().expect("a table").clone();
            entry.retain(|key, _| !left_out.contains(&key));
            Value::Table(entry)
        })
        .collect()
}

/// Whether two entries of the contrast lists are about the same two fields.
pub(super) fn same_fields(a: &Value, b: &Value) -> bool {
    let fields = |entry: &Value| {
        let field = |keys: [&str; 2]| keys.iter().find_map(|key| entry.get(key).cloned());
        [
            field(["foreground", "target"]),
            field(["background", "against"]),
        ]
    };
    fields(a) == fields(b)
}

/// Applies the changes to `file` of `theme-foundation`. `read` reads a file of the repository.
pub fn apply(file: &str, table: &mut Table, read: impl Fn(&str) -> Table) {
    let own = |file: &str| read(&path(file));
    match file {
        "fixtures/brand-values.toml" => {
            let added = added(&own(file), "brand", &["constant", "replaces"]);
            let fields: Vec<Value> = added
                .iter()
                .flat_map(|entry| entry["fields"].as_array().expect("a list").clone())
                .collect();
            let brand = list(table, "brand");
            for entry in brand.iter_mut() {
                let old = entry["fields"].as_array_mut().expect("a list");
                old.retain(|field| !fields.contains(field));
            }
            brand.extend(added);
        }
        "fixtures/contrast.toml" => {
            let own = own(file);
            let pairs = added(&own, "pair", &["replaces"]);
            let deviations = added(&own, "deviation", &["reason"]);
            let changed: Vec<&Value> = pairs.iter().chain(&deviations).collect();
            for name in ["pair", "deviation"] {
                list(table, name)
                    .retain(|entry| !changed.iter().any(|other| same_fields(entry, other)));
            }
            list(table, "pair").extend(pairs.clone());
            list(table, "deviation").extend(deviations.clone());
        }
        "interfaces.toml" => {
            let items = added(&own(file), "item", &["cargo_feature"]);
            list(table, "item").extend(items);
            let deviations = added(&own(file), "deviation", &["requirements"]);
            let coverage = table["coverage"].as_table_mut().expect("a table");
            let old = list(coverage, "deviations");
            old.retain(|entry| entry["target"].as_str() != Some("code and terminal panels"));
            // The entry with a contrast ratio is in the fixture.
            let is_contrast = |entry: &&Value| entry.get("against").is_some();
            old.extend(deviations.iter().filter(|e| !is_contrast(e)).cloned());
            let reasons = coverage["contrast_reasons"].as_table_mut();
            let reasons = reasons.expect("a table");
            for entry in own("fixtures/contrast.toml")["deviation"]
                .as_array()
                .expect("a list")
            {
                let target = entry["target"].as_str().expect("a text").to_owned();
                reasons.insert(target, entry["reason"].clone());
            }
            let combination = table["compatibility"]["combination"][0].as_table_mut();
            let features = own(file)["compatibility"]["features"].clone();
            combination
                .expect("a table")
                .insert("features".to_owned(), features);
        }
        _ => {}
    }
}
