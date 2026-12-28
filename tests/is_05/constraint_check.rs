use crate::common::Spec;
use nmos_rs::is_05::{v1_0, v1_2::*};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const SPEC: Spec = Spec("is-05/v1.2");

fn check_receiver(constraints: Value, params: Value) -> Result<(), ConstraintError> {
    let constraints: Constraints = serde_json::from_value(constraints).unwrap();
    let patch = json!({ "transport_params": params });
    let result = serde_json::from_value::<ReceiverPatch>(patch.clone())
        .unwrap()
        .check_constraints(&constraints);
    // v1.0 has its own type
    let patch: v1_0::ReceiverPatch = serde_json::from_value(patch).unwrap();
    assert_eq!(patch.check_constraints(&constraints), result);
    result
}

fn check_sender(constraints: Value, params: Value) -> Result<(), ConstraintError> {
    let constraints: Constraints = serde_json::from_value(constraints).unwrap();
    let patch = json!({ "transport_params": params });
    let patch: SenderPatch = serde_json::from_value(patch).unwrap();
    patch.check_constraints(&constraints)
}

/// Checks a single value and returns the message in case of an error.
fn check_value(constraint: Value, value: Value) -> Result<(), String> {
    let constraint: Constraint = serde_json::from_value(constraint).unwrap();
    constraint.check(&value).map_err(|e| e.to_string())
}

#[test]
fn example_constraints() {
    let constraints = SPEC.example("receiver-constraints-get-200");
    for valid in [
        json!({}),
        json!({ "interface_ip": "192.168.7.2", "destination_port": 5000 }),
        json!({ "interface_ip": "auto", "destination_port": "auto", "source_ip": null }),
    ] {
        assert_eq!(check_receiver(constraints.clone(), json!([valid])), Ok(()));
    }

    let error = |params| {
        check_receiver(constraints.clone(), json!([params]))
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        error(json!({ "destination_port": 80 })),
        "leg 0: `destination_port` is 80, but the minimum is 5000"
    );
    assert_eq!(
        error(json!({ "destination_port": 49151 })),
        "leg 0: `destination_port` is 49151, but the maximum is 49150"
    );
    assert_eq!(
        error(json!({ "fec_mode": "3D" })),
        r#"leg 0: `fec_mode` is "3D", but has to be one of ["1D","2D"]"#
    );
    assert_eq!(
        error(json!({ "destinaton_port": 5004 })),
        "leg 0: `destinaton_port` is not supported"
    );
}

#[test]
fn legs() {
    let constraints = SPEC.example("receiver-constraints-get-200-2022-7");
    assert_eq!(check_receiver(constraints.clone(), json!([{}, {}])), Ok(()));
    assert_eq!(
        check_receiver(constraints.clone(), json!([{}])),
        Err(ConstraintError::LegCount {
            expected: 2,
            actual: 1
        })
    );
    // every leg has its own constraints
    let error = check_receiver(constraints, json!([{}, { "destination_port": 1 }]));
    assert!(matches!(
        error,
        Err(ConstraintError::Violation { leg: 1, .. })
    ));
}

#[test]
fn nothing_to_check() {
    let patch: SenderPatch = SenderPatch::default();
    assert_eq!(patch.check_constraints(&[]), Ok(()));
}

/// Typed IP addresses are normalized, which must not make a difference.
#[test]
fn ip_addresses_are_compared_by_value() {
    let constraints = SPEC.example("receiver-constraints-get-200");
    let constraints: Constraints = serde_json::from_value(constraints).unwrap();
    let check = |ip: &str| {
        let leg = RtpReceiverParams {
            interface_ip: Some(AutoOr::Value(ip.parse().unwrap())),
            ..Default::default()
        };
        let patch = ReceiverPatch {
            transport_params: Some(vec![leg]),
            ..Default::default()
        };
        patch.check_constraints(&constraints)
    };
    assert_eq!(check("2001:db8:85a3::8a2e:370:7334"), Ok(()));
    assert!(check("2001:db8:85a3::8a2e:370:7335").is_err());
}

