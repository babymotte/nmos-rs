use crate::spec::{Spec, round_trip_unchecked, string_set};
use nmos_rs::{
    bcp_004_01::v1_0::*,
    common::{Rational, TaiTimestamp},
    is_04::{v1_1, v1_2, v1_3},
};
use serde_json::{Number, Value, json};

const SPEC: Spec = Spec("bcp-004-01/v1.0");
const REGISTER: Spec = Spec("parameter-registers/capabilities");
const IS_04: Spec = Spec("is-04/v1.3");

fn constraint_sets(example: &str) -> ConstraintSets {
    let receiver: v1_3::Receiver = serde_json::from_value(SPEC.example(example)).unwrap();
    receiver.caps.constraint_sets().unwrap().unwrap()
}

fn set(json: Value) -> ConstraintSet {
    SPEC.round_trip("constraint_set", json)
}

fn number(s: &str) -> Number {
    s.parse().unwrap()
}

fn labels<'a>(sets: &[&'a ConstraintSet]) -> Vec<&'a str> {
    sets.iter().map(|s| s.label.as_deref().unwrap()).collect()
}

#[test]
fn all_examples() {
    let names = SPEC.example_names();
    assert_eq!(names.len(), 3);
    for name in names {
        let mut json = SPEC.example(&name);
        let caps = &json["caps"];
        let attributes =
            json!({ "version": caps["version"], "constraint_sets": caps["constraint_sets"] });
        let (sets, _) = round_trip_unchecked::<ConstraintSets>(attributes);

        // reading and writing via the receiver
        let mut receiver: v1_3::Receiver =
            SPEC.round_trip("receiver_constraint_sets", json.clone());
        assert_eq!(receiver.caps.constraint_sets().unwrap(), Some(sets.clone()));
        receiver.caps.extensions.clear();
        assert_eq!(receiver.caps.constraint_sets().unwrap(), None);
        receiver.caps.set_constraint_sets(&sets).unwrap();
        assert_eq!(serde_json::to_value(&receiver).unwrap(), json);

        // earlier versions of IS-04
        json.as_object_mut().unwrap().remove("interface_bindings");
        let receiver: v1_1::Receiver = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(
            receiver.caps.constraint_sets().unwrap().as_ref(),
            Some(&sets)
        );
        let receiver: v1_2::Receiver = serde_json::from_value(SPEC.example(&name)).unwrap();
        assert_eq!(receiver.caps.constraint_sets().unwrap(), Some(sets));
    }
}

/// `Parameter` has a variant for each entry of the Capabilities register.
#[test]
fn register() {
    let schema = REGISTER.schema("constraint_set");
    let names = string_set(
        schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect(),
    );
    let (meta, parameters): (Vec<_>, Vec<_>) = names
        .iter()
        .partition(|n| n.starts_with("urn:x-nmos:cap:meta:"));
    assert_eq!(meta.len(), 3);
    assert_eq!(parameters.len(), 26);
    for name in parameters {
        let parameter = Parameter::from(name.as_str());
        assert!(!matches!(parameter, Parameter::Other(_)), "{name}");
    }
}

#[test]
fn attributes_of_constraint_sets() {
    let set = set(json!({
        "urn:x-nmos:cap:meta:label": "x",
        "urn:x-nmos:cap:meta:preference": -100,
        "urn:x-nmos:cap:meta:enabled": false,
        "urn:x-nmos:cap:meta:future": [1],
        "urn:x-nmos:cap:format:future": { "enum": [true] },
        "urn:x-nmos:cap:format:channel_count": {},
        "urn:x-vendor:cap:format:foo": { "minimum": 1, "maximum": 2.5, "x-keyword": 1 },
        "urn:x-vendor:cap:meta:foo": null,
        "foo": { "enum": 1 }
    }));
    assert_eq!(set.label.as_deref(), Some("x"));
    assert_eq!(set.effective_preference(), -100);
    assert!(!set.is_enabled());
    let constraints: Vec<_> = set.constraints.keys().map(Parameter::as_str).collect();
    assert_eq!(
        constraints,
        [
            "urn:x-nmos:cap:format:channel_count",
            "urn:x-nmos:cap:format:future",
            "urn:x-vendor:cap:format:foo",
        ]
    );
    assert_eq!(set.extensions.len(), 3);

    let default = ConstraintSet::default();
    assert_eq!(default.effective_preference(), 0);
    assert!(default.is_enabled());
}

