use crate::common::{RESOURCES, Spec, merge, string_set};
use nmos_rs::is_04::v1_3::{
    node_api::{self, ReceiverTarget},
    query_api::{self, DataGrain, Subscription, SubscriptionRequest},
    registration_api::{self, HealthResponse, RegistrationRequest},
    *,
};
use serde_json::{Value, json};

const SPEC: Spec = Spec("is-04/v1.3");

common_tests!(SPEC, nonconforming_examples: []);

fn core() -> Value {
    json!({
        "id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
        "version": "1441704616:587121295",
        "label": "label",
        "description": "description",
        "tags": { "location": ["Salford", "Media City"], "empty": [] }
    })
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
    SPEC.example("nodeapi-senderid-get-200")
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
    let parsed: Flow = SPEC.round_trip("flow_video_raw", flow(raw));
    assert!(matches!(parsed.details, FlowDetails::RawVideo(_)));
    assert_eq!(parsed.media_type(), &MediaType::VideoRaw);

    // attributes defined by BCP-006-01 rather than IS-04 are preserved
    let coded = json!({ "media_type": "video/jxsv", "profile": "High444.12", "bit_rate": 1000 });
    let parsed: Flow = SPEC.round_trip("flow_video_coded", flow(merge(video, coded)));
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
    let parsed: Flow = SPEC.round_trip("flow_audio_raw", flow(merge(audio.clone(), raw)));
    assert!(matches!(parsed.details, FlowDetails::RawAudio(_)));
    let coded = json!({ "media_type": "audio/opus" });
    let parsed: Flow = SPEC.round_trip("flow_audio_coded", flow(merge(audio, coded)));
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
    let parsed: Flow = SPEC.round_trip("flow_sdianc_data", data(anc));
    let FlowDetails::SdiAncillary(anc) = parsed.details else {
        panic!()
    };
    let words = anc.did_sdid.unwrap();
    assert_eq!((words[0].did, words[0].sdid), (Some(0x61), Some(0x02)));
    assert_eq!((words[1].did, words[1].sdid), (Some(0x41), None));

    let events = json!({ "media_type": "application/json", "event_type": "boolean" });
    let parsed: Flow = SPEC.round_trip("flow_json_data", data(events));
    assert!(matches!(parsed.details, FlowDetails::Json(_)));

    let parsed: Flow = SPEC.round_trip("flow_data", data(json!({ "media_type": "text/plain" })));
    assert!(matches!(parsed.details, FlowDetails::Data(_)));

    let mux = json!({ "format": "urn:x-nmos:format:mux", "media_type": "video/SMPTE2022-6" });
    let parsed: Flow = SPEC.round_trip("flow_mux", flow(mux));
    assert!(matches!(parsed.details, FlowDetails::Mux(_)));
}

#[test]
fn source_variants() {
    let video = json!({ "format": "urn:x-nmos:format:video", "clock_name": null, "x-vendor": 1 });
    let parsed: Source = SPEC.round_trip("source", source(video));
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
    let parsed: Source = SPEC.round_trip("source", source(audio));
    let SourceDetails::Audio(audio) = parsed.details else {
        panic!()
    };
    assert_eq!(audio.channels[0].symbol, Some(ChannelSymbol::Left));

    let data = json!({ "format": "urn:x-nmos:format:data", "event_type": "boolean" });
    let parsed: Source = SPEC.round_trip("source", source(data));
    assert_eq!(parsed.format(), Format::Data);

    let mux = json!({ "format": "urn:x-nmos:format:mux" });
    let parsed: Source = SPEC.round_trip("source", source(mux));
    assert_eq!(parsed.format(), Format::Mux);
}

#[test]
fn unknown_urns_are_tolerated() {
    let urns = json!({ "transport": "urn:x-nmos:transport:future" });
    let parsed: Sender = SPEC.round_trip("sender", merge(sender(), urns));
    assert_eq!(parsed.transport.as_str(), "urn:x-nmos:transport:future");
}

#[test]
fn nullable_attributes() {
    let nulls = json!({ "flow_id": null, "manifest_href": null });
    let parsed: Sender = SPEC.round_trip("sender", merge(sender(), nulls));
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
