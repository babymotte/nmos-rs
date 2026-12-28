use crate::common::{Spec, add_requested_time, check_typed_params, receiver_patch, string_set};
use nmos_rs::is_05::v1_2::*;
use serde_json::json;

const SPEC: Spec = Spec("is-05/v1.2");

common_tests!(
    SPEC,
    [
        ("base-get-200", "connectionapi-base", &BASE),
        ("bulk-base-get-200", "connectionapi-bulk", &BULK),
        ("single-root", "connectionapi-single", &SINGLE),
        ("sender-resource-get-200", "connectionapi-sender", &SENDER),
        (
            "receiver-resource-get-200",
            "connectionapi-receiver",
            &RECEIVER
        ),
    ]
);

#[test]
fn external_params() {
    let params = json!({
        "connection_uri": "ws://example.com/events",
        "connection_authorization": "auto",
        "ext_is_07_source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
        "ext_number": 1.5
    });
    let patch: ReceiverPatch<WebSocketReceiverParams> =
        SPEC.round_trip("receiver-stage-schema", receiver_patch(params));
    let leg = &patch.transport_params.unwrap()[0];
    assert_eq!(leg.connection_authorization, Some(AutoOr::Auto));
    assert_eq!(leg.external["ext_number"], 1.5);
    assert_eq!(leg.external.len(), 2);
}

#[test]
fn mqtt_params() {
    let params = json!({
        "destination_host": "auto",
        "destination_port": 8883,
        "broker_protocol": "secure-mqtt",
        "broker_authorization": true,
        "broker_topic": null
    });
    let patch: SenderPatch<MqttSenderParams> = SPEC.round_trip(
        "sender-stage-schema",
        json!({ "transport_params": [params] }),
    );
    let leg = &patch.transport_params.unwrap()[0];
    assert_eq!(leg.destination_host, Some(Some(AutoOr::Auto)));
    assert_eq!(leg.broker_protocol, Some(BrokerProtocol::SecureMqtt.into()));
    assert_eq!(leg.broker_authorization, Some(true.into()));
    assert_eq!(leg.broker_topic, Some(None));
    assert_eq!(leg.connection_status_broker_topic, None);
}

#[test]
fn transport_file_has_to_be_complete() {
    let patch = json!({ "transport_file": { "data": null } });
    assert!(SPEC.validate("receiver-stage-schema", &patch).is_err());
    assert!(serde_json::from_value::<ReceiverPatch>(patch).is_err());
}

#[test]
fn other_transports() {
    let params = json!({ "ndi_source": "Camera 1", "port": 5961, "enabled": true, "x": null });
    let patch: ReceiverPatch =
        SPEC.round_trip("receiver-stage-schema", receiver_patch(params.clone()));
    let params = params.as_object().unwrap();
    assert_eq!(&patch.transport_params.as_ref().unwrap()[0], params);
    assert!(patch.convert_params::<RtpReceiverParams>().is_err());
}