#[test]
fn malformed_constraint_sets() {
    for (name, value) in [
        ("urn:x-nmos:cap:meta:label", json!(null)),
        ("urn:x-nmos:cap:meta:preference", json!("1")),
        ("urn:x-nmos:cap:meta:enabled", json!(null)),
        ("urn:x-nmos:cap:format:channel_count", json!(8)),
        ("urn:x-nmos:cap:format:channel_count", json!(null)),
    ] {
        let sets = json!([{ name: value }]);
        assert!(SPEC.validate("constraint_sets", &sets).is_err(), "{sets}");

        // the receiver itself is not affected
        let mut receiver = SPEC.example("receiver-audio");
        receiver["caps"]["constraint_sets"] = sets;
        let receiver: v1_3::Receiver = serde_json::from_value(receiver).unwrap();
        assert!(receiver.caps.constraint_sets().is_err());
    }

    // the error message tells which constraint is malformed
    let json = json!({ "urn:x-nmos:cap:format:level": { "enum": [null] } });
    assert!(SPEC.validate("constraint_set", &json).is_err());
    let error = serde_json::from_value::<ConstraintSet>(json).unwrap_err();
    assert!(error.to_string().contains("urn:x-nmos:cap:format:level"));

    let mut receiver = SPEC.example("receiver-audio");
    receiver["caps"].as_object_mut().unwrap().remove("version");
    assert!(
        SPEC.validate("receiver_constraint_sets", &receiver)
            .is_err()
    );
    let receiver: v1_3::Receiver = serde_json::from_value(receiver).unwrap();
    let error = receiver.caps.constraint_sets().unwrap_err();
    assert!(error.to_string().contains("version"));
}

/// Creating constraint sets for a device.
#[test]
fn create() {
    let mut set = ConstraintSet {
        label: Some("AES67".to_owned()),
        ..Default::default()
    };
    set.constraints.extend([
        (Parameter::ChannelCount, ParameterConstraint::at_most(8)),
        (
            Parameter::SampleRate,
            ParameterConstraint::one_of([Rational::from(48000)]),
        ),
        (
            Parameter::PacketTime,
            ParameterConstraint::one_of([number("0.125"), number("1")]),
        ),
        (Parameter::SampleDepth, ParameterConstraint::at_least(16)),
    ]);
    let json = serde_json::to_value(&set).unwrap();
    assert_eq!(
        json,
        json!({
            "urn:x-nmos:cap:meta:label": "AES67",
            "urn:x-nmos:cap:format:channel_count": { "maximum": 8 },
            "urn:x-nmos:cap:format:sample_rate": {
                "enum": [{ "numerator": 48000, "denominator": 1 }]
            },
            "urn:x-nmos:cap:transport:packet_time": { "enum": [0.125, 1] },
            "urn:x-nmos:cap:format:sample_depth": { "minimum": 16 }
        })
    );
    SPEC.validate("constraint_set", &json).unwrap();
}

/// ST 2110-30 conformance level BX
#[test]
fn audio_streams() {
    let sets = constraint_sets("receiver-audio-level-bx");
    let stream = |channels, rate: u64, packet_time| {
        StreamParameters::new()
            .with(Parameter::ChannelCount, channels)
            .with(Parameter::SampleRate, Rational::from(rate))
            .with(Parameter::PacketTime, number(packet_time))
    };
    let matching = |stream| labels(&sets.matching(&stream)).len();
    assert_eq!(matching(stream(8, 48000, "0.125")), 1);
    assert_eq!(matching(stream(8, 96000, "0.125")), 1);
    assert_eq!(matching(stream(8, 48000, "1")), 1);
    assert_eq!(matching(stream(8, 48000, "1.0")), 1);
    assert_eq!(matching(stream(4, 96000, "1")), 1);
    assert_eq!(matching(stream(8, 96000, "1")), 0);
    assert_eq!(matching(stream(9, 48000, "1")), 0);
    assert_eq!(matching(stream(2, 44100, "1")), 0);

    let evaluation = sets.sets[0].evaluate(&stream(9, 44100, "0.125"));
    assert_eq!(
        evaluation.violated,
        [Parameter::ChannelCount, Parameter::SampleRate]
    );
    assert!(!evaluation.is_satisfied());

    // without an SDP file the packet time is not known
    let stream = StreamParameters::new().with(Parameter::ChannelCount, 8);
    let evaluation = sets.sets[0].evaluate(&stream);
    assert!(evaluation.is_satisfied() && !evaluation.is_fully_satisfied());
    assert_eq!(
        evaluation.unknown,
        [Parameter::SampleRate, Parameter::PacketTime]
    );
}

