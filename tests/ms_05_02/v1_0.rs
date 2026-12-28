use crate::{models::*, spec::round_trip_unchecked};
use nmos_rs::ms_05_02::v1_0::{classes::*, *};
use serde_json::json;

const NMOS_ID: &str = "8a7bb1c1-4a82-4fd9-a4fb-96f68f560831";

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

#[test]
fn standard_descriptors() {
    check_class_descriptors(&[], class_descriptors());

    let (primitive, others): (Vec<_>, Vec<_>) = datatype_descriptors()
        .into_iter()
        .partition(|datatype| datatype.details == NcDatatypeDetails::Primitive);
    check_datatype_descriptors(&[], others);

    // there are no models of these
    let names: Vec<_> = primitive.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "NcBoolean",
            "NcInt16",
            "NcInt32",
            "NcInt64",
            "NcUint16",
            "NcUint32",
            "NcUint64",
            "NcFloat32",
            "NcFloat64",
            "NcString",
        ]
    );
    assert_eq!(
        serde_json::to_value(&primitive[0]).unwrap(),
        json!({ "description": "Boolean", "name": "NcBoolean", "type": 0, "constraints": null })
    );

    check_references(vec![], vec![]);
}

#[test]
fn parent_classes() {
    let parent = |id: &[i32]| NcClassId::from(id.to_vec()).parent();
    assert_eq!(parent(&[]), None);
    assert_eq!(parent(&[1]), None);
    assert_eq!(parent(&[1, 3, 2]), Some(NcClassId::from_static(&[1, 3])));
    assert_eq!(parent(&[1, 2, 0, 1]), Some(NcClassId::from_static(&[1, 2])));
    assert_eq!(
        parent(&[1, 2, -7, 1, 4]),
        Some(NcClassId::from_static(&[1, 2, -7, 1]))
    );
    assert_eq!(parent(&[0, 1]), None);
}

#[test]
fn inherited_class_elements() {
    let classes = class_descriptors();
    let own = nc_block::descriptor();
    let parent = nc_object::descriptor();
    let block = own.with_inherited(&classes).unwrap();
    assert_eq!(block.class_id, own.class_id);
    assert_eq!(block.name, own.name);
    assert_eq!(
        block.properties,
        [own.properties, parent.properties].concat()
    );
    assert_eq!(block.methods, [own.methods, parent.methods].concat());
    assert_eq!(block.events, parent.events);

    // several levels
    let manager = nc_class_manager::descriptor();
    let ids: Vec<_> = manager.with_inherited(&classes).unwrap().properties;
    assert_eq!(ids.len(), 2 + 8);

    // there is nothing to be inherited
    let object = nc_object::descriptor();
    assert_eq!(object.with_inherited(&[]), Some(object.clone()));

    // an ancestor is missing
    assert_eq!(manager.with_inherited(&[nc_manager::descriptor()]), None);
    assert_eq!(manager.with_inherited(&[nc_object::descriptor()]), None);
}

#[test]
fn inherited_fields() {
    let datatypes = datatype_descriptors();
    let find = |name: &str| datatypes.iter().find(|d| d.name == name).unwrap().clone();
    let names = |datatype: &NcDatatypeDescriptor| match &datatype.details {
        NcDatatypeDetails::Struct { fields, .. } => {
            fields.iter().map(|f| f.name.clone()).collect::<Vec<_>>()
        }
        _ => panic!("not a struct"),
    };

    let inherited = find("NcDatatypeDescriptorEnum").with_inherited(&datatypes);
    assert_eq!(
        names(&inherited.unwrap()),
        ["items", "name", "type", "constraints", "description"]
    );

    // these don't inherit anything
    for name in ["NcBoolean", "NcRolePath", "NcProduct", "NcMethodStatus"] {
        assert_eq!(find(name).with_inherited(&[]), Some(find(name)));
    }

    let derived = |name: &str, parent: &str| -> NcDatatypeDescriptor {
        serde_json::from_value(json!({
            "description": null, "name": name, "type": 2, "constraints": null,
            "fields": [], "parentType": parent,
        }))
        .unwrap()
    };
    // unknown, not a struct, cyclic
    assert_eq!(derived("A", "B").with_inherited(&datatypes), None);
    assert_eq!(derived("A", "NcString").with_inherited(&datatypes), None);
    let cyclic = [derived("A", "B"), derived("B", "C"), derived("C", "B")];
    assert_eq!(cyclic[0].with_inherited(&cyclic), None);
    assert_eq!(derived("A", "A").with_inherited(&[derived("A", "A")]), None);
}
