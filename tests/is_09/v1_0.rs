use crate::spec::{Spec, string_set};
use nmos_rs::is_09::v1_0::*;
use serde_json::{Value, json};

const SPEC: Spec = Spec("is-09/v1.0");

fn global(attributes: Value) -> Value {
    let mut global = SPEC.example("global-get-200");
    for (name, value) in attributes.as_object().unwrap() {
        global[name] = value.clone();
    }
    global
}

#[test]
fn all_examples() {
    for name in SPEC.example_names() {
        let json = SPEC.example(&name);
        match name.as_str() {
            "base-get-200" => {
                SPEC.validate("base", &json!(BASE)).unwrap();
                assert_eq!(string_set(json), string_set(json!(BASE)));
            }
            "global-get-200" => {
                let global: Global = SPEC.round_trip("global", json);
                assert_eq!(global.core.label, "ZBQ System");
                assert_eq!(global.is04.heartbeat_interval, 8);
                assert_eq!(global.ptp.announce_receipt_timeout, 2);
                assert_eq!(global.ptp.domain_number, 57);
                assert_eq!(global.syslogv2_address(), Some(("biglogger.ebu.ch", 3477)));
                assert_eq!(global.syslog_address(), None);
            }
            _ => panic!("example {name} is not tested"),
        }
    }
}

#[test]
fn syslog_servers() {
    for (server, address, address_v2) in [
        (
            json!({ "hostname": "::1" }),
            Some(("::1", 514)),
            Some(("::1", 6514)),
        ),
        (
            json!({ "hostname": "a", "port": 1 }),
            Some(("a", 1)),
            Some(("a", 1)),
        ),
        // permitted by the schema, but useless
        (json!({ "port": 1 }), None, None),
        (json!({}), None, None),
    ] {
        let json = global(json!({ "syslog": server, "syslogv2": server }));
        let global: Global = SPEC.round_trip("global", json);
        assert_eq!(global.syslog_address(), address);
        assert_eq!(global.syslogv2_address(), address_v2);
    }
}

#[test]
fn extensions_are_preserved() {
    let json = global(json!({
        "is04": { "heartbeat_interval": 5, "x": 1 },
        "ptp": { "announce_receipt_timeout": 3, "domain_number": 0, "x": 2 },
        "syslog": { "x": 3 },
        "x": 4
    }));
    let global: Global = SPEC.round_trip("global", json);
    assert_eq!(global.is04.extensions["x"], 1);
    assert_eq!(global.ptp.extensions["x"], 2);
    assert_eq!(global.syslog.unwrap().extensions["x"], 3);
    assert_eq!(global.extensions.len(), 1);
}

#[test]
fn invalid() {
    let rejected = |json: Value| {
        assert!(SPEC.validate("global", &json).is_err(), "{json}");
        assert!(
            serde_json::from_value::<Global>(json.clone()).is_err(),
            "{json}"
        );
    };
    for name in [
        "id",
        "version",
        "label",
        "description",
        "tags",
        "is04",
        "ptp",
    ] {
        let mut json = global(json!({}));
        json.as_object_mut().unwrap().remove(name);
        rejected(json);
    }
    for attributes in [
        json!({ "is04": {} }),
        json!({ "ptp": { "domain_number": 0 } }),
        json!({ "ptp": { "announce_receipt_timeout": 3 } }),
        json!({ "ptp": { "announce_receipt_timeout": 3, "domain_number": -1 } }),
        json!({ "syslog": null }),
        json!({ "syslogv2": { "hostname": null } }),
        json!({ "syslogv2": { "port": 65536 } }),
    ] {
        rejected(global(attributes));
    }
}

#[test]
fn default_heartbeat_interval() {
    let schema = SPEC.schema("global");
    let is04 = &schema["allOf"][1]["properties"]["is04"]["properties"];
    let default = Is04::default().heartbeat_interval;
    assert_eq!(is04["heartbeat_interval"]["default"], default);
}
