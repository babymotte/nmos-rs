#[path = "../common/mod.rs"]
mod spec;

pub use spec::*;

use nmos_rs::is_05::v1_2::*;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::fmt::Debug;

/// Adds attributes with a value of `null` which are always serialized, although they may be missing
/// with the same meaning.
pub fn add_requested_time(patch: &mut Value) {
    if let Some(activation) = patch.get_mut("activation") {
        activation
            .as_object_mut()
            .unwrap()
            .entry("requested_time")
            .or_insert(Value::Null);
    }
}

/// Verifies that the transport parameters also survive a round trip through a specific type.
#[track_caller]
pub fn check_typed_params(resource: &Value, sender: bool) {
    fn check<P: Serialize + DeserializeOwned + PartialEq + Debug>(leg: &Value) {
        round_trip_unchecked::<P>(leg.clone());
    }

    let legs = resource.get("transport_params").and_then(Value::as_array);
    for leg in legs.into_iter().flatten() {
        let has = |key| leg.get(key).is_some();
        match (has("broker_topic"), has("connection_uri"), sender) {
            (true, _, true) => check::<MqttSenderParams>(leg),
            (true, _, false) => check::<MqttReceiverParams>(leg),
            (_, true, true) => check::<WebSocketSenderParams>(leg),
            (_, true, false) => check::<WebSocketReceiverParams>(leg),
            (_, _, true) => check::<RtpSenderParams>(leg),
            (_, _, false) => check::<RtpReceiverParams>(leg),
        }
    }
}

pub fn receiver_patch(params: Value) -> Value {
    json!({ "transport_params": [params] })
}

