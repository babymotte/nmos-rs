use crate::spec::round_trip_unchecked;
use nmos_rs::ms_05_02::v1_0::{classes::*, *};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Debug,
    fs,
    path::PathBuf,
};

const NMOS_ID: &str = "8a7bb1c1-4a82-4fd9-a4fb-96f68f560831";

/// The models published by AMWA by file name.
fn models(kind: &str) -> BTreeMap<String, Value> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/ms-05-02/v1.0/models")
        .join(kind);
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let contents = fs::read_to_string(&path).unwrap();
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            (name, serde_json::from_str(&contents).unwrap())
        })
        .collect()
}

fn class(id: &NcClassId) -> NcClassDescriptor {
    serde_json::from_value(models("classes")[&id.to_string()].clone()).unwrap()
}

fn datatype(name: &str) -> NcDatatypeDescriptor {
    serde_json::from_value(models("datatypes")[name].clone()).unwrap()
}

/// The names of all fields of a struct, including inherited ones.
fn fields(name: &str) -> BTreeSet<String> {
    let NcDatatypeDetails::Struct {
        fields: own,
        parent_type,
    } = datatype(name).details
    else {
        panic!("{name} is not a struct");
    };
    let mut names: BTreeSet<_> = own.into_iter().map(|field| field.name).collect();
    if let Some(parent) = parent_type {
        names.extend(fields(&parent));
    }
    names
}

fn keys(value: &Value) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

fn with(mut value: Value, name: &str, attribute: Value) -> Value {
    value[name] = attribute;
    value
}

fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().unwrap().remove(name).unwrap();
    value
}

fn rejects<T: DeserializeOwned + Debug>(value: Value) -> String {
    serde_json::from_value::<T>(value).unwrap_err().to_string()
}

#[test]
fn class_models() {
    let models = models("classes");
    assert_eq!(models.len(), 6);
    for (name, model) in models {
        let (class, _) = round_trip_unchecked::<NcClassDescriptor>(model);
        assert_eq!(class.class_id.to_string(), name);
        assert_eq!(class.extensions.len(), 0);
        for property in &class.properties {
            assert_eq!(usize::from(property.id.level), class.class_id.level());
            assert_eq!(property.extensions.len(), 0);
        }
        for method in &class.methods {
            assert_eq!(method.extensions.len(), 0);
            assert!(method.parameters.iter().all(|p| p.extensions.is_empty()));
        }
        assert!(class.events.iter().all(|e| e.extensions.is_empty()));
    }
}

#[test]
fn datatype_models() {
    let models = models("datatypes");
    assert!(models.len() > 50);
    for (name, model) in models {
        let (datatype, _) = round_trip_unchecked::<NcDatatypeDescriptor>(model);
        assert_eq!(datatype.name, name);
        assert_eq!(datatype.extensions.len(), 0);
        match datatype.details {
            NcDatatypeDetails::Struct { fields, .. } => {
                assert!(fields.iter().all(|field| field.extensions.is_empty()));
            }
            NcDatatypeDetails::Enum { items } => {
                assert!(items.iter().all(|item| item.extensions.is_empty()));
            }
            _ => {}
        }
    }
}

#[test]
fn class_ids_and_roles() {
    for (id, name, role) in [
        (nc_object::CLASS_ID, "NcObject", None),
        (nc_block::CLASS_ID, "NcBlock", None),
        (nc_worker::CLASS_ID, "NcWorker", None),
        (nc_manager::CLASS_ID, "NcManager", None),
        (
            nc_device_manager::CLASS_ID,
            "NcDeviceManager",
            Some(nc_device_manager::ROLE),
        ),
        (
            nc_class_manager::CLASS_ID,
            "NcClassManager",
            Some(nc_class_manager::ROLE),
        ),
    ] {
        let class = class(&id);
        assert_eq!(class.name, name);
        assert_eq!(class.fixed_role.as_deref(), role);
    }
}

/// Compares constants with the properties of a class, given in the same order.
macro_rules! check_properties {
    ($class:ident: $($constant:ident,)*) => {
        let expected: Vec<_> = class(&$class::CLASS_ID)
            .properties
            .into_iter()
            .map(|property| (property.name.to_lowercase(), property.id))
            .collect();
        let actual: Vec<(String, NcPropertyId)> = vec![$((
            stringify!($constant).replace('_', "").to_lowercase(),
            $class::properties::$constant,
        ),)*];
        assert_eq!(actual, expected);
    };
}

