use jsonschema::{Registry, Resource as SchemaResource};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fmt::Debug, fs, path::PathBuf};

/// The schemas and examples of a version of the specification.
pub struct Spec(pub &'static str);

impl Spec {
    fn dir(&self, name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data/is-04")
            .join(self.0)
            .join(name)
    }

    /// The names of some files contain the version of the API, e.g. `nodeapi-v1.0-self-get-200`.
    fn strip_version(&self, name: &str) -> String {
        name.replace(&format!("-{}-", self.0), "-")
    }

    /// The contents of all files in a directory by name, without version and extension.
    fn files(&self, dir: &str) -> Vec<(String, Value)> {
        fs::read_dir(self.dir(dir))
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                let name = path.file_stem().unwrap().to_str().unwrap();
                let contents = fs::read_to_string(&path).unwrap();
                (
                    self.strip_version(name),
                    serde_json::from_str(&contents).unwrap(),
                )
            })
            .collect()
    }

    pub fn example_names(&self) -> BTreeSet<String> {
        self.files("examples")
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    #[track_caller]
    pub fn example(&self, name: &str) -> Value {
        self.files("examples")
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("no such example: {name}"))
            .1
    }

    /// Checks whether a value conforms to a schema.
    pub fn validate(&self, schema: &str, value: &Value) -> Result<(), String> {
        let mut registry = Registry::new();
        for (name, contents) in self.files("schemas") {
            registry = registry
                .add(
                    format!("http://schemas/{name}.json"),
                    SchemaResource::from_contents(contents),
                )
                .unwrap();
        }
        let registry = registry.prepare().unwrap();
        let validator = jsonschema::options()
            .with_registry(&registry)
            .build(&json!({ "$ref": format!("http://schemas/{schema}.json") }))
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

pub fn merge(mut a: Value, b: Value) -> Value {
    a.as_object_mut()
        .unwrap()
        .extend(b.as_object().unwrap().clone());
    a
}

/// For comparing lists whose order is not significant.
pub fn string_set(value: Value) -> BTreeSet<String> {
    serde_json::from_value(value).unwrap()
}

/// An example of each type of resource, along with its schema.
pub const RESOURCES: [(&str, &str); 6] = [
    ("node", "nodeapi-self-get-200"),
    ("device", "nodeapi-deviceid-get-200"),
    ("source", "nodeapi-sourceid-get-200"),
    ("flow", "nodeapi-flowid-get-200"),
    ("sender", "nodeapi-senderid-get-200"),
    ("receiver", "nodeapi-receiverid-get-200"),
];

/// Defines the tests which apply to all versions. The types are those in scope at the call site.
macro_rules! common_tests {
    ($spec:expr, nonconforming_examples: $nonconforming:expr) => {
        #[test]
        fn all_examples() {
            let mut tested = std::collections::BTreeSet::<String>::new();
            let mut test = |name: &str, test: fn(Value)| {
                test($spec.example(name));
                tested.insert(name.into());
            };
            test("nodeapi-self-get-200", |json| {
                $spec.round_trip::<Node>("node", json);
            });
            test("nodeapi-deviceid-get-200", |json| {
                $spec.round_trip::<Device>("device", json);
            });
            test("nodeapi-devices-get-200", |json| {
                $spec.round_trip::<Vec<Device>>("devices", json);
            });
            test("nodeapi-sourceid-get-200", |json| {
                $spec.round_trip::<Source>("source", json);
            });
            test("nodeapi-sources-get-200", |json| {
                $spec.round_trip::<Vec<Source>>("sources", json);
            });
            test("nodeapi-flowid-get-200", |json| {
                $spec.round_trip::<Flow>("flow", json);
            });
            test("nodeapi-flows-get-200", |json| {
                $spec.round_trip::<Vec<Flow>>("flows", json);
            });
            test("nodeapi-senderid-get-200", |json| {
                $spec.round_trip::<Sender>("sender", json);
            });
            test("nodeapi-senders-get-200", |json| {
                $spec.round_trip::<Vec<Sender>>("senders", json);
            });
            test("nodeapi-receiverid-get-200", |json| {
                $spec.round_trip::<Receiver>("receiver", json);
            });
            test("nodeapi-receivers-get-200", |json| {
                $spec.round_trip::<Vec<Receiver>>("receivers", json);
            });
            test("queryapi-nodeid-get-200", |json| {
                $spec.round_trip::<Node>("node", json);
            });
            test("queryapi-nodes-get-200", |json| {
                $spec.round_trip::<Vec<Node>>("nodes", json);
            });
            test("queryapi-deviceid-get-200", |json| {
                $spec.round_trip::<Device>("device", json);
            });
            test("queryapi-devices-get-200", |json| {
                $spec.round_trip::<Vec<Device>>("devices", json);
            });
            test("queryapi-sourceid-get-200", |json| {
                $spec.round_trip::<Source>("source", json);
            });
            test("queryapi-sources-get-200", |json| {
                $spec.round_trip::<Vec<Source>>("sources", json);
            });
            test("queryapi-flowid-get-200", |json| {
                $spec.round_trip::<Flow>("flow", json);
            });
            test("queryapi-flows-get-200", |json| {
                $spec.round_trip::<Vec<Flow>>("flows", json);
            });
            test("queryapi-senderid-get-200", |json| {
                $spec.round_trip::<Sender>("sender", json);
            });
            test("queryapi-senders-get-200", |json| {
                $spec.round_trip::<Vec<Sender>>("senders", json);
            });
            test("queryapi-receiverid-get-200", |json| {
                $spec.round_trip::<Receiver>("receiver", json);
            });
            test("queryapi-receivers-get-200", |json| {
                $spec.round_trip::<Vec<Receiver>>("receivers", json);
            });
            test("queryapi-subscriptionid-get-200", |json| {
                $spec.round_trip::<Subscription>("queryapi-subscription-response", json);
            });
            test("queryapi-subscriptions-get-200", |json| {
                $spec.round_trip::<Vec<Subscription>>("queryapi-subscriptions-response", json);
            });
            test("queryapi-subscriptions-post-200", |json| {
                $spec.round_trip::<Subscription>("queryapi-subscription-response", json);
            });
            test("queryapi-subscriptions-post-request", |json| {
                $spec.round_trip::<SubscriptionRequest>("queryapi-subscriptions-post-request", json);
            });
            test("registrationapi-health-get-200", |json| {
                $spec.round_trip::<HealthResponse>("registrationapi-health-response", json);
            });
            test("registrationapi-health-post-200", |json| {
                $spec.round_trip::<HealthResponse>("registrationapi-health-response", json);
            });
            test("registrationapi-resource-get-200", |json| {
                $spec.round_trip::<Resource>("registrationapi-resource-response", json);
            });
            test("registrationapi-resource-post-200", |json| {
                $spec.round_trip::<Resource>("registrationapi-resource-response", json);
            });
            test("registrationapi-resource-post-request", |json| {
                $spec.round_trip::<RegistrationRequest>("registrationapi-resource-post-request", json);
            });
            test("nodeapi-base-get-200", |json| {
                $spec.validate("nodeapi-base", &json).unwrap();
                assert_eq!(string_set(json), string_set(json!(node_api::BASE)));
            });
            test("queryapi-base-get-200", |json| {
                $spec.validate("queryapi-base", &json).unwrap();
                assert_eq!(string_set(json), string_set(json!(query_api::BASE)));
            });
            test("registrationapi-base-get-200", |json| {
                $spec.validate("registrationapi-base", &json).unwrap();
                assert_eq!(string_set(json), string_set(json!(registration_api::BASE)));
            });

            // these violate their own schema, so there is no point in supporting them
            let nonconforming: &[(&str, &str)] = &$nonconforming;
            for (name, schema) in nonconforming {
                assert!($spec.validate(schema, &$spec.example(name)).is_err());
                tested.insert(name.to_string());
            }

            assert_eq!(tested, $spec.example_names(), "all examples should be tested");
        }

        #[test]
        fn extensions_are_preserved() {
            for (schema, name) in RESOURCES {
                let extension = json!({ "x-vendor": { "a": [1, null] } });
                $spec.round_trip::<Resource>(schema, merge($spec.example(name), extension));
            }
        }

        #[test]
        fn registration_of_all_resource_types() {
            for (resource_type, name) in RESOURCES {
                let data = $spec.example(name);
                let request: RegistrationRequest = $spec.round_trip(
                    "registrationapi-resource-post-request",
                    json!({ "type": resource_type, "data": data }),
                );
                // detecting the type must yield the same result as the explicit type
                let resource: Resource =
                    $spec.round_trip("registrationapi-resource-response", data);
                assert_eq!(request.0, resource);
            }
        }

        #[test]
        fn websocket_grain() {
            let sender = $spec.example("nodeapi-senderid-get-200");
            let grain = json!({
                "grain_type": "event",
                "source_id": "ce5ff8e9-5325-4cce-8135-6cc8dc4c1a68",
                "flow_id": "7ca6b8f5-ac85-4ae7-a5b4-5a3c0b2a0b1a",
                "origin_timestamp": "1441723958:235623703",
                "sync_timestamp": "1441723958:235623703",
                "creation_timestamp": "1441723958:235623703",
                "rate": { "numerator": 0, "denominator": 1 },
                "duration": { "numerator": 0, "denominator": 1 },
                "grain": {
                    "type": "urn:x-nmos:format:data.event",
                    "topic": "/senders/",
                    "data": [
                        { "path": sender["id"], "post": sender },
                        { "path": sender["id"], "pre": sender, "post": sender },
                        { "path": sender["id"], "pre": sender }
                    ]
                }
            });
            let parsed: DataGrain = $spec.round_trip("queryapi-subscriptions-websocket", grain);
            let added = &parsed.grain.data[0];
            assert_eq!(added.pre, None);
            assert!(matches!(added.post, Some(Resource::Sender(_))));
        }

        #[test]
        fn receiver_target() {
            let schema = "nodeapi-receiver-target";
            let target: ReceiverTarget = $spec.round_trip(schema, json!({}));
            assert_eq!(target, ReceiverTarget::None);
            let sender = $spec.example("nodeapi-senderid-get-200");
            let target: ReceiverTarget = $spec.round_trip(schema, sender);
            assert!(matches!(target, ReceiverTarget::Sender(_)));
        }

        #[test]
        fn error_response() {
            for debug in [json!(null), json!("details")] {
                let error = json!({ "code": 404, "error": "not found", "debug": debug });
                $spec.round_trip::<ErrorResponse>("error", error);
            }
        }

        /// Makes sure that the other tests can actually fail, including for constraints which are
        /// only reachable via references between schema files.
        #[test]
        fn validation_detects_invalid_resources() {
            for (schema, name) in RESOURCES {
                let invalid = merge($spec.example(name), json!({ "id": "not-a-uuid" }));
                assert!($spec.validate(schema, &invalid).is_err());
            }
        }
    };
}