#[test]
fn matching_considers_preference_and_enabled() {
    let set = |label: &str, preference: Option<i32>, enabled| ConstraintSet {
        label: Some(label.to_owned()),
        preference,
        enabled,
        ..Default::default()
    };
    let mut sets = ConstraintSets {
        version: TaiTimestamp::default(),
        sets: vec![
            set("low", Some(-1), None),
            set("default 1", None, Some(true)),
            set("disabled", Some(100), Some(false)),
            set("high", Some(1), None),
            set("default 2", Some(0), None),
        ],
    };
    let stream = StreamParameters::new();
    assert_eq!(
        labels(&sets.matching(&stream)),
        ["high", "default 1", "default 2", "low"]
    );

    // an empty list is never satisfied
    sets.sets.clear();
    assert!(sets.matching(&stream).is_empty());
}

#[test]
fn constraints() {
    let permits = |constraint: Value, value: Value| {
        let constraint: ParameterConstraint = SPEC.round_trip("param_constraint", constraint);
        let value: ParameterValue = serde_json::from_value(value).unwrap();
        constraint.permits(&value)
    };
    let rational = |n: u64, d: u64| json!({ "numerator": n, "denominator": d });
    let (yes, no) = (Some(true), Some(false));

    for (constraint, value, expected) in [
        (json!({}), json!(1), yes),
        (json!({ "enum": ["a", "b"] }), json!("b"), yes),
        (json!({ "enum": ["a", "b"] }), json!("B"), no),
        (json!({ "enum": [true] }), json!(false), no),
        (json!({ "enum": [1] }), json!(1.0), yes),
        (json!({ "minimum": 1, "maximum": 2 }), json!(1), yes),
        (json!({ "minimum": 1, "maximum": 2 }), json!(2), yes),
        (json!({ "minimum": 1, "maximum": 2 }), json!(0.5), no),
        (json!({ "minimum": 1, "maximum": 2 }), json!(2.5), no),
        // all keywords have to be satisfied
        (json!({ "enum": [1, 3], "maximum": 2 }), json!(3), no),
        (json!({ "enum": [rational(50, 2)] }), rational(25, 1), yes),
        (
            json!({ "enum": [{ "numerator": 25 }] }),
            rational(25, 1),
            yes,
        ),
        (
            json!({ "minimum": rational(30000, 1001) }),
            rational(30, 1),
            yes,
        ),
        (
            json!({ "maximum": rational(30000, 1001) }),
            rational(30, 1),
            no,
        ),
        (
            json!({ "maximum": rational(u64::MAX, 1) }),
            rational(u64::MAX, 2),
            yes,
        ),
        // not comparable
        (json!({ "enum": ["1"] }), json!(1), None),
        (json!({ "maximum": 1 }), rational(1, 1), None),
        (json!({ "enum": [rational(1, 0)] }), rational(1, 1), None),
        (json!({ "enum": ["1"], "maximum": 1 }), json!(2), no),
    ] {
        assert_eq!(
            permits(constraint.clone(), value.clone()),
            expected,
            "{constraint} {value}"
        );
    }

    let nothing = ParameterConstraint::one_of(Vec::<ParameterValue>::new());
    assert_eq!(nothing.permits(&1.into()), no);
}

#[test]
fn media_types_are_not_case_sensitive() {
    let set = set(json!({
        "urn:x-nmos:cap:format:media_type": { "enum": ["audio/L24"] },
        "urn:x-nmos:cap:format:colorspace": { "enum": ["BT709"] }
    }));
    let stream = StreamParameters::new()
        .with(Parameter::MediaType, "AUDIO/l24")
        .with(Parameter::Colorspace, "bt709");
    assert_eq!(set.evaluate(&stream).violated, [Parameter::Colorspace]);
}

