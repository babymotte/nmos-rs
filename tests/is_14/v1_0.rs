use crate::{
    models::*,
    spec::{Spec, round_trip_unchecked, string_set},
};
use nmos_rs::is_14::v1_0::{classes::nc_bulk_properties_manager, *};
use nmos_rs::ms_05_02::v1_0::{
    NcClassDescriptor, NcDatatypeDescriptor, NcMethodId, NcMethodResult, NcMethodStatus,
    NcPropertyId,
    classes::{nc_block, nc_manager, nc_object},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::fmt::Debug;

const SPEC: Spec = Spec("is-14/v1.0");

/// Checks a list whose order is not significant.
fn check_constant(schema: &str, constant: &[&str], example: Value) {
    SPEC.validate(schema, &json!(constant)).unwrap();
    assert_eq!(string_set(example), string_set(json!(constant)));
}

/// Checks that a response and its value survive a round trip.
#[track_caller]
fn response<T: Serialize + DeserializeOwned + PartialEq + Debug>(schema: &str, json: Value) -> T {
    round_trip_unchecked::<T>(json["value"].clone());
    let result: NcMethodResult = SPEC.round_trip(schema, json);
    assert_eq!(result.status, NcMethodStatus::Ok);
    result.into_value().unwrap()
}

#[test]
fn all_examples() {
    for name in SPEC.example_names() {
        let json = SPEC.example(&name);
        match name.as_str() {
            "base-get-200" => check_constant("base", &BASE, json),
            "rolePath-get-200" => check_constant("rolePath", &OBJECT, json),
            "property-get-200" => check_constant("property", &PROPERTY, json),
            "rolePaths-base-get-200" => {
                let paths: Vec<ResourceListEntry<RolePath>> =
                    SPEC.round_trip("rolePaths-base", json);
                assert_eq!(paths.len(), 5);
                assert_eq!(
                    paths[2].0.0,
                    ["root", "example-controls", "example-control-01"]
                );
            }
            "methods-base-get-200" => {
                let ids: Vec<ResourceListEntry<NcMethodId>> = SPEC.round_trip("methods-base", json);
                assert_eq!(ids[1].0, NcMethodId::new(1, 2));
            }
            "properties-base-get-200" => {
                let ids: Vec<ResourceListEntry<NcPropertyId>> =
                    SPEC.round_trip("properties-base", json);
                assert_eq!(ids[5].0, nc_object::properties::USER_LABEL);
            }
            "class-descriptor-get-200" => {
                response::<NcClassDescriptor>("descriptor-get", json);
            }
            "property-descriptor-get-200" => {
                response::<NcDatatypeDescriptor>("property-descriptor", json);
            }
            "property-value-get-200" => {
                let value: String = response("property-value-get", json);
                assert_eq!(value, "this is the property value");
            }
            "property-value-put-request" => {
                let request: PropertyValueRequest =
                    SPEC.round_trip("property-value-put-request", json);
                assert_eq!(request, PropertyValueRequest::new(42));
            }
            "property-value-put-200" => {
                let result: NcMethodResult = SPEC.round_trip("property-value-put-response", json);
                assert_eq!(result, NcMethodResult::ok());
            }
            "method-patch-request" => {
                let request: MethodRequest = SPEC.round_trip("method-patch-request", json);
                let method = nc_object::Get {
                    id: nc_object::properties::USER_LABEL,
                };
                assert_eq!(request.arguments_of::<nc_object::Get>().unwrap(), method);
                assert_eq!(request, MethodRequest::new(&method).unwrap());
            }
            "method-patch-200" => {
                let value: String = response("method-patch-response", json);
                assert_eq!(value, "user label string");
            }
            "bulkProperties-get-200" => {
                let holder: NcBulkPropertiesHolder = response("bulkProperties-get-response", json);
                let properties = holder.values.iter().flat_map(|object| &object.values);
                assert!(properties.clone().count() > 0);
                assert!(properties.into_iter().all(|p| p.descriptor.is_some()));
            }
            "bulkProperties-get-no-descriptors-200" => {
                let holder: NcBulkPropertiesHolder = response("bulkProperties-get-response", json);
                let properties = holder.values.iter().flat_map(|object| &object.values);
                assert!(properties.clone().count() > 0);
                assert!(properties.into_iter().all(|p| p.descriptor.is_none()));
            }
            "bulkProperties-patch-request" => {
                check_bulk_request("bulkProperties-patch-request", json, NcRestoreMode::Modify);
            }
            "bulkProperties-put-request" => {
                check_bulk_request("bulkProperties-put-request", json, NcRestoreMode::Modify);
            }
            "bulkProperties-put-rebuild-request" => {
                check_bulk_request("bulkProperties-put-request", json, NcRestoreMode::Rebuild);
            }
            "bulkProperties-patch-200" => check_validation("bulkProperties-patch-response", json),
            "bulkProperties-put-200" | "bulkProperties-put-rebuild-200" => {
                check_validation("bulkProperties-put-response", json);
            }
            other => panic!("untested example: {other}"),
        }
    }
}

fn check_bulk_request(schema: &str, json: Value, mode: NcRestoreMode) {
    let request: BulkPropertiesRequest = SPEC.round_trip(schema, json);
    let data_set = request.arguments.data_set.clone();
    assert_eq!(data_set.values[0].path, ["root"]);
    assert_eq!(request, BulkPropertiesRequest::new(data_set, true, mode));
}

fn check_validation(schema: &str, json: Value) {
    let objects: Vec<NcObjectPropertiesSetValidation> = response(schema, json);
    let root = &objects[0];
    assert_eq!(root.path, ["root"]);
    assert_eq!(root.status, NcRestoreValidationStatus::Ok);
    assert_eq!(
        root.notices[0].notice_type,
        NcPropertyRestoreNoticeType::Warning
    );
}

#[test]
fn invalid_requests() {
    for json in [
        json!({}),
        json!({ "arguments": null }),
        json!({ "arguments": [] }),
    ] {
        SPEC.validate("method-patch-request", &json).unwrap_err();
        rejects::<MethodRequest>(json.clone());
        rejects::<BulkPropertiesRequest>(json);
    }
    SPEC.validate("property-value-put-request", &json!({}))
        .unwrap_err();
    rejects::<PropertyValueRequest>(json!({}));

    let arguments = SPEC.example("bulkProperties-put-request")["arguments"].clone();
    for name in ["dataSet", "recurse", "restoreMode"] {
        rejects::<BulkPropertiesRequest>(json!({ "arguments": without(arguments.clone(), name) }));
    }
}

#[test]
fn additional_attributes() {
    SPEC.round_trip::<PropertyValueRequest>(
        "property-value-put-request",
        json!({ "value": null, "x-vendor": 1 }),
    );
    SPEC.round_trip::<MethodRequest>(
        "method-patch-request",
        json!({ "arguments": {}, "x-vendor": 1 }),
    );
    let mut request = SPEC.example("bulkProperties-put-request");
    request["x-vendor"] = json!(1);
    request["arguments"]["x-vendor"] = json!(1);
    SPEC.round_trip::<BulkPropertiesRequest>("bulkProperties-put-request", request);
}

#[test]
fn errors() {
    let json = json!({ "status": 404, "errorMessage": "Not Found" });
    let result: NcMethodResult = SPEC.round_trip("ms05-error", json);
    assert_eq!(
        result,
        NcMethodResult::error(NcMethodStatus::BadOid, "Not Found")
    );
}

#[test]
fn query() {
    let query: BulkPropertiesQuery = serde_json::from_value(json!({})).unwrap();
    assert_eq!(query, BulkPropertiesQuery::default());
    assert!(query.recurse && query.include_descriptors);
    let (query, _) = round_trip_unchecked::<BulkPropertiesQuery>(
        json!({ "recurse": false, "includeDescriptors": true }),
    );
    assert!(!query.recurse && query.include_descriptors);
}

#[test]
fn role_paths() {
    let path = |roles: &[&str]| RolePath(roles.iter().map(|role| role.to_string()).collect());

    for (roles, string) in [
        (path(&["root"]), "root"),
        (path(&["root", "a-b_c~1"]), "root.a-b_c~1"),
        (path(&["root", "Input 1/2"]), "root.Input%201%2F2"),
        (path(&["root", "100%"]), "root.100%25"),
        (path(&["root", "%41"]), "root.%2541"),
        (path(&["root", "Töne?"]), "root.T%C3%B6ne%3F"),
    ] {
        assert_eq!(roles.to_string(), string);
        assert_eq!(string.parse(), Ok(roles));
    }

    // not encoded, or lower case digits
    for (string, roles) in [
        ("root.Input 1", path(&["root", "Input 1"])),
        ("root.Töne", path(&["root", "Töne"])),
        ("root.T%c3%b6ne", path(&["root", "Töne"])),
        ("root.100%", path(&["root", "100%"])),
        ("root.100%2", path(&["root", "100%2"])),
        ("root.%+1ü", path(&["root", "%+1ü"])),
    ] {
        assert_eq!(string.parse(), Ok(roles), "{string}");
    }

    for invalid in ["", ".", "root.", ".root", "root..a", "root.%FF"] {
        assert!(invalid.parse::<RolePath>().is_err(), "{invalid}");
    }
}

#[test]
fn list_entries() {
    for invalid in ["1p1", "1m1/", "1p1//", "/", ""] {
        assert!(
            invalid.parse::<ResourceListEntry<NcPropertyId>>().is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn models_are_supported() {
    for model in models("classes").into_values() {
        round_trip_unchecked::<NcClassDescriptor>(model);
    }
    for model in models("datatypes").into_values() {
        round_trip_unchecked::<NcDatatypeDescriptor>(model);
    }
}

#[test]
fn bulk_properties_manager() {
    use nc_bulk_properties_manager::*;

    let class = class(&CLASS_ID);
    assert_eq!(class.name, "NcBulkPropertiesManager");
    assert_eq!(class.fixed_role.as_deref(), Some(ROLE));
    assert_eq!(class.properties, []);
    assert!(CLASS_ID.is_or_derives_from(&nc_manager::CLASS_ID));

    let path = json!([nc_block::ROOT_ROLE]);
    let data_set = json!({ "validationFingerprint": null, "values": [] });
    let validation = "NcMethodResultObjectPropertiesSetValidation";
    let set = json!({ "dataSet": data_set, "path": path, "recurse": true, "restoreMode": 1 });
    let checked = [
        check_method::<GetPropertiesByPath>(
            CLASS_ID,
            "NcMethodResultBulkPropertiesHolder",
            json!({ "path": path, "recurse": true, "includeDescriptors": false }),
        ),
        check_method::<ValidateSetPropertiesByPath>(CLASS_ID, validation, set.clone()),
        check_method::<SetPropertiesByPath>(CLASS_ID, validation, set),
    ];
    assert_eq!(checked.len(), class.methods.len());
}

#[test]
fn enums() {
    check_enum::<NcRestoreMode>("NcRestoreMode");
    check_enum::<NcRestoreValidationStatus>("NcRestoreValidationStatus");
    check_enum::<NcPropertyRestoreNoticeType>("NcPropertyRestoreNoticeType");
}

#[test]
fn structs() {
    let id = json!({ "level": 1, "index": 6 });
    let property = json!({ "id": id, "descriptor": null, "value": null });
    check_struct::<NcPropertyHolder>("NcPropertyHolder", property.clone());
    let object = json!({
        "path": ["root"], "dependencyPaths": [["root", "a"]], "allowedMembersClasses": [[1, 2]],
        "values": [property], "isRebuildable": true
    });
    check_struct::<NcObjectPropertiesHolder>("NcObjectPropertiesHolder", object.clone());
    check_struct::<NcBulkPropertiesHolder>(
        "NcBulkPropertiesHolder",
        json!({ "validationFingerprint": null, "values": [object] }),
    );
    let notice = json!({ "id": id, "name": "userLabel", "noticeType": 400, "noticeMessage": "" });
    check_struct::<NcPropertyRestoreNotice>("NcPropertyRestoreNotice", notice.clone());
    check_struct::<NcObjectPropertiesSetValidation>(
        "NcObjectPropertiesSetValidation",
        json!({ "path": ["root"], "status": 400, "notices": [notice], "statusMessage": null }),
    );
}

#[test]
fn standard_descriptors() {
    check_class_descriptors(&[], class_descriptors());
    check_datatype_descriptors(&[], datatype_descriptors());
    check_references(class_descriptors(), datatype_descriptors());
}
