use crate::spec::{Spec, round_trip_unchecked, string_set};
use nmos_rs::{common::TaiTimestamp, is_08::v1_0::*};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

const SPEC: Spec = Spec("is-08/v1.0");

const ID: &str = "91762591-9e46-48db-bd08-f8450248f02c";

/// Due to a typo, the schemas of activations do not cover the `action`.
#[track_caller]
fn validate_action(activation: &Value) {
    SPEC.validate("map-entries-schema", &activation["action"])
        .unwrap();
}

#[track_caller]
fn validate_actions(activations: &Value) {
    activations
        .as_object()
        .unwrap()
        .values()
        .for_each(validate_action);
}

/// Verifies that a value is rejected and returns the error message.
#[track_caller]
fn rejected<T: DeserializeOwned>(value: Value) -> String {
    match serde_json::from_str::<T>(&value.to_string()) {
        Ok(_) => panic!("not rejected: {value}"),
        Err(e) => e.to_string(),
    }
}

/// Verifies that a value is rejected and doesn't conform to the schema.
#[track_caller]
fn invalid<T: DeserializeOwned>(schema: &str, value: Value) -> String {
    assert!(SPEC.validate(schema, &value).is_err(), "valid: {value}");
    rejected::<T>(value)
}

#[test]
fn all_examples() {
    for name in SPEC.example_names() {
        let json = SPEC.example(&name);
        let constant: Option<(&str, &[&str])> = match name.as_str() {
            "base-get-200" => Some(("base-schema", &BASE)),
            "input-base-get-200" => Some(("input-base-schema", &INPUT)),
            "output-base-get-200" => Some(("output-base-schema", &OUTPUT)),
            "map-base-get-200" => Some(("map-base-schema", &MAP)),
            _ => None,
        };
        if let Some((schema, value)) = constant {
            SPEC.validate(schema, &json).unwrap();
            SPEC.validate(schema, &json!(value)).unwrap();
            assert_eq!(string_set(json), string_set(json!(value)));
            continue;
        }
        match name.as_str() {
            "inputs-base-get-200" | "outputs-base-get-200" => {
                SPEC.round_trip::<Vec<ResourceListEntry>>("inputs-outputs-base-schema", json);
            }
            "input-properties-get-200" => {
                SPEC.round_trip::<Properties>("input-properties-schema", json);
            }
            "output-properties-get-200" => {
                SPEC.round_trip::<Properties>("output-properties-schema", json);
            }
            "input-parent-get-200" => {
                SPEC.round_trip::<Parent>("input-parent-response-schema", json);
            }
            "input-channels-get-200" => {
                SPEC.round_trip::<Vec<Channel>>("input-channels-response-schema", json);
            }
            "output-channels-get-200" => {
                SPEC.round_trip::<Vec<Channel>>("output-channels-response-schema", json);
            }
            "input-caps-get-200" => {
                SPEC.round_trip::<InputCaps>("input-caps-response-schema", json);
            }
            "output-caps-get-200" => {
                SPEC.round_trip::<OutputCaps>("output-caps-response-schema", json);
            }
            "output-sourceid-get-200" => {
                SPEC.round_trip::<Option<Uuid>>("output-sourceid-response-schema", json);
            }
            "io-get-200" => {
                SPEC.round_trip::<Io>("io-response-schema", json);
            }
            "map-active-get-200" => {
                SPEC.round_trip::<ActiveMap>("map-active-response-schema", json);
            }
            "map-active-output-get-200" => {
                SPEC.round_trip::<ActiveOutputMap>("map-active-output-response-schema", json);
            }
            "map-activations-get-200" => {
                validate_actions(&json);
                SPEC.round_trip::<MapActivations>("map-activations-get-response-schema", json);
            }
            "map-activations-post-200" => {
                validate_actions(&json);
                SPEC.round_trip::<MapActivations>("map-activations-post-response-schema", json);
            }
            "map-activations-activation-get-200" => {
                validate_action(&json);
                SPEC.round_trip::<MapActivation>(
                    "map-activations-activation-get-response-schema",
                    json,
                );
            }
            "map-activations-post" => {
                validate_action(&json);
                SPEC.round_trip::<MapActivationRequest>(
                    "map-activations-post-request-schema",
                    json,
                );
            }
            "map-activations-post-400" | "map-activations-post-423" => {
                SPEC.round_trip::<ErrorResponse>("error", json);
            }
            _ => panic!("example {name} is not tested"),
        }
    }
}