fn flow(attributes: Value) -> v1_3::Flow {
    let mut flow = json!({
        "id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
        "version": "0:0",
        "label": "",
        "description": "",
        "tags": {},
        "source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "parents": []
    });
    let attributes = attributes.as_object().unwrap().clone();
    flow.as_object_mut().unwrap().extend(attributes);
    IS_04.validate("flow", &flow).unwrap();
    serde_json::from_value(flow).unwrap()
}

fn as_json(stream: &StreamParameters) -> Value {
    let strip = |p: &Parameter| {
        p.as_str()
            .strip_prefix("urn:x-nmos:cap:")
            .unwrap()
            .to_owned()
    };
    let parameters = stream.iter().map(|(p, v)| (strip(p), json!(v)));
    Value::Object(parameters.collect())
}

fn source(format: &str, attributes: Value) -> v1_3::Source {
    let mut source = json!({
        "id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
        "version": "0:0",
        "label": "",
        "description": "",
        "tags": {},
        "caps": {},
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "parents": [],
        "clock_name": null,
        "grain_rate": { "numerator": 1000 },
        "format": format!("urn:x-nmos:format:{format}")
    });
    let attributes = attributes.as_object().unwrap().clone();
    source.as_object_mut().unwrap().extend(attributes);
    IS_04.validate("source", &source).unwrap();
    serde_json::from_value(source).unwrap()
}

fn sender(transport: &str) -> v1_3::Sender {
    let sender = json!({
        "id": "1f3ea8d2-2ea6-4a8b-8a5c-0c0c4c6a5e0d",
        "version": "0:0",
        "label": "",
        "description": "",
        "tags": {},
        "flow_id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
        "transport": format!("urn:x-nmos:transport:{transport}"),
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "manifest_href": null,
        "interface_bindings": [],
        "subscription": { "receiver_id": null, "active": true }
    });
    IS_04.validate("sender", &sender).unwrap();
    serde_json::from_value(sender).unwrap()
}

fn audio_source(channels: usize) -> v1_3::Source {
    source(
        "audio",
        json!({ "channels": vec![json!({ "label": "" }); channels] }),
    )
}

fn audio_flow(bit_depth: u32, sample_rate: u32) -> v1_3::Flow {
    flow(json!({
        "format": "urn:x-nmos:format:audio",
        "media_type": format!("audio/L{bit_depth}"),
        "sample_rate": { "numerator": sample_rate },
        "bit_depth": bit_depth
    }))
}

#[test]
fn audio_resources() {
    let source = source(
        "audio",
        json!({ "channels": [{ "label": "L" }, { "label": "R" }] }),
    );
    let flow = flow(json!({
        "format": "urn:x-nmos:format:audio",
        "media_type": "audio/L24",
        "sample_rate": { "numerator": 48000 },
        "bit_depth": 24
    }));
    let stream = StreamParameters::from(&source).merge(&flow);
    assert_eq!(
        as_json(&stream),
        json!({
            "format:media_type": "audio/L24",
            "format:grain_rate": { "numerator": 1000, "denominator": 1 },
            "format:channel_count": 2,
            "format:sample_rate": { "numerator": 48000, "denominator": 1 },
            "format:sample_depth": 24
        })
    );
    assert_eq!(constraint_sets("receiver-audio").matching(&stream).len(), 2);

    // same result for earlier versions
    let source: v1_2::Source =
        serde_json::from_value(serde_json::to_value(&source).unwrap()).unwrap();
    let flow: v1_2::Flow = serde_json::from_value(serde_json::to_value(&flow).unwrap()).unwrap();
    assert_eq!(StreamParameters::from(&source).merge(&flow), stream);
}

fn raw_video(components: &[(&str, u32, u32, u32)]) -> v1_3::Flow {
    let components: Vec<_> = components
        .iter()
        .map(|(name, width, height, depth)| {
            json!({ "name": name, "width": width, "height": height, "bit_depth": depth })
        })
        .collect();
    flow(json!({
        "format": "urn:x-nmos:format:video",
        "media_type": "video/raw",
        "grain_rate": { "numerator": 50 },
        "frame_width": 1920,
        "frame_height": 1080,
        "colorspace": "BT709",
        "component_range": "NARROW",
        "components": components
    }))
}

