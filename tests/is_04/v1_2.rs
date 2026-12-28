use crate::common::{RESOURCES, Spec, merge, round_trip_unchecked, string_set};
use nmos_rs::is_04::v1_2::{
    node_api::{self, ReceiverTarget},
    query_api::{self, DataGrain, Subscription, SubscriptionRequest},
    registration_api::{self, HealthResponse, RegistrationRequest},
    *,
};
use serde_json::{Value, json};

const SPEC: Spec = Spec("is-04/v1.2");

common_tests!(SPEC, nonconforming_examples: []);

/// A Query API may translate resources from a later version. The result doesn't necessarily conform
/// to the schema, but clients have to handle it.
#[test]
fn values_from_later_versions() {
    let sender = SPEC.example("nodeapi-senderid-get-200");
    let later = json!({ "manifest_href": null, "transport": "urn:x-nmos:transport:mqtt" });
    let sender = merge(sender, later);
    assert!(SPEC.validate("sender", &sender).is_err());
    let (sender, _) = round_trip_unchecked::<Sender>(sender);
    assert_eq!(sender.manifest_href, None);
    assert_eq!(sender.transport, Transport::Mqtt);
}

/// There is no dedicated type for JSON flows prior to v1.3.
#[test]
fn json_flow_is_a_generic_data_flow() {
    let flow = json!({
        "id": "b3bb5be7-9fe9-4324-a5bb-4c70e1084449",
        "version": "1441704616:587121295",
        "label": "",
        "description": "",
        "tags": {},
        "source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
        "device_id": "169feb2c-3fae-42a5-ae2e-f6f8cbce29cf",
        "parents": [],
        "format": "urn:x-nmos:format:data",
        "media_type": "application/json"
    });
    let flow: Flow = SPEC.round_trip("flow", flow);
    assert_eq!(flow.media_type(), &MediaType::Json);
    assert!(matches!(flow.details, FlowDetails::Data(_)));
}

#[test]
fn unavailable_chassis_id() {
    let mut node = SPEC.example("nodeapi-self-get-200");
    node["interfaces"][0]["chassis_id"] = Value::Null;
    let node: Node = SPEC.round_trip("node", node);
    assert_eq!(node.interfaces[0].chassis_id, None);
}

/// Attributes of later versions end up in the extensions.
#[test]
fn attributes_from_later_versions() {
    let mut node = SPEC.example("nodeapi-self-get-200");
    node["api"]["endpoints"][0]["authorization"] = json!(true);
    let node: Node = SPEC.round_trip("node", node);
    assert_eq!(node.api.endpoints[0].extensions["authorization"], true);
}