#[test]
fn resource_list() {
    let list = json!(["in-1_A/"]);
    let list: Vec<ResourceListEntry> = SPEC.round_trip("inputs-outputs-base-schema", list);
    assert_eq!(list, [ResourceListEntry("in-1_A".to_owned())]);
    invalid::<Vec<ResourceListEntry>>("inputs-outputs-base-schema", json!(["in1"]));
}

#[test]
fn parent() {
    const SCHEMA: &str = "input-parent-response-schema";
    let id: Uuid = ID.parse().unwrap();
    for (json, expected) in [
        (json!({ "id": null, "type": null }), Parent::None),
        (json!({ "id": ID, "type": "source" }), Parent::Source(id)),
        (
            json!({ "id": ID, "type": "receiver" }),
            Parent::Receiver(id),
        ),
    ] {
        assert_eq!(SPEC.round_trip::<Parent>(SCHEMA, json), expected);
    }

    for json in [
        json!({ "id": null, "type": "source" }),
        json!({ "id": ID, "type": null }),
    ] {
        SPEC.validate(SCHEMA, &json).unwrap();
        assert!(rejected::<Parent>(json).contains("either both or none"));
    }

    for json in [
        json!({ "id": null }),
        json!({ "type": null }),
        json!({ "id": ID, "type": "sender" }),
        json!({ "id": ID, "type": "source", "label": "" }),
    ] {
        invalid::<Parent>(SCHEMA, json);
    }
}

#[test]
fn input_caps() {
    const SCHEMA: &str = "input-caps-response-schema";
    let caps = json!({ "reordering": true, "block_size": 1 });
    let caps: InputCaps = SPEC.round_trip(SCHEMA, caps);
    assert_eq!(caps, InputCaps::default());

    for json in [
        json!({ "reordering": true, "block_size": 0 }),
        json!({ "reordering": true }),
        json!({ "block_size": 1 }),
        json!({ "reordering": true, "block_size": 1, "x": 1 }),
    ] {
        invalid::<InputCaps>(SCHEMA, json);
    }
}

#[test]
fn output_caps() {
    const SCHEMA: &str = "output-caps-response-schema";
    let caps: OutputCaps = SPEC.round_trip(SCHEMA, json!({ "routable_inputs": null }));
    assert_eq!(caps, OutputCaps::default());

    let caps = json!({ "routable_inputs": ["in1", null], "x-vendor": 1 });
    let caps: OutputCaps = SPEC.round_trip(SCHEMA, caps);
    assert_eq!(caps.routable_inputs, Some(vec![Some("in1".into()), None]));
    assert_eq!(caps.extensions["x-vendor"], 1);

    invalid::<OutputCaps>(SCHEMA, json!({}));
}

#[test]
fn extensions_are_preserved() {
    let properties = json!({ "name": "", "description": "", "x": 1 });
    let properties: Properties = SPEC.round_trip("input-properties-schema", properties);
    assert_eq!(properties.extensions["x"], 1);

    let channels = json!([{ "label": "L", "x": 1 }]);
    let channels: Vec<Channel> = SPEC.round_trip("input-channels-response-schema", channels);
    assert_eq!(channels[0].extensions["x"], 1);

    let map = json!({ "out": { "0": { "input": "in", "channel_index": 0, "x": 1 } } });
    let map: MapEntries = SPEC.round_trip("map-entries-schema", map);
    assert_eq!(map["out"][&0].extensions["x"], 1);
}

/// The schema doesn't require the parts of inputs and outputs, but the specification does.
#[test]
fn io_must_be_complete() {
    let io = SPEC.example("io-get-200");
    for kind in ["inputs", "outputs"] {
        let id = io[kind].as_object().unwrap().keys().next().unwrap().clone();
        let attributes: Vec<_> = io[kind][&id].as_object().unwrap().keys().collect();
        assert_eq!(attributes.len(), 4);
        for attribute in attributes {
            let mut io = io.clone();
            io[kind][&id].as_object_mut().unwrap().remove(attribute);
            SPEC.validate("io-response-schema", &io).unwrap();
            assert!(rejected::<Io>(io).contains(attribute));
        }
    }
    invalid::<Io>("io-response-schema", json!({ "inputs": {} }));
}