#[test]
fn properties() {
    check_properties!(nc_object: CLASS_ID, OID, CONSTANT_OID, OWNER, ROLE, USER_LABEL, TOUCHPOINTS,
        RUNTIME_PROPERTY_CONSTRAINTS,);
    check_properties!(nc_block: ENABLED, MEMBERS,);
    check_properties!(nc_worker: ENABLED,);
    check_properties!(nc_device_manager: NC_VERSION, MANUFACTURER, PRODUCT, SERIAL_NUMBER,
        USER_INVENTORY_CODE, DEVICE_NAME, DEVICE_ROLE, OPERATIONAL_STATE, RESET_CAUSE, MESSAGE,);
    check_properties!(nc_class_manager: CONTROL_CLASSES, DATATYPES,);
    assert_eq!(class(&nc_manager::CLASS_ID).properties, []);
}

#[test]
fn events() {
    let events = class(&nc_object::CLASS_ID).events;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].id, nc_object::events::PROPERTY_CHANGED);
    assert_eq!(events[0].event_datatype, "NcPropertyChangedEventData");
    for (id, model) in models("classes") {
        assert!(id == "1" || model["events"] == json!([]));
    }
}

/// Compares the method with the model and returns its name.
#[track_caller]
fn check_method<M: Method + PartialEq + Debug>(
    class_id: NcClassId,
    result_datatype: &str,
    arguments: Value,
) -> String {
    let method = class(&class_id)
        .methods
        .into_iter()
        .find(|method| method.id == M::ID)
        .unwrap();
    let parameters: BTreeSet<_> = method.parameters.into_iter().map(|p| p.name).collect();
    assert_eq!(keys(&arguments), parameters);
    round_trip_unchecked::<M>(arguments.clone());
    for name in parameters {
        rejects::<M>(without(arguments.clone(), &name));
    }
    assert_eq!(method.result_datatype, result_datatype);
    let type_name = std::any::type_name::<M>().rsplit("::").next().unwrap();
    assert_eq!(method.name, type_name);
    method.name
}

#[test]
fn methods() {
    let id = json!({ "level": 1, "index": 6 });
    let result = "NcMethodResult";
    let property_value = "NcMethodResultPropertyValue";
    let members = "NcMethodResultBlockMemberDescriptors";
    let object = nc_object::CLASS_ID;
    let block = nc_block::CLASS_ID;
    let manager = nc_class_manager::CLASS_ID;

    let checked = [
        check_method::<nc_object::Get>(object.clone(), property_value, json!({ "id": id })),
        check_method::<nc_object::Set>(object.clone(), result, json!({ "id": id, "value": null })),
        check_method::<nc_object::GetSequenceItem>(
            object.clone(),
            property_value,
            json!({ "id": id, "index": 0 }),
        ),
        check_method::<nc_object::SetSequenceItem>(
            object.clone(),
            result,
            json!({ "id": id, "index": 0, "value": 1 }),
        ),
        check_method::<nc_object::AddSequenceItem>(
            object.clone(),
            "NcMethodResultId",
            json!({ "id": id, "value": 1 }),
        ),
        check_method::<nc_object::RemoveSequenceItem>(
            object.clone(),
            result,
            json!({ "id": id, "index": 0 }),
        ),
        check_method::<nc_object::GetSequenceLength>(
            object,
            "NcMethodResultLength",
            json!({ "id": id }),
        ),
        check_method::<nc_block::GetMemberDescriptors>(
            block.clone(),
            members,
            json!({ "recurse": true }),
        ),
        check_method::<nc_block::FindMembersByPath>(
            block.clone(),
            members,
            json!({ "path": ["receivers", "monitor-01"] }),
        ),
        check_method::<nc_block::FindMembersByRole>(
            block.clone(),
            members,
            json!({ "role": "a", "caseSensitive": true, "matchWholeString": true, "recurse": true }),
        ),
        check_method::<nc_block::FindMembersByClassId>(
            block,
            members,
            json!({ "classId": [1, 2], "includeDerived": true, "recurse": true }),
        ),
        check_method::<nc_class_manager::GetControlClass>(
            manager.clone(),
            "NcMethodResultClassDescriptor",
            json!({ "classId": [1, 2], "includeInherited": true }),
        ),
        check_method::<nc_class_manager::GetDatatype>(
            manager,
            "NcMethodResultDatatypeDescriptor",
            json!({ "name": "NcName", "includeInherited": true }),
        ),
    ];

    let all = models("classes")
        .values()
        .map(|model| model["methods"].as_array().unwrap().len())
        .sum::<usize>();
    assert_eq!(checked.len(), all);
}

