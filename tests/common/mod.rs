//! Access to the JSON schemas and examples published by AMWA.

use jsonschema::{Registry, Resource as SchemaResource};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fmt::Debug, fs, path::PathBuf};

/// The schemas and examples of a version of a specification, e.g. `is-04/v1.3`.
pub struct Spec(pub &'static str);

impl Spec {
    fn dir(&self, name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(self.0)
            .join(name)
    }

    /// The names of some files contain the version of the API, e.g. `nodeapi-v1.0-self-get-200` or
    /// `v1.0-base-get-200`.
    fn strip_version(&self, name: &str) -> String {
        let version = self.0.split('/').next_back().unwrap();
        let name = name.replace(&format!("-{version}-"), "-");
        match name.strip_prefix(&format!("{version}-")) {
            Some(name) => name.to_owned(),
            None => name,
        }
    }

    /// The contents of all files in a directory and its subdirectories by name without extension.
    fn files(&self, dir: &str) -> Vec<(String, Value)> {
        let mut files = Vec::new();
        let mut dirs = vec![self.dir(dir)];
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let name = path.file_stem().unwrap().to_str().unwrap();
                let contents = fs::read_to_string(&path).unwrap();
                files.push((name.to_owned(), serde_json::from_str(&contents).unwrap()));
            }
        }
        files
    }

    pub fn example_names(&self) -> BTreeSet<String> {
        self.files("examples")
            .into_iter()
            .map(|(name, _)| self.strip_version(&name))
            .collect()
    }

    #[track_caller]
    pub fn example(&self, name: &str) -> Value {
        self.files("examples")
            .into_iter()
            .find(|(n, _)| self.strip_version(n) == name)
            .unwrap_or_else(|| panic!("no such example: {name}"))
            .1
    }

    /// The contents of a schema.
    #[allow(dead_code)] // not used by all tests
    pub fn schema(&self, name: &str) -> Value {
        self.files("schemas")
            .into_iter()
            .find(|(n, _)| self.strip_version(n) == name)
            .unwrap_or_else(|| panic!("no such schema: {name}"))
            .1
    }

    /// Checks whether a value conforms to a schema.
    pub fn validate(&self, schema: &str, value: &Value) -> Result<(), String> {
        let mut registry = Registry::new();
        let mut uri = None;
        for (name, contents) in self.files("schemas") {
            let file_uri = format!("http://schemas/{name}.json");
            if self.strip_version(&name) == schema {
                uri = Some(file_uri.clone());
            }
            registry = registry
                .add(file_uri, SchemaResource::from_contents(contents))
                .unwrap();
        }
        let registry = registry.prepare().unwrap();
        let validator = jsonschema::options()
            .with_registry(&registry)
            .build(&json!({ "$ref": uri.expect("no such schema") }))
            .unwrap();
        let errors: Vec<_> = validator
            .iter_errors(value)
            .map(|e| e.to_string())
            .collect();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(format!("{schema}: {errors:#?}\n{value:#}"))
        }
    }

    /// Verifies that a value survives a round trip and that the output conforms to the schema.
    #[track_caller]
    pub fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(
        &self,
        schema: &str,
        input: Value,
    ) -> T {
        let (parsed, output) = round_trip_unchecked(input);
        self.validate(schema, &output).unwrap();
        parsed
    }
}

/// Verifies that a value survives a round trip without validating it against a schema.
#[track_caller]
pub fn round_trip_unchecked<T: Serialize + DeserializeOwned + PartialEq + Debug>(
    mut input: Value,
) -> (T, Value) {
    // via string, since that is what users do and duplicate keys would go unnoticed otherwise
    let parsed: T = serde_json::from_str(&input.to_string()).unwrap();
    let output = serde_json::to_string(&parsed).unwrap();
    assert_no_duplicate_keys(&output);
    let output: Value = serde_json::from_str(&output).unwrap();
    normalize(&mut input);
    assert_eq!(input, output);
    (parsed, output)
}

/// Adds the default denominator to all rational numbers, since it is always serialized.
fn normalize(value: &mut Value) {
    match value {
        Value::Array(values) => values.iter_mut().for_each(normalize),
        Value::Object(map) => {
            if map.contains_key("numerator") {
                map.entry("denominator").or_insert(json!(1));
            }
            map.values_mut().for_each(normalize);
        }
        _ => {}
    }
}

/// `Value` silently drops duplicate keys, so compare the length of the compact representations.
#[track_caller]
fn assert_no_duplicate_keys(json: &str) {
    let value: Value = serde_json::from_str(json).unwrap();
    assert_eq!(
        json.len(),
        value.to_string().len(),
        "duplicate keys: {json}"
    );
}

/// For comparing lists whose order is not significant.
pub fn string_set(value: Value) -> BTreeSet<String> {
    serde_json::from_value(value).unwrap()
}
