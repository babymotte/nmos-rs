use super::{NcDatatypeDescriptor, model};

/// The standard descriptors of all datatypes defined by MS-05-02, including primitive ones.
///
/// They don't contain inherited fields, see
/// [`with_inherited`](NcDatatypeDescriptor::with_inherited). To be used for
/// [`DATATYPES`](super::classes::nc_class_manager::properties::DATATYPES), together with those of
/// other specifications and of the device itself.
pub fn datatype_descriptors() -> Vec<NcDatatypeDescriptor> {
    vec![
        model::primitive_type!(NcBoolean "Boolean"),
        model::primitive_type!(NcInt16 "16 bit signed integer"),
        model::primitive_type!(NcInt32 "32 bit signed integer"),
        model::primitive_type!(NcInt64 "64 bit signed integer"),
        model::primitive_type!(NcUint16 "16 bit unsigned integer"),
        model::primitive_type!(NcUint32 "32 bit unsigned integer"),
        model::primitive_type!(NcUint64 "64 bit unsigned integer"),
        model::primitive_type!(NcFloat32 "32 bit floating point number"),
        model::primitive_type!(NcFloat64 "64 bit floating point number"),
        model::primitive_type!(NcString "UTF-8 string"),
        model::struct_type!(NcBlockMemberDescriptor: NcDescriptor "Describes a member of a block" {
            role: NcString
                "Role of the member in its containing block. In contrast to the oid, it never \
                 changes",
            oid: NcOid "Object ID of the member",
            constantOid: NcBoolean
                "Whether the object ID remains the same across restarts of the device",
            classId: NcClassId "Class of the member",
            userLabel: NcString [nullable] "User defined label",
            owner: NcOid "Object ID of the containing block",
        }),
        model::struct_type!(NcClassDescriptor: NcDescriptor "Describes a class" {
            classId: NcClassId "ID of the class",
            name: NcName "Name of the class",
            fixedRole: NcString [nullable] "Role of all instances. Only managers have a fixed role",
            properties: NcPropertyDescriptor [sequence] "Properties",
            methods: NcMethodDescriptor [sequence] "Methods",
            events: NcEventDescriptor [sequence] "Events",
        }),
        model::typedef_type!(NcClassId = NcInt32 [sequence] "Identifies a class and its ancestors"),
        model::struct_type!(NcDatatypeDescriptor: NcDescriptor "Describes a datatype" {
            name: NcName "Name of the datatype",
            type: NcDatatypeType "Kind of datatype",
            constraints: NcParameterConstraints [nullable]
                "Constraints on top of those of the underlying datatype",
        }),
        model::struct_type!(NcDatatypeDescriptorEnum: NcDatatypeDescriptor "Describes an enum" {
            items: NcEnumItemDescriptor [sequence] "Items",
        }),
        model::struct_type!(NcDatatypeDescriptorPrimitive: NcDatatypeDescriptor
            "Describes a primitive datatype" {}),
        model::struct_type!(NcDatatypeDescriptorStruct: NcDatatypeDescriptor "Describes a struct" {
            fields: NcFieldDescriptor [sequence] "Fields, without inherited ones unless requested",
            parentType: NcName [nullable] "Name of the parent datatype, if any",
        }),
        model::struct_type!(NcDatatypeDescriptorTypeDef: NcDatatypeDescriptor
            "Describes an alias of another datatype" {
            parentType: NcName "Name of the original datatype",
            isSequence: NcBoolean "Whether this is a sequence of the original datatype",
        }),
        model::enum_type!(NcDatatypeType "The type of a datatype" {
            Primitive = 0 "Primitive datatype",
            Typedef = 1 "Alias of another datatype",
            Struct = 2 "Data structure",
            Enum = 3 "Enum",
        }),
        model::struct_type!(NcDescriptor "Base datatype of all descriptors" {
            description: NcString [nullable] "User facing description",
        }),
        model::enum_type!(NcDeviceGenericState "Generic operational state of a device" {
            Unknown = 0 "Unknown",
            NormalOperation = 1 "Normal operation",
            Initializing = 2 "The device is initializing",
            Updating = 3 "The device is performing a software or firmware update",
            LicensingError = 4 "The device is experiencing a licensing error",
            InternalError = 5 "The device is experiencing an internal error",
        }),
        model::struct_type!(NcDeviceOperationalState "Operational state of a device" {
            generic: NcDeviceGenericState "Generic state",
            deviceSpecificDetails: NcString [nullable] "Details specific to the device",
        }),
        model::struct_type!(NcElementId
            "Base datatype of the IDs of properties, methods and events" {
            level: NcUint16
                "Inheritance level of the class which defines the element, starting with 1",
            index: NcUint16 "Index of the element within the class, starting with 1",
        }),
        model::struct_type!(NcEnumItemDescriptor: NcDescriptor "Describes an item of an enum" {
            name: NcName "Name of the item",
            value: NcUint16 "Numerical value of the item",
        }),
        model::struct_type!(NcEventDescriptor: NcDescriptor "Describes an event of a class" {
            id: NcEventId "ID of the event",
            name: NcName "Name of the event",
            eventDatatype: NcName "Name of the event data's datatype",
            isDeprecated: NcBoolean "Whether the event is deprecated",
        }),
        model::struct_type!(NcEventId: NcElementId "Identifies an event of a class" {}),
        model::struct_type!(NcFieldDescriptor: NcDescriptor "Describes a field of a struct" {
            name: NcName "Name of the field",
            typeName: NcName [nullable]
                "Name of the field's datatype, null if it may be of any type",
            isNullable: NcBoolean "Whether the field is nullable",
            isSequence: NcBoolean "Whether the field is a sequence",
            constraints: NcParameterConstraints [nullable]
                "Constraints on top of those of the datatype",
        }),
        model::typedef_type!(NcId = NcUint32 "Identifier of an item, i.e. its index in a sequence"),
        model::struct_type!(NcManufacturer "The manufacturer of a device" {
            name: NcString "Name",
            organizationId: NcOrganizationId [nullable] "IEEE OUI or CID",
            website: NcUri [nullable] "URL of the website",
        }),
        model::struct_type!(NcMethodDescriptor: NcDescriptor "Describes a method of a class" {
            id: NcMethodId "ID of the method",
            name: NcName "Name of the method",
            resultDatatype: NcName "Name of the result's datatype",
            parameters: NcParameterDescriptor [sequence] "Parameters",
            isDeprecated: NcBoolean "Whether the method is deprecated",
        }),
        model::struct_type!(NcMethodId: NcElementId "Identifies a method of a class" {}),
        model::struct_type!(NcMethodResult "Base datatype of all method results" {
            status: NcMethodStatus "Status",
        }),
        model::struct_type!(NcMethodResultBlockMemberDescriptors: NcMethodResult
            "Method result containing descriptors of block members" {
            value: NcBlockMemberDescriptor [sequence] "Descriptors of the block members",
        }),
        model::struct_type!(NcMethodResultClassDescriptor: NcMethodResult
            "Method result containing the descriptor of a class" {
            value: NcClassDescriptor "Descriptor of the class",
        }),
        model::struct_type!(NcMethodResultDatatypeDescriptor: NcMethodResult
            "Method result containing the descriptor of a datatype" {
            value: NcDatatypeDescriptor "Descriptor of the datatype",
        }),
        model::struct_type!(NcMethodResultError: NcMethodResult "Result of a failed method call" {
            errorMessage: NcString "Error message",
        }),
        model::struct_type!(NcMethodResultId: NcMethodResult
            "Method result containing the index of a sequence item" {
            value: NcId "Index of the item",
        }),
        model::struct_type!(NcMethodResultLength: NcMethodResult
            "Method result containing the length of a sequence" {
            value: NcUint32 [nullable] "Length, null if the sequence is null",
        }),
        model::struct_type!(NcMethodResultPropertyValue: NcMethodResult
            "Method result containing the value of a property or sequence item" {
            value: Any [nullable] "The value",
        }),
        model::enum_type!(NcMethodStatus "The status of a method call" {
            Ok = 200 "The call was successful",
            PropertyDeprecated = 298 "The call was successful, but the property is deprecated",
            MethodDeprecated = 299 "The call was successful, but the method is deprecated",
            BadCommandFormat = 400 "The command is malformed",
            Unauthorized = 401 "The client is not authorized",
            BadOid = 404 "The object does not exist",
            Readonly = 405 "Attempt to change a read-only state",
            InvalidRequest = 406
                "The call is invalid in the current context, e.g. because the object is disabled",
            Conflict = 409 "There is a conflict with the current state of the device",
            BufferOverflow = 413 "Something was too big",
            IndexOutOfBounds = 414 "The index is out of bounds",
            ParameterError = 417
                "A parameter does not meet the expectations, e.g. because of its type",
            Locked = 423 "The object is locked",
            DeviceError = 500 "Internal error of the device",
            MethodNotImplemented = 501 "The object does not implement the method",
            PropertyNotImplemented = 502 "The object does not implement the property",
            NotReady = 503 "The device is not ready to handle commands",
            Timeout = 504 "The call did not finish within the allotted time",
        }),
        model::typedef_type!(NcName = NcString
            "Programmatically significant name, consisting of alphanumerics and underscores"),
        model::typedef_type!(NcOid = NcUint32
            "Object ID. It is unique within the device, but may change when the device restarts \
             unless it is marked as constant"),
        model::typedef_type!(NcOrganizationId = NcInt32
            "24 bit organization ID: an IEEE public Company ID (CID) or Organizationally Unique \
             Identifier (OUI)"),
        model::struct_type!(NcParameterConstraints
            "Constraints of a datatype, or of a property, method parameter or struct field" {
            defaultValue: Any [nullable] "Default value",
        }),
        model::struct_type!(NcParameterConstraintsNumber: NcParameterConstraints
            "Constraints of a number" {
            maximum: Any [nullable] "Maximum",
            minimum: Any [nullable] "Minimum",
            step: Any [nullable] "Step",
        }),
        model::struct_type!(NcParameterConstraintsString: NcParameterConstraints
            "Constraints of a string" {
            maxCharacters: NcUint32 [nullable] "Maximum number of characters",
            pattern: NcRegex [nullable] "Regular expression",
        }),
        model::struct_type!(NcParameterDescriptor: NcDescriptor
            "Describes a parameter of a method" {
            name: NcName "Name of the parameter",
            typeName: NcName [nullable]
                "Name of the parameter's datatype, null if it may be of any type",
            isNullable: NcBoolean "Whether the parameter is nullable",
            isSequence: NcBoolean "Whether the parameter is a sequence",
            constraints: NcParameterConstraints [nullable]
                "Constraints on top of those of the datatype",
        }),
        model::struct_type!(NcProduct "The product a device is an instance of" {
            name: NcString "Name",
            key: NcString "The manufacturer's unique key, e.g. model number or SKU",
            revisionLevel: NcString "The manufacturer's revision level code",
            brandName: NcString [nullable] "Name of the brand under which the product is sold",
            uuid: NcUuid [nullable] "UUID of the product, not of the individual device",
            description: NcString [nullable] "Description",
        }),
        model::enum_type!(NcPropertyChangeType "The way in which a property has changed" {
            ValueChanged = 0 "The value has changed",
            SequenceItemAdded = 1 "An item was added to the sequence",
            SequenceItemChanged = 2 "An item of the sequence has changed",
            SequenceItemRemoved = 3 "An item was removed from the sequence",
        }),
        model::struct_type!(NcPropertyChangedEventData "The data of a PropertyChanged event" {
            propertyId: NcPropertyId "The property that has changed",
            changeType: NcPropertyChangeType "The way in which it has changed",
            value: Any [nullable] "The value of the property or sequence item, may be null",
            sequenceItemIndex: NcId [nullable]
                "Index of the affected item if the property is a sequence",
        }),
        model::struct_type!(NcPropertyConstraints "Runtime constraints of a property" {
            propertyId: NcPropertyId "The property being constrained",
            defaultValue: Any [nullable] "Default value",
        }),
        model::struct_type!(NcPropertyConstraintsNumber: NcPropertyConstraints
            "Runtime constraints of a numeric property" {
            maximum: Any [nullable] "Maximum",
            minimum: Any [nullable] "Minimum",
            step: Any [nullable] "Step",
        }),
        model::struct_type!(NcPropertyConstraintsString: NcPropertyConstraints
            "Runtime constraints of a string property" {
            maxCharacters: NcUint32 [nullable] "Maximum number of characters",
            pattern: NcRegex [nullable] "Regular expression",
        }),
        model::struct_type!(NcPropertyDescriptor: NcDescriptor "Describes a property of a class" {
            id: NcPropertyId "ID of the property",
            name: NcName "Name of the property",
            typeName: NcName [nullable]
                "Name of the property's datatype, null if it may be of any type",
            isReadOnly: NcBoolean "Whether the property is read-only",
            isNullable: NcBoolean "Whether the property is nullable",
            isSequence: NcBoolean "Whether the property is a sequence",
            isDeprecated: NcBoolean "Whether the property is deprecated",
            constraints: NcParameterConstraints [nullable]
                "Constraints on top of those of the datatype",
        }),
        model::struct_type!(NcPropertyId: NcElementId "Identifies a property of a class" {}),
        model::typedef_type!(NcRegex = NcString "Regular expression"),
        model::enum_type!(NcResetCause "Reason for the most recent reset of a device" {
            Unknown = 0 "Unknown",
            PowerOn = 1 "Power on",
            InternalError = 2 "Internal error",
            Upgrade = 3 "Upgrade",
            ControllerRequest = 4 "Request by a controller",
            ManualReset = 5 "Manual request from the front panel",
        }),
        model::typedef_type!(NcRolePath = NcString [sequence]
            "The roles of an object and the blocks containing it, starting with the outermost one"),
        model::typedef_type!(NcTimeInterval = NcInt64 "Time interval in nanoseconds"),
        model::struct_type!(NcTouchpoint
            "Associates an object with a resource of another context, e.g. with an IS-04 receiver" {
            contextNamespace: NcString "Namespace which determines the kind of touchpoint",
        }),
        model::struct_type!(NcTouchpointNmos: NcTouchpoint
            "A touchpoint for a resource of IS-04, IS-05 or IS-07" {
            resource: NcTouchpointResourceNmos "The resource",
        }),
        model::struct_type!(NcTouchpointNmosChannelMapping: NcTouchpoint
            "A touchpoint for an input or output of IS-08" {
            resource: NcTouchpointResourceNmosChannelMapping "The input or output",
        }),
        model::struct_type!(NcTouchpointResource "A resource of another context" {
            resourceType: NcString "Type of the resource",
        }),
        model::struct_type!(NcTouchpointResourceNmos: NcTouchpointResource
            "A resource of IS-04, IS-05 or IS-07" {
            id: NcUuid "ID of the resource",
        }),
        model::struct_type!(NcTouchpointResourceNmosChannelMapping: NcTouchpointResourceNmos
            "An input or output of IS-08" {
            ioId: NcString "ID of the input or output",
        }),
        model::typedef_type!(NcUri = NcString "Uniform resource identifier"),
        model::typedef_type!(NcUuid = NcString "Universally unique identifier"),
        model::typedef_type!(NcVersionCode = NcString
            "Semantic version, formatted as v<major>.<minor>.<patch>"),
    ]
}