#[test]
fn video_resources() {
    let hd = [
        ("Y", 1920, 1080, 10),
        ("Cb", 960, 1080, 10),
        ("Cr", 960, 1080, 10),
    ];
    let stream = StreamParameters::from(&raw_video(&hd));
    assert_eq!(
        as_json(&stream),
        json!({
            "format:media_type": "video/raw",
            "format:grain_rate": { "numerator": 50, "denominator": 1 },
            "format:frame_width": 1920,
            "format:frame_height": 1080,
            // defaults according to IS-04
            "format:interlace_mode": "progressive",
            "format:transfer_characteristic": "SDR",
            "format:colorspace": "BT709",
            "format:component_range": "NARROW",
            "format:color_sampling": "YCbCr-4:2:2",
            "format:component_depth": 10
        })
    );
    let sets = constraint_sets("receiver-video-1080");
    assert_eq!(
        labels(&sets.matching(&stream)),
        ["1080p Format Group as per VSF TR-05:2018"]
    );
    assert!(sets.sets[1].evaluate(&stream).is_fully_satisfied());
    assert_eq!(
        sets.sets[0].evaluate(&stream).violated,
        [Parameter::GrainRate, Parameter::InterlaceMode]
    );
}

#[test]
fn color_sampling() {
    let (w, h) = (1920, 1080);
    for (components, sampling) in [
        (
            vec![("Y", w, h, 8), ("Cb", w, h, 8), ("Cr", w, h, 8)],
            Some("YCbCr-4:4:4"),
        ),
        // in any order
        (
            vec![
                ("Cr", w / 2, h / 2, 8),
                ("Y", w, h, 8),
                ("Cb", w / 2, h / 2, 8),
            ],
            Some("YCbCr-4:2:0"),
        ),
        (
            vec![("Y", w, h, 8), ("Cb", w / 4, h, 8), ("Cr", w / 4, h, 8)],
            Some("YCbCr-4:1:1"),
        ),
        (
            vec![("I", w, h, 8), ("Ct", w / 2, h, 8), ("Cp", w / 2, h, 8)],
            Some("ICtCp-4:2:2"),
        ),
        (
            vec![("R", w, h, 8), ("G", w, h, 8), ("B", w, h, 8)],
            Some("RGB"),
        ),
        (
            vec![
                ("R", w, h, 8),
                ("G", w, h, 8),
                ("B", w, h, 8),
                ("A", w, h, 8),
            ],
            Some("RGBA"),
        ),
        (
            vec![("Y", w, h, 8), ("Cb", w / 3, h, 8), ("Cr", w / 3, h, 8)],
            None,
        ),
        (
            vec![("Y", w, h, 8), ("Cb", w / 2, h, 8), ("Cr", w, h, 8)],
            None,
        ),
        (vec![("Y", w, h, 8)], None),
    ] {
        let stream = StreamParameters::from(&raw_video(&components));
        let expected = sampling.map(ParameterValue::from);
        assert_eq!(
            stream.get(&Parameter::ColorSampling),
            expected.as_ref(),
            "{components:?}"
        );
    }

    // a single value can't represent different bit depths
    let key = [
        ("R", w, h, 10),
        ("G", w, h, 10),
        ("B", w, h, 10),
        ("A", w, h, 8),
    ];
    let stream = StreamParameters::from(&raw_video(&key));
    assert_eq!(stream.get(&Parameter::ComponentDepth), None);
}

