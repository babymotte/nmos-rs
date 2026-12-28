use crate::common::{RESOURCES, Spec, merge, round_trip_unchecked, string_set};
use nmos_rs::is_04::v1_0::{
    node_api::{self, ReceiverTarget},
    query_api::{self, DataGrain, Subscription, SubscriptionRequest},
    registration_api::{self, HealthResponse, RegistrationRequest},
    *,
};
use serde_json::{Value, json};

const SPEC: Spec = Spec("is-04/v1.0");

common_tests!(SPEC, nonconforming_examples: [("nodeapi-receivertarget-put-200", "nodeapi-receiver-target"), ("nodeapi-receivertarget-put-request", "nodeapi-receiver-target")]);

/// A Query API may translate resources from a later version. The result doesn't necessarily conform
/// to the schema, but clients have to handle it.
#[test]
fn values_from_later_versions() {
    let sender = SPEC.example("nodeapi-senderid-get-200");
    let later =
        json!({ "flow_id": null, "manifest_href": null, "transport": "urn:x-nmos:transport:mqtt" });
    let sender = merge(sender, later);
    assert!(SPEC.validate("sender", &sender).is_err());
    let (sender, _) = round_trip_unchecked::<Sender>(sender);
    assert_eq!(sender.manifest_href, None);
    assert_eq!(sender.transport, Transport::Mqtt);
    assert_eq!(sender.flow_id, None);

    for (schema, name) in [
        ("source", "nodeapi-sourceid-get-200"),
        ("flow", "nodeapi-flowid-get-200"),
    ] {
        let mux = json!({ "format": "urn:x-nmos:format:mux" });
        let resource = merge(SPEC.example(name), mux);
        assert!(SPEC.validate(schema, &resource).is_err());
        round_trip_unchecked::<Resource>(resource);
    }
}

#[test]
fn optional_attributes() {
    let mut sender = SPEC.example("nodeapi-senderid-get-200");
    sender.as_object_mut().unwrap().remove("tags");
    let sender: Sender = SPEC.round_trip("sender", sender);
    assert_eq!(sender.tags, None);

    let receiver = SPEC.example("nodeapi-receiverid-get-200");
    let receiver = merge(receiver, json!({ "subscription": {} }));
    let receiver: Receiver = serde_json::from_value(receiver).unwrap();
    assert_eq!(receiver.subscription.sender_id, None);
    let output = serde_json::to_value(receiver).unwrap();
    SPEC.validate("receiver", &output).unwrap();
}
