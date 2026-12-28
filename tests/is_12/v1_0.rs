use crate::spec::{Spec, round_trip_unchecked};
use nmos_rs::is_12::v1_0::*;
use nmos_rs::ms_05_02::v1_0::{
    Method, MethodError, NcClassId, NcDatatypeDetails, NcEventId, NcMethodResult, NcMethodStatus,
    NcPropertyChangeType, NcPropertyId,
    classes::{
        nc_block::{self, FindMembersByPath},
        nc_class_manager::{GetControlClass, GetDatatype},
        nc_object::{Get, Set, properties},
    },
};
use serde_json::{Value, json};

const SPEC: Spec = Spec("is-12/v1.0");

fn schema(message: &Message) -> &'static str {
    match message.message_type() {
        MessageType::Command => "command-message",
        MessageType::CommandResponse => "command-response-message",
        MessageType::Notification => "notification-message",
        MessageType::Subscription => "subscription-message",
        MessageType::SubscriptionResponse => "subscription-response-message",
        MessageType::Error => "error-message",
        other => panic!("{other:?}"),
    }
}

/// Verifies that a message survives a round trip and that it conforms to the schema of its type.
#[track_caller]
fn round_trip(json: Value) -> Message {
    let (message, output) = round_trip_unchecked::<Message>(json);
    SPEC.validate(schema(&message), &output).unwrap();
    message
}

/// Verifies that a message is rejected by both the schema and this crate.
#[track_caller]
fn rejects(schema: &str, json: Value) -> String {
    SPEC.validate(schema, &json).unwrap_err();
    serde_json::from_value::<Message>(json)
        .unwrap_err()
        .to_string()
}

fn command(name: &str) -> Command {
    match round_trip(SPEC.example(name)) {
        Message::Command { mut commands, .. } => commands.remove(0),
        other => panic!("{other:?}"),
    }
}

fn response(name: &str) -> CommandResponse {
    match round_trip(SPEC.example(name)) {
        Message::CommandResponse { mut responses, .. } => responses.remove(0),
        other => panic!("{other:?}"),
    }
}

#[test]
fn all_examples() {
    let names = SPEC.example_names();
    assert_eq!(names.len(), 18);
    for name in names {
        round_trip(SPEC.example(&name));
    }
}

#[test]
fn set_property() {
    let command = command("sending-commands-1");
    let method = Set {
        id: properties::USER_LABEL,
        value: json!("My new label"),
    };
    assert_eq!(command.method_id, Set::ID);
    assert_eq!(command.arguments_of::<Set>().unwrap(), method);
    assert_eq!(command, Command::new(2, 7777, &method).unwrap());

    let response = response("sending-commands-2");
    assert_eq!(response, CommandResponse::new(2, NcMethodResult::ok()));
    response.result_of::<Set>().unwrap();
}

#[test]
fn get_property() {
    let command = command("sending-commands-3");
    let method = Get {
        id: properties::CLASS_ID,
    };
    assert_eq!(command, Command::new(2, 7777, &method).unwrap());

    let response = response("sending-commands-4");
    let class_id: NcClassId = response.result.into_value().unwrap();
    assert_eq!(class_id.fields(), [1, 7, 1]);
}

#[test]
fn find_members() {
    let command = command("exploring-the-device-model-3");
    let method = FindMembersByPath {
        path: vec!["receivers".into(), "monitor-01".into()],
    };
    assert_eq!(
        command,
        Command::new(4, nc_block::ROOT_OID, &method).unwrap()
    );

    let members = response("exploring-the-device-model-4")
        .result_of::<FindMembersByPath>()
        .unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].oid, 11);
}

#[test]
fn discover_definitions() {
    let method: GetControlClass = command("class-definition-discovery-1")
        .arguments_of()
        .unwrap();
    assert!(method.include_inherited);
    let class = response("class-definition-discovery-2")
        .result_of::<GetControlClass>()
        .unwrap();
    assert_eq!(class.class_id, method.class_id);
    assert_eq!(class.name, "NcReceiverMonitor");

    let method: GetDatatype = command("data-type-definition-discovery-1")
        .arguments_of()
        .unwrap();
    let datatype = response("data-type-definition-discovery-2")
        .result_of::<GetDatatype>()
        .unwrap();
    assert_eq!(datatype.name, method.name);
    let NcDatatypeDetails::Enum { items } = datatype.details else {
        panic!("{datatype:?}");
    };
    assert_eq!(items.len(), 4);
}

#[test]
fn subscriptions() {
    assert_eq!(
        round_trip(SPEC.example("subscribing-to-events-1")),
        Message::subscription([1, 100, 111, 98119])
    );
    assert_eq!(
        round_trip(SPEC.example("subscribing-to-events-2")),
        Message::subscription_response([1, 100, 98119])
    );
    assert_eq!(
        round_trip(SPEC.example("subscribing-to-events-3")),
        Message::subscription([])
    );
}