#[test]
fn compressed_video_and_sender() {
    let flow = flow(json!({
        "format": "urn:x-nmos:format:video",
        "media_type": "video/jxsv",
        "frame_width": 1920,
        "frame_height": 1080,
        "interlace_mode": "interlaced_tff",
        "colorspace": "BT2100",
        "transfer_characteristic": "PQ",
        "profile": "High444.12",
        "level": "2k-1",
        "sublevel": "Sublev3bpp",
        "bit_rate": 109000,
        "components": [
            { "name": "Y", "width": 1920, "height": 1080, "bit_depth": 10 },
            { "name": "Cb", "width": 960, "height": 1080, "bit_depth": 10 },
            { "name": "Cr", "width": 960, "height": 1080, "bit_depth": 10 }
        ]
    }));
    let sender: v1_3::Sender = serde_json::from_value(json!({
        "id": "1f3ea8d2-2ea6-4a8b-8a5c-0c0c4c6a5e0d",
        "version": "0:0",
        "label": "",
        "description": "",
        "tags": {},
        "flow_id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
        "transport": "urn:x-nmos:transport:rtp.mcast",
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "manifest_href": null,
        "interface_bindings": [],
        "subscription": { "receiver_id": null, "active": true },
        "bit_rate": 116000,
        "packet_transmission_mode": "codestream",
        "st2110_21_sender_type": "2110TPN",
        "hkep": false,
        "privacy": null
    }))
    .unwrap();
    let stream = StreamParameters::from(&flow).merge(&sender);
    assert_eq!(
        as_json(&stream),
        json!({
            "format:media_type": "video/jxsv",
            "format:frame_width": 1920,
            "format:frame_height": 1080,
            "format:interlace_mode": "interlaced_tff",
            "format:colorspace": "BT2100",
            "format:transfer_characteristic": "PQ",
            "format:color_sampling": "YCbCr-4:2:2",
            "format:component_depth": 10,
            "format:profile": "High444.12",
            "format:level": "2k-1",
            "format:sublevel": "Sublev3bpp",
            "format:bit_rate": 109000,
            "transport:bit_rate": 116000,
            "transport:packet_transmission_mode": "codestream",
            "transport:st2110_21_sender_type": "2110TPN",
            // `privacy` is ignored, since it is invalid
            "transport:hkep": false
        })
    );
}

#[test]
fn events() {
    let flow = flow(json!({
        "format": "urn:x-nmos:format:data",
        "media_type": "application/json",
        "event_type": "boolean"
    }));
    let expected =
        json!({ "format:media_type": "application/json", "format:event_type": "boolean" });
    assert_eq!(as_json(&StreamParameters::from(&flow)), expected);
}

/// The receiver accepts L24 and L16 at 48 kHz, with up to 16 channels at a packet time of 0.125 ms
/// or up to 8 channels at 1 ms.
#[test]
fn compatible_audio() {
    let receiver: v1_3::Receiver = serde_json::from_value(SPEC.example("receiver-audio")).unwrap();
    let check = |channels, packet_time: Option<&str>| {
        let mut additional = StreamParameters::new();
        if let Some(packet_time) = packet_time {
            additional.insert(Parameter::PacketTime, number(packet_time));
        }
        let (source, flow) = (audio_source(channels), audio_flow(24, 48000));
        let sender = sender("rtp.mcast");
        let result = receiver
            .check_compatibility(&source, &flow, &sender, additional.clone())
            .unwrap();

        // same result for earlier versions
        let v1_2_result = serde_json::from_value::<v1_2::Receiver>(json!(receiver))
            .unwrap()
            .check_compatibility(
                &serde_json::from_value(json!(source)).unwrap(),
                &serde_json::from_value(json!(flow)).unwrap(),
                &serde_json::from_value(json!(sender)).unwrap(),
                additional,
            )
            .unwrap();
        assert_eq!(v1_2_result, result);
        result
    };

    let result = check(8, Some("1"));
    assert!(result.is_compatible());
    assert_eq!((result.matching.len(), result.unknown.len()), (1, 0));

    let result = check(16, Some("1"));
    assert_eq!(result.mismatches, [Mismatch::ConstraintSets]);
    assert!(result.matching.is_empty());
    // the reasons are available
    let sets = receiver.caps.constraint_sets().unwrap().unwrap();
    let violated: Vec<_> = sets
        .sets
        .iter()
        .map(|s| s.evaluate(&result.stream).violated)
        .collect();
    assert_eq!(
        violated,
        [[Parameter::PacketTime], [Parameter::ChannelCount]]
    );

    let result = check(16, None);
    assert!(result.is_compatible());
    assert_eq!(
        (result.matching.len(), result.unknown),
        (1, vec![Parameter::PacketTime])
    );

    assert!(!check(17, None).is_compatible());
}