/// Checks that a type has the same fields as the model.
#[track_caller]
fn check_struct<T: Serialize + DeserializeOwned + PartialEq + Debug>(name: &str, json: Value) -> T {
    assert_eq!(keys(&json), fields(name), "{name}");
    for field in keys(&json) {
        // see the module documentation
        if field != "isDeprecated" {
            rejects::<T>(without(json.clone(), &field));
        }
    }
    round_trip_unchecked::<T>(with(json.clone(), "x-vendor", json!(1)));
    round_trip_unchecked(json).0
}

#[test]
fn structs() {
    let property_id = json!({ "level": 1, "index": 6 });

    for name in ["NcPropertyId", "NcMethodId", "NcEventId"] {
        assert_eq!(keys(&property_id), fields(name));
    }

    let member: NcBlockMemberDescriptor = check_struct(
        "NcBlockMemberDescriptor",
        json!({ "description": null, "role": "gain", "oid": 5, "constantOid": false,
            "classId": [1, 2, 0, 1], "userLabel": null, "owner": 1 }),
    );
    assert_eq!(member.description, None);
    assert_eq!(member.user_label, None);
    check_struct::<NcManufacturer>(
        "NcManufacturer",
        json!({ "name": "ACME", "organizationId": null, "website": null }),
    );
    check_struct::<NcProduct>(
        "NcProduct",
        json!({ "name": "Gateway", "key": "G1", "revisionLevel": "2", "brandName": null,
            "uuid": NMOS_ID, "description": null }),
    );
    let state: NcDeviceOperationalState = check_struct(
        "NcDeviceOperationalState",
        json!({ "generic": 1, "deviceSpecificDetails": null }),
    );
    assert_eq!(state.generic, NcDeviceGenericState::NormalOperation);
    let data: NcPropertyChangedEventData = check_struct(
        "NcPropertyChangedEventData",
        json!({ "propertyId": property_id, "changeType": 0, "value": "a",
            "sequenceItemIndex": null }),
    );
    assert_eq!(
        data,
        NcPropertyChangedEventData::value_changed(nc_object::properties::USER_LABEL, "a")
    );

    check_struct::<NcClassDescriptor>("NcClassDescriptor", models("classes")["1.1"].clone());
    let class = models("classes")["1"].clone();
    check_struct::<NcPropertyDescriptor>("NcPropertyDescriptor", class["properties"][0].clone());
    check_struct::<NcMethodDescriptor>("NcMethodDescriptor", class["methods"][0].clone());
    check_struct::<NcEventDescriptor>("NcEventDescriptor", class["events"][0].clone());
    check_struct::<NcParameterDescriptor>(
        "NcParameterDescriptor",
        class["methods"][0]["parameters"][0].clone(),
    );

    let datatypes = models("datatypes");
    for (datatype, example) in [
        ("NcDatatypeDescriptorStruct", "NcElementId"),
        ("NcDatatypeDescriptorTypeDef", "NcRolePath"),
        ("NcDatatypeDescriptorEnum", "NcResetCause"),
    ] {
        check_struct::<NcDatatypeDescriptor>(datatype, datatypes[example].clone());
    }
    check_struct::<NcDatatypeDescriptor>(
        "NcDatatypeDescriptorPrimitive",
        json!({ "description": null, "name": "NcBoolean", "type": 0, "constraints": null }),
    );
    check_struct::<NcFieldDescriptor>(
        "NcFieldDescriptor",
        datatypes["NcElementId"]["fields"][0].clone(),
    );
    check_struct::<NcEnumItemDescriptor>(
        "NcEnumItemDescriptor",
        datatypes["NcResetCause"]["items"][0].clone(),
    );
}

#[test]
fn unknown_datatype_type() {
    let model = with(models("datatypes")["NcId"].clone(), "type", json!(4));
    assert_eq!(
        rejects::<NcDatatypeDescriptor>(model),
        "unknown type of datatype: 4"
    );
}

#[test]
fn deprecation_defaults_to_false() {
    let property = models("classes")["1"]["properties"][0].clone();
    let property: NcPropertyDescriptor =
        serde_json::from_value(without(property, "isDeprecated")).unwrap();
    assert!(!property.is_deprecated);
}

