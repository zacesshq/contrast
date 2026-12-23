//! keeps the published JSON Schemas in step with the Rust types
use serde_json::Value;
use std::path::PathBuf;
use zacess_contrast::{Format, Group};

fn schema(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../schema")
        .join(name);
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn formats_and_groups_match() {
    let report = schema("report.schema.json");
    let formats = strings(&report["$defs"]["report"]["properties"]["format"]["enum"]);
    let ids: Vec<String> = Format::ALL.iter().map(|f| f.id().to_owned()).collect();
    assert_eq!(formats, ids);
    let groups = strings(&report["$defs"]["check"]["properties"]["group"]["enum"]);
    let names: Vec<String> = Group::ALL
        .iter()
        .map(|g| {
            serde_json::to_value(g)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(groups, names);
}

#[test]
fn every_configuration_field_is_described() {
    let config = schema("config.schema.json");
    let mut described: Vec<String> = config["properties"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|k| *k != "$schema")
        .cloned()
        .collect();
    described.sort();
    let defaults = serde_json::to_value(zacess_contrast::Rules::default()).unwrap();
    let mut fields: Vec<String> = defaults.as_object().unwrap().keys().cloned().collect();
    fields.sort();
    assert_eq!(described, fields);
}