/// Defines the tests which apply to all versions. The types are those in scope at the call site.
macro_rules! common_tests {
    ($spec:expr, $constants:expr) => {
        #[test]
        fn all_examples() {
            let constants: &[(&str, &str, &[&str])] = &$constants;
            for name in $spec.example_names() {
                let mut json = $spec.example(&name);
                if let Some((_, schema, value)) = constants.iter().find(|(n, ..)| *n == name) {
                    $spec.validate(schema, &json).unwrap();
                    $spec.validate(schema, &json!(value)).unwrap();
                    assert_eq!(string_set(json), string_set(json!(value)));
                } else if name.starts_with("stage-") || name == "bulk-post-fail" {
                    $spec.round_trip::<ErrorResponse>("error", json);
                } else if name == "bulk-post-confirm" {
                    $spec.round_trip::<Vec<BulkResponseItem>>("bulk-response-schema", json);
                } else if name == "bulk-sender-post" {
                    $spec.round_trip::<Vec<BulkRequestItem<SenderPatch>>>(
                        "bulk-sender-post-schema",
                        json,
                    );
                } else if name == "bulk-receiver-post" {
                    $spec.round_trip::<Vec<BulkRequestItem<ReceiverPatch>>>(
                        "bulk-receiver-post-schema",
                        json,
                    );
                } else if name == "resourcelist-get-200" {
                    $spec.round_trip::<Vec<ResourceListEntry>>("sender-receiver-base", json);
                } else if name == "transporttype-get" {
                    $spec.round_trip::<nmos_rs::common::Transport>(
                        "transporttype-response-schema",
                        json,
                    );
                } else if name.contains("-constraints-") {
                    $spec.round_trip::<Constraints>("constraints-schema", json);
                } else if name.starts_with("sender-patch") {
                    add_requested_time(&mut json);
                    check_typed_params(&json, true);
                    $spec.round_trip::<SenderPatch>("sender-stage-schema", json);
                } else if name.starts_with("receiver-patch") {
                    add_requested_time(&mut json);
                    check_typed_params(&json, false);
                    $spec.round_trip::<ReceiverPatch>("receiver-stage-schema", json);
                } else if name.starts_with("sender-") {
                    check_typed_params(&json, true);
                    $spec.round_trip::<Sender>("sender-response-schema", json);
                } else if name.starts_with("receiver-") {
                    check_typed_params(&json, false);
                    $spec.round_trip::<Receiver>("receiver-response-schema", json);
                } else {
                    panic!("example {name} is not tested");
                }
            }
        }

        /// All optional attributes may be missing, but only some of them may be `null`.
        #[test]
        fn missing_and_null_attributes() {
            let empty: SenderPatch = $spec.round_trip("sender-stage-schema", json!({}));
            assert_eq!(empty, SenderPatch::default());
            let empty: ReceiverPatch = $spec.round_trip("receiver-stage-schema", json!({}));
            assert_eq!(empty, ReceiverPatch::default());

            let null = json!({ "sender_id": null });
            let null: ReceiverPatch = $spec.round_trip("receiver-stage-schema", null);
            assert_eq!(null.sender_id, Some(None));
            let null = json!({ "receiver_id": null });
            let null: SenderPatch = $spec.round_trip("sender-stage-schema", null);
            assert_eq!(null.receiver_id, Some(None));

            for name in [
                "master_enable",
                "activation",
                "transport_file",
                "transport_params",
            ] {
                let null = json!({ name: null });
                assert!($spec.validate("receiver-stage-schema", &null).is_err());
                assert!(serde_json::from_value::<ReceiverPatch>(null).is_err());
            }
        }

        #[test]
        fn unknown_attributes_are_rejected() {
            let patch = json!({ "master_enabled": true });
            assert!($spec.validate("sender-stage-schema", &patch).is_err());
            assert!(serde_json::from_value::<SenderPatch>(patch.clone()).is_err());
            assert!(serde_json::from_value::<ReceiverPatch>(patch).is_err());
        }

        #[test]
        fn activation_requests() {
            let time = nmos_rs::common::TaiTimestamp::new(5, 0).unwrap();
            for (activation, mode, requested_time) in [
                (
                    ActivationRequest::immediate(),
                    json!("activate_immediate"),
                    json!(null),
                ),
                (
                    ActivationRequest::at(time),
                    json!("activate_scheduled_absolute"),
                    json!("5:0"),
                ),
                (
                    ActivationRequest::after(time),
                    json!("activate_scheduled_relative"),
                    json!("5:0"),
                ),
                (ActivationRequest::cancel(), json!(null), json!(null)),
            ] {
                let patch: SenderPatch = SenderPatch {
                    activation: Some(activation),
                    ..Default::default()
                };
                let patch = serde_json::to_value(patch).unwrap();
                let expected =
                    json!({ "activation": { "mode": mode, "requested_time": requested_time } });
                assert_eq!(patch, expected);
                $spec.validate("sender-stage-schema", &patch).unwrap();
            }
        }

        #[test]
        fn rtp_params() {
            let params = json!({
                "source_ip": null,
                "multicast_ip": "232.250.98.80",
                "interface_ip": "auto",
                "destination_port": 5004,
                "fec_mode": "auto",
                "fec1D_destination_port": "auto",
                "fec2D_destination_port": 5008
            });
            let untyped: ReceiverPatch =
                $spec.round_trip("receiver-stage-schema", receiver_patch(params));
            let typed: ReceiverPatch<RtpReceiverParams> = untyped.clone().convert_params().unwrap();
            let leg = &typed.transport_params.as_ref().unwrap()[0];
            assert_eq!(leg.source_ip, Some(None));
            assert_eq!(
                leg.multicast_ip,
                Some(Some("232.250.98.80".parse().unwrap()))
            );
            assert_eq!(leg.interface_ip, Some(AutoOr::Auto));
            assert_eq!(leg.destination_port, Some(5004.into()));
            assert_eq!(leg.fec2d_destination_port, Some(AutoOr::Value(5008)));
            assert_eq!(leg.rtp_enabled, None);
            assert_eq!(typed.convert_params().unwrap(), untyped);

            for (invalid, message) in [
                (
                    json!({ "destination_port": "automatic" }),
                    "invalid type: string",
                ),
                (json!({ "destination_port": null }), "invalid type: null"),
                (json!({ "destination_port": 65536 }), "65536"),
                (json!({ "interface_ip": "eth0" }), "invalid IP address"),
                (json!({ "interface_ip": null }), "invalid type: null"),
                (json!({ "fec_mode": "3D" }), "3D"),
            ] {
                let patch = receiver_patch(invalid.clone());
                // the schema of the whole request accepts any parameter since v1.2
                if API_VERSION.minor < 2 {
                    assert!($spec.validate("receiver-stage-schema", &patch).is_err());
                }
                let error = serde_json::from_value::<ReceiverPatch<RtpReceiverParams>>(patch)
                    .unwrap_err()
                    .to_string();
                assert!(error.contains(message), "{invalid}: {error}");
            }

            let unknown = receiver_patch(json!({ "destinaton_port": 5004 }));
            let error = serde_json::from_value::<ReceiverPatch<RtpReceiverParams>>(unknown);
            assert!(error.unwrap_err().to_string().contains("destinaton_port"));
        }
    };
}