/// Compares an enum with the model.
#[track_caller]
fn check_enum<
    T: From<u16> + Into<u16> + Copy + Serialize + DeserializeOwned + PartialEq + Debug,
>(
    name: &str,
) {
    let NcDatatypeDetails::Enum { items } = datatype(name).details else {
        panic!("{name} is not an enum");
    };
    for value in 0..=u16::MAX {
        let actual = T::from(value);
        assert_eq!(actual.into(), value);
        match items.iter().find(|item| item.value == value) {
            Some(item) => assert_eq!(format!("{actual:?}"), item.name),
            None => assert_eq!(format!("{actual:?}"), format!("Other({value})")),
        }
    }
    round_trip_unchecked::<T>(json!(items[0].value));
    round_trip_unchecked::<T>(json!(65535));
    rejects::<T>(json!(65536));
    rejects::<T>(json!("0"));
}

#[test]
fn enums() {
    check_enum::<NcDatatypeType>("NcDatatypeType");
    check_enum::<NcDeviceGenericState>("NcDeviceGenericState");
    check_enum::<NcMethodStatus>("NcMethodStatus");
    check_enum::<NcPropertyChangeType>("NcPropertyChangeType");
    check_enum::<NcResetCause>("NcResetCause");
    let enums = models("datatypes")
        .values()
        .filter(|model| model["type"] == 3)
        .count();
    assert_eq!(enums, 5);
}

#[test]
fn parameter_constraints() {
    let number = json!({ "defaultValue": 0, "maximum": 10, "minimum": -10.5, "step": null });
    let constraints: NcParameterConstraints = check_struct("NcParameterConstraintsNumber", number);
    let NcParameterConstraints::Number(number) = constraints else {
        panic!("{constraints:?}");
    };
    assert_eq!(number.maximum, Some(10.into()));
    assert_eq!(number.step, None);

    let string = json!({ "defaultValue": null, "maxCharacters": 5, "pattern": "^a" });
    let constraints: NcParameterConstraints = check_struct("NcParameterConstraintsString", string);
    let NcParameterConstraints::String(string) = constraints else {
        panic!("{constraints:?}");
    };
    assert_eq!(string.max_characters, Some(5));

    let base = json!({ "defaultValue": true });
    let constraints: NcParameterConstraints = check_struct("NcParameterConstraints", base);
    assert!(matches!(constraints, NcParameterConstraints::Base(_)));
}

#[test]
fn property_constraints() {
    let id = json!({ "level": 3, "index": 1 });
    let number = json!({ "propertyId": id, "defaultValue": null, "maximum": 10, "minimum": 1,
        "step": 1 });
    let string =
        json!({ "propertyId": id, "defaultValue": null, "maxCharacters": 5, "pattern": null });
    let base = json!({ "propertyId": id, "defaultValue": null });
    let number = check_struct::<NcPropertyConstraints>("NcPropertyConstraintsNumber", number);
    let string = check_struct::<NcPropertyConstraints>("NcPropertyConstraintsString", string);
    let base = check_struct::<NcPropertyConstraints>("NcPropertyConstraints", base);
    assert!(matches!(number, NcPropertyConstraints::Number(_)));
    assert!(matches!(string, NcPropertyConstraints::String(_)));
    assert!(matches!(base, NcPropertyConstraints::Base(_)));
    for constraints in [number, string, base] {
        assert_eq!(constraints.property_id(), NcPropertyId::new(3, 1));
    }
}

#[test]
fn touchpoints() {
    let id: NcUuid = NMOS_ID.parse().unwrap();

    let resource = json!({ "resourceType": "receiver", "id": NMOS_ID });
    check_struct::<NcTouchpointResourceNmos>("NcTouchpointResourceNmos", resource.clone());
    let touchpoint: NcTouchpoint = check_struct(
        "NcTouchpointNmos",
        json!({ "contextNamespace": "x-nmos", "resource": resource }),
    );
    assert_eq!(
        touchpoint,
        NcTouchpoint::nmos(NcTouchpointResourceNmosType::Receiver, id)
    );

    let resource = json!({ "resourceType": "input", "id": NMOS_ID, "ioId": "input1" });
    check_struct::<NcTouchpointResourceNmosChannelMapping>(
        "NcTouchpointResourceNmosChannelMapping",
        resource.clone(),
    );
    let touchpoint: NcTouchpoint = check_struct(
        "NcTouchpointNmosChannelMapping",
        json!({ "contextNamespace": "x-nmos/channelmapping", "resource": resource }),
    );
    assert_eq!(
        touchpoint,
        NcTouchpoint::nmos_channel_mapping(
            NcTouchpointResourceNmosChannelMappingType::Input,
            id,
            "input1"
        )
    );

    let touchpoint: NcTouchpoint =
        check_struct("NcTouchpoint", json!({ "contextNamespace": "x-vendor" }));
    assert_eq!(touchpoint.context_namespace(), "x-vendor");
    round_trip_unchecked::<NcTouchpoint>(
        json!({ "contextNamespace": "x-vendor", "resource": { "resourceType": "rack" } }),
    );
}