#[test]
fn all_mismatches_are_reported() {
    let mut receiver: v1_3::Receiver =
        serde_json::from_value(SPEC.example("receiver-video-1080")).unwrap();
    receiver.transport = "urn:x-nmos:transport:rtp.ucast".into();
    let result = receiver
        .check_compatibility(
            &audio_source(2),
            &audio_flow(24, 48000),
            &sender("rtp.mcast"),
            StreamParameters::new(),
        )
        .unwrap();
    let messages: Vec<_> = result.mismatches.iter().map(ToString::to_string).collect();
    // the grain rate is the only constrained parameter the audio source has in common with video
    assert_eq!(
        messages,
        [
            "the sender uses urn:x-nmos:transport:rtp.mcast, but the receiver requires \
            urn:x-nmos:transport:rtp.ucast",
            "the format of the flow is Audio, but the receiver requires Video",
            "the receiver doesn't accept the media type audio/L24",
            "the stream doesn't satisfy any of the receiver's constraint sets",
        ]
    );
}

#[test]
fn receiver_without_constraint_sets() {
    let mut receiver: v1_3::Receiver =
        serde_json::from_value(SPEC.example("receiver-audio")).unwrap();
    receiver.caps = v1_3::ReceiverCaps::default();
    let check = |receiver: &v1_3::Receiver| {
        receiver.check_compatibility(
            &audio_source(64),
            &audio_flow(16, 96000),
            &sender("rtp"),
            StreamParameters::new(),
        )
    };
    let result = check(&receiver).unwrap();
    assert!(result.is_compatible() && result.unknown.is_empty() && result.matching.is_empty());

    receiver.caps.media_types = Some(vec!["AUDIO/l16".into()]);
    assert!(check(&receiver).unwrap().is_compatible());

    // unlike none at all, an empty list is never satisfied
    let sets = ConstraintSets::default();
    receiver.caps.set_constraint_sets(&sets).unwrap();
    assert_eq!(
        check(&receiver).unwrap().mismatches,
        [Mismatch::ConstraintSets]
    );

    receiver.caps.extensions.remove("version");
    assert!(check(&receiver).is_err());
}

#[test]
fn compatible_event_types() {
    let mut receiver: v1_3::Receiver =
        serde_json::from_value(SPEC.example("receiver-audio")).unwrap();
    receiver.transport = "urn:x-nmos:transport:websocket".into();
    receiver.format = v1_3::Format::Data;
    receiver.caps = v1_3::ReceiverCaps {
        event_types: Some(vec![
            "boolean".to_owned(),
            "number/temperature/*".to_owned(),
        ]),
        ..Default::default()
    };
    let check = |receiver: &v1_3::Receiver, event_type: Option<&str>| {
        let mut attributes =
            json!({ "format": "urn:x-nmos:format:data", "media_type": "application/json" });
        if let Some(event_type) = event_type {
            attributes["event_type"] = json!(event_type);
        }
        let (source, flow) = (source("data", json!({})), flow(attributes));
        receiver
            .check_compatibility(
                &source,
                &flow,
                &sender("websocket"),
                StreamParameters::new(),
            )
            .unwrap()
    };
    assert!(check(&receiver, Some("boolean")).is_compatible());
    assert!(check(&receiver, Some("number/temperature/C")).is_compatible());
    let event_type = "number".to_owned();
    assert_eq!(
        check(&receiver, Some("number")).mismatches,
        [Mismatch::EventType { event_type }]
    );
    let result = check(&receiver, None);
    assert!(result.is_compatible());
    assert_eq!(result.unknown, [Parameter::EventType]);

    // wildcards are also supported by constraint sets
    let set = set(json!({ "urn:x-nmos:cap:format:event_type": { "enum": ["number/*"] } }));
    receiver.caps = v1_3::ReceiverCaps::default();
    let sets = ConstraintSets {
        sets: vec![set],
        ..Default::default()
    };
    receiver.caps.set_constraint_sets(&sets).unwrap();
    assert!(check(&receiver, Some("number/temperature/C")).is_compatible());
    assert!(!check(&receiver, Some("boolean")).is_compatible());
}
