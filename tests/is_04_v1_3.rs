//! Tests the IS-04 v1.3 types against the JSON schemas and examples published by AMWA.

use jsonschema::{Registry, Resource as SchemaResource};
use nmos_rs::is_04::v1_3::{
    node_api::{self, ReceiverTarget},
    query_api::{self, DataGrain, Subscription, SubscriptionRequest},
    registration_api::{self, HealthResponse, RegistrationRequest},
    *,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fmt::Debug, fs, path::PathBuf};

fn data_dir(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/is-04/v1.3")
        .join(name)
}

fn example(name: &str) -> Value {
    let path = data_dir("examples").join(format!("{name}.json"));
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// Panics if the value doesn't conform to the schema.
#[track_caller]
fn validate(schema: &str, value: &Value) {
    let mut registry = Registry::new();
    for entry in fs::read_dir(data_dir("schemas")).unwrap() {
        let path = entry.unwrap().path();
        let contents = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let uri = format!(
            "http://schemas/{}",
            path.file_name().unwrap().to_str().unwrap()
        );
        registry = registry
            .add(uri, SchemaResource::from_contents(contents))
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
    assert!(errors.is_empty(), "{schema}: {errors:#?}\n{value:#}");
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

/// Verifies that a value survives a round trip and that the output conforms to the schema.
#[track_caller]
fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(
    schema: &str,
    mut input: Value,
) -> T {
    // via string, since that is what users do and duplicate keys would go unnoticed otherwise
    let parsed: T = serde_json::from_str(&input.to_string()).unwrap();
    let output = serde_json::to_string(&parsed).unwrap();
    assert_no_duplicate_keys(&output);
    let output: Value = serde_json::from_str(&output).unwrap();
    validate(schema, &output);
    normalize(&mut input);
    assert_eq!(input, output);
    parsed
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

fn core() -> Value {
    json!({
        "id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
        "version": "1441704616:587121295",
        "label": "label",
        "description": "description",
        "tags": { "location": ["Salford", "Media City"], "empty": [] }
    })
}

fn merge(mut a: Value, b: Value) -> Value {
    a.as_object_mut()
        .unwrap()
        .extend(b.as_object().unwrap().clone());
    a
}

fn flow(attributes: Value) -> Value {
    let flow = json!({
        "source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "parents": ["2aa143ac-0ab7-4d75-bc32-5c00c13d186e"],
        "grain_rate": { "numerator": 30000, "denominator": 1001 }
    });
    merge(merge(core(), flow), attributes)
}

fn source(attributes: Value) -> Value {
    let source = json!({
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "parents": [],
        "caps": {},
        "clock_name": "clk0"
    });
    merge(merge(core(), source), attributes)
}

fn sender() -> Value {
    example("nodeapi-senderid-get-200")
}

#[test]
fn all_examples() {
    let mut tested = BTreeSet::new();
    macro_rules! test {
        ($($example:literal: $type:ty = $schema:literal;)+) => {
            $(
                round_trip::<$type>($schema, example($example));
                tested.insert(format!("{}.json", $example));
            )+
        };
    }
    test! {
        "nodeapi-self-get-200": Node = "node";
        "nodeapi-deviceid-get-200": Device = "device";
        "nodeapi-devices-get-200": Vec<Device> = "devices";
        "nodeapi-sourceid-get-200": Source = "source";
        "nodeapi-sources-get-200": Vec<Source> = "sources";
        "nodeapi-flowid-get-200": Flow = "flow";
        "nodeapi-flows-get-200": Vec<Flow> = "flows";
        "nodeapi-senderid-get-200": Sender = "sender";
        "nodeapi-senders-get-200": Vec<Sender> = "senders";
        "nodeapi-receiverid-get-200": Receiver = "receiver";
        "nodeapi-receivers-get-200": Vec<Receiver> = "receivers";
        "queryapi-nodeid-get-200": Node = "node";
        "queryapi-nodes-get-200": Vec<Node> = "nodes";
        "queryapi-deviceid-get-200": Device = "device";
        "queryapi-devices-get-200": Vec<Device> = "devices";
        "queryapi-sourceid-get-200": Source = "source";
        "queryapi-sources-get-200": Vec<Source> = "sources";
        "queryapi-flowid-get-200": Flow = "flow";
        "queryapi-flows-get-200": Vec<Flow> = "flows";
        "queryapi-senderid-get-200": Sender = "sender";
        "queryapi-senders-get-200": Vec<Sender> = "senders";
        "queryapi-receiverid-get-200": Receiver = "receiver";
        "queryapi-receivers-get-200": Vec<Receiver> = "receivers";
        "queryapi-subscriptionid-get-200": Subscription = "queryapi-subscription-response";
        "queryapi-subscriptions-get-200": Vec<Subscription> = "queryapi-subscriptions-response";
        "queryapi-subscriptions-post-200": Subscription = "queryapi-subscription-response";
        "queryapi-subscriptions-post-request": SubscriptionRequest = "queryapi-subscriptions-post-request";
        "registrationapi-health-get-200": HealthResponse = "registrationapi-health-response";
        "registrationapi-health-post-200": HealthResponse = "registrationapi-health-response";
        "registrationapi-resource-get-200": Resource = "registrationapi-resource-response";
        "registrationapi-resource-post-200": Resource = "registrationapi-resource-response";
        "registrationapi-resource-post-request": RegistrationRequest = "registrationapi-resource-post-request";
    }

    for (name, base) in [
        ("nodeapi", &node_api::BASE[..]),
        ("queryapi", &query_api::BASE[..]),
        ("registrationapi", &registration_api::BASE[..]),
    ] {
        let sorted = |value: Value| -> BTreeSet<String> { serde_json::from_value(value).unwrap() };
        let file = format!("{name}-base-get-200");
        assert_eq!(sorted(example(&file)), sorted(json!(base)));
        validate(&format!("{name}-base"), &json!(base));
        tested.insert(format!("{file}.json"));
    }

    let existing: BTreeSet<_> = fs::read_dir(data_dir("examples"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(existing, tested, "all examples should be tested");
}

#[test]
fn flow_variants() {
    let video = json!({
        "format": "urn:x-nmos:format:video",
        "frame_width": 1920,
        "frame_height": 1080,
        "colorspace": "ST2065-1"
    });
    let raw = merge(
        video.clone(),
        json!({
            "media_type": "video/raw",
            "interlace_mode": "interlaced_tff",
            "transfer_characteristic": "HLG",
            "components": [{ "name": "Y", "width": 1920, "height": 1080, "bit_depth": 10 }]
        }),
    );
    let parsed: Flow = round_trip("flow_video_raw", flow(raw));
    assert!(matches!(parsed.details, FlowDetails::RawVideo(_)));
    assert_eq!(parsed.media_type(), &MediaType::VideoRaw);

    // attributes defined by BCP-006-01 rather than IS-04 are preserved
    let coded = json!({ "media_type": "video/jxsv", "profile": "High444.12", "bit_rate": 1000 });
    let parsed: Flow = round_trip("flow_video_coded", flow(merge(video, coded)));
    assert!(matches!(parsed.details, FlowDetails::CodedVideo(_)));
    assert_eq!(
        Value::Object(parsed.extensions().clone()),
        json!({ "profile": "High444.12", "bit_rate": 1000 })
    );

    let audio = json!({
        "format": "urn:x-nmos:format:audio",
        "sample_rate": { "numerator": 48000 }
    });
    let raw = json!({ "media_type": "audio/L32", "bit_depth": 32 });
    let parsed: Flow = round_trip("flow_audio_raw", flow(merge(audio.clone(), raw)));
    assert!(matches!(parsed.details, FlowDetails::RawAudio(_)));
    let coded = json!({ "media_type": "audio/opus" });
    let parsed: Flow = round_trip("flow_audio_coded", flow(merge(audio, coded)));
    assert!(matches!(parsed.details, FlowDetails::CodedAudio(_)));

    let data = |attributes| {
        flow(merge(
            json!({ "format": "urn:x-nmos:format:data" }),
            attributes,
        ))
    };
    let anc = json!({
        "media_type": "video/smpte291",
        "DID_SDID": [{ "DID": "0x61", "SDID": "0x02" }, { "DID": "0x41" }]
    });
    let parsed: Flow = round_trip("flow_sdianc_data", data(anc));
    let FlowDetails::SdiAncillary(anc) = parsed.details else {
        panic!()
    };
    let words = anc.did_sdid.unwrap();
    assert_eq!((words[0].did, words[0].sdid), (Some(0x61), Some(0x02)));
    assert_eq!((words[1].did, words[1].sdid), (Some(0x41), None));

    let events = json!({ "media_type": "application/json", "event_type": "boolean" });
    let parsed: Flow = round_trip("flow_json_data", data(events));
    assert!(matches!(parsed.details, FlowDetails::Json(_)));

    let parsed: Flow = round_trip("flow_data", data(json!({ "media_type": "text/plain" })));
    assert!(matches!(parsed.details, FlowDetails::Data(_)));

    let mux = json!({ "format": "urn:x-nmos:format:mux", "media_type": "video/SMPTE2022-6" });
    let parsed: Flow = round_trip("flow_mux", flow(mux));
    assert!(matches!(parsed.details, FlowDetails::Mux(_)));
}

#[test]
fn source_variants() {
    let video = json!({ "format": "urn:x-nmos:format:video", "clock_name": null, "x-vendor": 1 });
    let parsed: Source = round_trip("source", source(video));
    assert_eq!(parsed.format(), Format::Video);
    assert_eq!(parsed.extensions()["x-vendor"], 1);
    assert_eq!(parsed.extensions().len(), 1);

    let audio = json!({
        "format": "urn:x-nmos:format:audio",
        "channels": [
            { "label": "left", "symbol": "L" },
            { "label": "1", "symbol": "NSC001" },
            { "label": "none" }
        ]
    });
    let parsed: Source = round_trip("source", source(audio));
    let SourceDetails::Audio(audio) = parsed.details else {
        panic!()
    };
    assert_eq!(audio.channels[0].symbol, Some(ChannelSymbol::Left));

    let data = json!({ "format": "urn:x-nmos:format:data", "event_type": "boolean" });
    let parsed: Source = round_trip("source", source(data));
    assert_eq!(parsed.format(), Format::Data);

    let mux = json!({ "format": "urn:x-nmos:format:mux" });
    let parsed: Source = round_trip("source", source(mux));
    assert_eq!(parsed.format(), Format::Mux);
}

#[test]
fn extensions_are_preserved() {
    for (schema, name) in [
        ("node", "nodeapi-self-get-200"),
        ("device", "nodeapi-deviceid-get-200"),
        ("source", "nodeapi-sourceid-get-200"),
        ("flow", "nodeapi-flowid-get-200"),
        ("sender", "nodeapi-senderid-get-200"),
        ("receiver", "nodeapi-receiverid-get-200"),
    ] {
        let resource = merge(example(name), json!({ "x-vendor": { "a": [1, null] } }));
        round_trip::<Resource>(schema, resource);
    }
}

#[test]
fn unknown_urns_are_tolerated() {
    let urns = json!({ "transport": "urn:x-nmos:transport:future" });
    let parsed: Sender = round_trip("sender", merge(sender(), urns));
    assert_eq!(parsed.transport.as_str(), "urn:x-nmos:transport:future");
}

#[test]
fn registration_of_all_resource_types() {
    for (resource_type, name) in [
        ("node", "nodeapi-self-get-200"),
        ("device", "nodeapi-deviceid-get-200"),
        ("source", "nodeapi-sourceid-get-200"),
        ("flow", "nodeapi-flowid-get-200"),
        ("sender", "nodeapi-senderid-get-200"),
        ("receiver", "nodeapi-receiverid-get-200"),
    ] {
        let data = example(name);
        let request: RegistrationRequest = round_trip(
            "registrationapi-resource-post-request",
            json!({ "type": resource_type, "data": data }),
        );
        // detecting the type of the resource must yield the same result as the explicit type
        let resource: Resource = round_trip("registrationapi-resource-response", data);
        assert_eq!(request.0, resource);
    }
}

#[test]
fn websocket_grain() {
    let sender = sender();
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
    let parsed: DataGrain = round_trip("queryapi-subscriptions-websocket", grain);
    let added = &parsed.grain.data[0];
    assert_eq!(added.pre, None);
    assert!(matches!(added.post, Some(Resource::Sender(_))));
}

#[test]
fn receiver_target() {
    let target: ReceiverTarget = round_trip("nodeapi-receiver-target", json!({}));
    assert_eq!(target, ReceiverTarget::None);
    let target: ReceiverTarget = round_trip("nodeapi-receiver-target", sender());
    assert!(matches!(target, ReceiverTarget::Sender(_)));
}

#[test]
fn error_response() {
    round_trip::<ErrorResponse>("error", json!({ "code": 404, "error": "", "debug": null }));
    round_trip::<ErrorResponse>("error", json!({ "code": 500, "error": "a", "debug": "b" }));
}

#[test]
fn nullable_attributes() {
    let nulls = json!({ "flow_id": null, "manifest_href": null });
    let parsed: Sender = round_trip("sender", merge(sender(), nulls));
    assert_eq!(parsed.flow_id, None);

    let mut missing = sender();
    missing.as_object_mut().unwrap().remove("flow_id");
    let error = serde_json::from_value::<Sender>(missing).unwrap_err();
    assert!(error.to_string().contains("flow_id"), "{error}");
}

#[test]
fn invalid_flows() {
    let error = |attributes| {
        serde_json::from_value::<Flow>(flow(attributes))
            .unwrap_err()
            .to_string()
    };
    let audio = "urn:x-nmos:format:audio";
    let rate = json!({ "numerator": 48000 });
    let missing_depth = json!({ "format": audio, "media_type": "audio/L24", "sample_rate": rate });
    assert!(error(missing_depth).contains("bit_depth"));
    let mismatch = json!({ "format": audio, "media_type": "video/raw", "sample_rate": rate });
    assert!(error(mismatch).contains("invalid media type"));
    assert!(error(json!({ "format": audio })).contains("media_type"));
    assert!(error(json!({ "media_type": "audio/L24" })).contains("format"));
}

/// Makes sure that the other tests can actually fail, including for constraints which are only
/// reachable via references between schema files.
#[test]
#[should_panic(expected = "sender: [")]
fn validation_detects_invalid_resources() {
    validate("sender", &merge(sender(), json!({ "id": "not-a-uuid" })));
}
