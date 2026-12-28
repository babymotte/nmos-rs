#[path = "../common/mod.rs"]
mod spec;

pub use spec::*;

use serde_json::Value;

pub fn merge(mut a: Value, b: Value) -> Value {
    a.as_object_mut()
        .unwrap()
        .extend(b.as_object().unwrap().clone());
    a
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
            let untyped: DataGrain<Value> =
                $spec.round_trip("queryapi-subscriptions-websocket", grain.clone());
            assert_eq!(untyped.grain.data[0].post.as_ref(), Some(&sender));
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