#[test]
fn auto_is_an_ordinary_value_if_not_supported() {
    let topics = json!([{ "broker_topic": { "enum": ["a"] } }]);
    let auto = json!([{ "broker_topic": "auto" }]);
    assert!(check_sender(topics.clone(), auto.clone()).is_err());
    assert!(check_receiver(topics, auto).is_err());

    // depends on whether it is a sender or receiver
    let uris = json!([{ "connection_uri": { "enum": ["ws://a"] } }]);
    let auto = json!([{ "connection_uri": "auto" }]);
    assert_eq!(check_sender(uris.clone(), auto.clone()), Ok(()));
    assert!(check_receiver(uris, auto).is_err());

    // not known, therefore accepted
    let external = json!([{ "ext_a": { "enum": [1] } }]);
    assert_eq!(check_sender(external, json!([{ "ext_a": "auto" }])), Ok(()));
}

/// Verifies for all parameters that `auto` is accepted if and only if the schemas permit it. The
/// topics are the exception, as they may be any string.
#[test]
fn support_of_auto_matches_schemas() {
    let mut tested = BTreeSet::new();
    for transport in ["rtp", "mqtt", "websocket"] {
        for kind in ["sender", "receiver"] {
            let schema = format!("{kind}_transport_params_{transport}");
            for parameter in SPEC.schema(&schema)["properties"]
                .as_object()
                .unwrap()
                .keys()
            {
                let params = json!({ parameter: "auto" });
                let supported =
                    SPEC.validate(&schema, &params).is_ok() && !parameter.ends_with("_topic");
                let constraints = json!([{ parameter: { "enum": ["something else"] } }]);
                let result = match kind {
                    "sender" => check_sender(constraints, json!([params])),
                    _ => check_receiver(constraints, json!([params])),
                };
                assert_eq!(result.is_ok(), supported, "{schema}: {parameter}");
                tested.insert(parameter.clone());
            }
        }
    }
    assert!(tested.len() > 20);
}

#[test]
fn numbers() {
    assert!(check_value(json!({ "minimum": 5, "maximum": 5 }), json!(5)).is_ok());
    assert!(check_value(json!({ "minimum": 5.0, "maximum": 5.5 }), json!(5)).is_ok());
    assert!(check_value(json!({ "minimum": 5.5 }), json!(5)).is_err());
    assert!(check_value(json!({ "minimum": -1 }), json!(-2)).is_err());
    assert!(check_value(json!({ "enum": [5.0] }), json!(5)).is_ok());
    // not distinguishable as f64
    let max = json!({ "maximum": u64::MAX - 1 });
    assert!(check_value(max, json!(u64::MAX)).is_err());
    // only applies to numbers, as in JSON schema
    assert!(check_value(json!({ "minimum": 5 }), json!(null)).is_ok());
}

#[test]
fn enumerations() {
    let constraint = json!({ "enum": ["a", 1, false, null] });
    for valid in [json!("a"), json!(1), json!(false), json!(null)] {
        assert!(check_value(constraint.clone(), valid).is_ok());
    }
    for invalid in [json!("A"), json!("1"), json!(true), json!(0)] {
        assert!(check_value(constraint.clone(), invalid).is_err());
    }
}

#[test]
fn patterns() {
    let multicast = json!({ "pattern": r"^239\." });
    assert!(check_value(multicast.clone(), json!("239.0.0.1")).is_ok());
    assert_eq!(
        check_value(multicast.clone(), json!("232.239.0.1")).unwrap_err(),
        r#"is "232.239.0.1", but has to match the pattern "^239\\.""#
    );
    // only applies to strings, as in JSON schema
    assert!(check_value(multicast, json!(null)).is_ok());
    // not anchored, as in JSON schema
    assert!(check_value(json!({ "pattern": "b" }), json!("abc")).is_ok());

    for unsupported in ["(", "(?!a)b"] {
        let constraint: Constraint =
            serde_json::from_value(json!({ "pattern": unsupported })).unwrap();
        assert_eq!(
            constraint.check(&json!("b")),
            Err(Violation::UnsupportedPattern {
                pattern: unsupported.into()
            })
        );
    }
}