#[test]
fn notification() {
    let message = round_trip(SPEC.example("subscribing-to-events-5"));
    let Message::Notification { notifications, .. } = &message else {
        panic!("{message:?}");
    };
    let notification = &notifications[0];
    assert_eq!(notification.event_id, NcEventId::new(1, 1));
    assert_eq!(notification.event_data.property_id, NcPropertyId::new(1, 6));
    assert_eq!(
        notification.event_data.change_type,
        NcPropertyChangeType::ValueChanged
    );
    let event_data = notification.event_data.clone();
    assert_eq!(
        message,
        Message::notification([Notification::property_changed(98119, event_data)])
    );
}

#[test]
fn errors() {
    let message = round_trip(json!({ "messageType": 5, "status": 400, "errorMessage": "no JSON" }));
    assert_eq!(
        message,
        Message::error(NcMethodStatus::BadCommandFormat, "no JSON")
    );

    let message = round_trip(json!({
        "messageType": 1,
        "responses": [{ "handle": 1, "result": { "status": 501, "errorMessage": "nope" } }]
    }));
    let result = NcMethodResult::error(NcMethodStatus::MethodNotImplemented, "nope");
    let response = CommandResponse::new(1, result);
    assert_eq!(message, Message::command_response([response.clone()]));
    assert!(matches!(
        response.result_of::<Get>(),
        Err(MethodError::Failed {
            status: NcMethodStatus::MethodNotImplemented,
            ..
        })
    ));
}

#[test]
fn additional_attributes() {
    let id = json!({ "level": 1, "index": 1 });
    for mut json in [
        json!({ "messageType": 0, "commands": [{ "handle": 1, "oid": 1, "methodId": id, "x": 1 }] }),
        json!({ "messageType": 1, "responses": [
            { "handle": 1, "result": { "status": 200, "x": 1 }, "x": 1 }
        ] }),
        json!({ "messageType": 2, "notifications": [{ "oid": 1, "eventId": id, "eventData": {
            "propertyId": id, "changeType": 0, "value": 1, "sequenceItemIndex": null, "x": 1
        }, "x": 1 }] }),
        json!({ "messageType": 3, "subscriptions": [] }),
        json!({ "messageType": 4, "subscriptions": [] }),
        json!({ "messageType": 5, "status": 500, "errorMessage": "" }),
    ] {
        json["x-vendor"] = json!({ "a": null });
        // attributes of other types of messages are not special
        if json["messageType"] != 5 {
            json["status"] = json!("a");
        }
        round_trip(json);
    }
}

#[test]
fn missing_arguments() {
    let message = round_trip(json!({
        "messageType": 0,
        "commands": [{ "handle": 1, "oid": 1, "methodId": { "level": 1, "index": 1 } }]
    }));
    let Message::Command { commands, .. } = message else {
        panic!("{message:?}");
    };
    assert_eq!(commands[0].arguments, None);
    commands[0].arguments_of::<Get>().unwrap_err();
}

#[test]
fn invalid_messages() {
    let id = json!({ "level": 1, "index": 1 });
    assert_eq!(
        rejects("base-message", json!({ "commands": [] })),
        "missing field `messageType`"
    );
    assert_eq!(
        rejects("base-message", json!({ "messageType": 6 })),
        "unknown type of message: 6"
    );
    for (schema, json) in [
        ("command-message", json!({ "messageType": 0 })),
        (
            "command-message",
            json!({ "messageType": 0, "commands": {} }),
        ),
        (
            "command-message",
            json!({ "messageType": 0, "commands": [{ "oid": 1, "methodId": id }] }),
        ),
        (
            "command-message",
            json!({ "messageType": 0, "commands": [{ "handle": 65536, "oid": 1, "methodId": id }] }),
        ),
        (
            "command-message",
            json!({ "messageType": 0, "commands": [
                { "handle": 1, "oid": 1, "methodId": id, "arguments": null }
            ] }),
        ),
        (
            "command-response-message",
            json!({ "messageType": 1, "responses": [{ "handle": 1, "result": { "value": 1 } }] }),
        ),
        (
            "command-response-message",
            json!({ "messageType": 1, "responses": [
                { "handle": 1, "result": { "status": 400, "errorMessage": null } }
            ] }),
        ),
        (
            "notification-message",
            json!({ "messageType": 2, "notifications": [{ "oid": 1, "eventId": id, "eventData": {
                "propertyId": id, "changeType": 0, "value": 1
            } }] }),
        ),
        (
            "subscription-message",
            json!({ "messageType": 3, "subscriptions": ["1"] }),
        ),
        ("subscription-response-message", json!({ "messageType": 4 })),
        ("error-message", json!({ "messageType": 5, "status": 500 })),
    ] {
        rejects(schema, json);
    }
}