#[test]
fn map_entries() {
    const SCHEMA: &str = "map-entries-schema";
    let map = json!({
        "out": {
            "0": { "input": "in", "channel_index": 3 },
            "2": { "input": null, "channel_index": null },
            "10": { "input": "in", "channel_index": 0 }
        }
    });
    let map: MapEntries = SPEC.round_trip(SCHEMA, map);
    assert_eq!(
        map["out"].clone().into_iter().collect::<Vec<_>>(),
        [
            (0, MapEntry::routed("in", 3)),
            (2, MapEntry::unrouted()),
            (10, MapEntry::routed("in", 0)),
        ]
    );

    for entry in [
        json!({ "input": "in", "channel_index": null }),
        json!({ "input": null, "channel_index": 0 }),
    ] {
        let map = json!({ "out": { "0": entry } });
        SPEC.validate(SCHEMA, &map).unwrap();
        assert!(rejected::<MapEntries>(map).contains("either both or none"));
    }

    for entry in [
        json!({ "input": null }),
        json!({ "channel_index": null }),
        json!({ "input": "in", "channel_index": "0" }),
    ] {
        invalid::<MapEntries>(SCHEMA, json!({ "out": { "0": entry } }));
    }

    // the schema ignores indices which don't match the pattern
    for index in ["", "a", "-1", "+1", "01", "1.0", " 1"] {
        rejected::<MapEntries>(json!({
            "out": { index: { "input": null, "channel_index": null } }
        }));
    }
}

#[test]
fn active_output_map() {
    const SCHEMA: &str = "map-active-output-response-schema";
    let mut json = SPEC.example("map-active-output-get-200");
    json["activation"] = json!({
        "mode": "activate_immediate",
        "requested_time": null,
        "activation_time": "5:0"
    });
    let map: ActiveOutputMap = SPEC.round_trip(SCHEMA, json.clone());
    let activation = map.activation.unwrap();
    assert_eq!(activation.mode, Some(ActivationMode::Immediate));
    assert_eq!(activation.activation_time, TaiTimestamp::new(5, 0));

    json["activation"] = json!(null);
    invalid::<ActiveOutputMap>(SCHEMA, json);
}

#[test]
fn activation_requests() {
    const SCHEMA: &str = "map-activations-post-request-schema";
    let time = TaiTimestamp::new(5, 0).unwrap();
    for (activation, mode, requested_time) in [
        (
            ActivationRequest::immediate(),
            "activate_immediate",
            json!(null),
        ),
        (
            ActivationRequest::at(time),
            "activate_scheduled_absolute",
            json!("5:0"),
        ),
        (
            ActivationRequest::after(time),
            "activate_scheduled_relative",
            json!("5:0"),
        ),
    ] {
        let json = json!({
            "activation": { "mode": mode, "requested_time": requested_time },
            "action": {}
        });
        let request: MapActivationRequest = SPEC.round_trip(SCHEMA, json);
        let expected = MapActivationRequest::new(activation, MapEntries::new());
        assert_eq!(request, expected);
    }

    let without_time = json!({ "mode": "activate_immediate" });
    SPEC.validate("activation-schema", &without_time).unwrap();
    let without_time: ActivationRequest = serde_json::from_value(without_time).unwrap();
    assert_eq!(without_time, ActivationRequest::immediate());

    // unlike in IS-05, activations are not cancelled by means of a mode of `null`
    for activation in [
        json!({ "mode": null, "requested_time": null }),
        json!({ "requested_time": null }),
        json!({ "mode": "activate_immediate", "activation_time": null }),
    ] {
        let request = json!({ "activation": activation, "action": {} });
        invalid::<MapActivationRequest>(SCHEMA, request);
    }
    let without_action = json!({ "activation": { "mode": "activate_immediate" } });
    invalid::<MapActivationRequest>(SCHEMA, without_action);
}

/// Channels are ordered by index rather than alphabetically.
#[test]
fn large_map() {
    let channels: serde_json::Map<_, _> = (0..64)
        .map(|i| {
            let entry = json!({ "input": "madi", "channel_index": 63 - i });
            (i.to_string(), entry)
        })
        .collect();
    let (map, _) = round_trip_unchecked::<MapEntries>(json!({ "out": channels }));
    assert!(map["out"].keys().copied().eq(0..64));
}