#[test]
fn method_results() {
    let ok = json!({ "status": 200 });
    let (result, _) = round_trip_unchecked::<NcMethodResult>(ok);
    assert_eq!(result, NcMethodResult::ok());
    result.into_value::<()>().unwrap();

    // null is not the same as a missing value
    let null = json!({ "status": 200, "value": null });
    let (result, _) = round_trip_unchecked::<NcMethodResult>(null);
    assert_eq!(result, NcMethodResult::with_value(&None::<u32>).unwrap());
    assert_eq!(result.into_value::<Option<u32>>().unwrap(), None);

    // the call was successful, but the property is deprecated
    let deprecated = json!({ "status": 298, "value": 3 });
    let (result, _) = round_trip_unchecked::<NcMethodResult>(deprecated);
    assert_eq!(result.clone().into_value::<u32>().unwrap(), 3);
    assert!(matches!(
        result.into_value::<String>(),
        Err(MethodError::InvalidValue(_))
    ));

    let error = json!({ "status": 405, "errorMessage": "read-only" });
    assert_eq!(keys(&error), fields("NcMethodResultError"));
    let (result, _) = round_trip_unchecked::<NcMethodResult>(error);
    assert_eq!(
        result,
        NcMethodResult::error(NcMethodStatus::Readonly, "read-only")
    );
    assert!(matches!(
        result.into_value::<()>(),
        Err(MethodError::Failed {
            status: NcMethodStatus::Readonly,
            ..
        })
    ));

    // vendor specific status
    let (result, _) = round_trip_unchecked::<NcMethodResult>(json!({ "status": 599 }));
    assert_eq!(
        result.into_value::<()>().unwrap_err().to_string(),
        "method call failed with status 599: "
    );

    rejects::<NcMethodResult>(json!({ "value": 1 }));
}

#[test]
fn element_ids() {
    assert_eq!("3p10".parse(), Ok(NcPropertyId::new(3, 10)));
    assert_eq!("1m2".parse(), Ok(<nc_object::Set as Method>::ID));
    assert_eq!("1e1".parse(), Ok(nc_object::events::PROPERTY_CHANGED));
    for invalid in [
        "", "p", "1p", "p1", "1m1", "+1p1", "1p-1", "1p1p1", "1p65536", " 1p1",
    ] {
        assert!(invalid.parse::<NcPropertyId>().is_err(), "{invalid}");
    }
}

#[test]
fn class_id() {
    let vendor: NcClassId = "1.2.-132131.1.4".parse().unwrap();
    assert_eq!(vendor, NcClassId::from(vec![1, 2, -132131, 1, 4]));
    assert_eq!(vendor.fields(), [1, 2, -132131, 1, 4]);
    assert_eq!(vendor.to_string(), "1.2.-132131.1.4");
    assert_eq!(vendor.level(), 4);
    assert!(vendor.is_non_standard());
    assert!(NcClassId::from(vec![1, 2, 0, 1]).is_non_standard());
    assert!(!nc_device_manager::CLASS_ID.is_non_standard());

    assert!(vendor.is_or_derives_from(&vendor));
    assert!(vendor.is_or_derives_from(&nc_worker::CLASS_ID));
    assert!(vendor.is_or_derives_from(&nc_object::CLASS_ID));
    assert!(!vendor.is_or_derives_from(&nc_manager::CLASS_ID));
    assert!(!nc_worker::CLASS_ID.is_or_derives_from(&vendor));

    for invalid in ["", ".", "1.", "1..2", "1.a", "1.+2", "1.2147483648"] {
        assert!(invalid.parse::<NcClassId>().is_err(), "{invalid}");
    }
}
