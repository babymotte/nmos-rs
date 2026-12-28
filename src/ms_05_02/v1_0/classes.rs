//! The standard classes: identifiers, descriptors, and the arguments of their methods.
//!
//! There is a module for each class. It doesn't contain the elements inherited from the parent
//! class.

use super::{
    Method, NcBlockMemberDescriptor, NcClassDescriptor, NcClassId, NcDatatypeDescriptor, NcEventId,
    NcId, NcMethodId, NcName, NcPropertyId, NcRolePath, model,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Defines the IDs of the properties of a class. `NcPropertyId` must be in scope.
macro_rules! properties {
    ($($(#[$meta:meta])* $name:ident = $level:literal p $index:literal,)+) => {
        /// IDs of the properties.
        pub mod properties {
            use super::*;

            $(
                $(#[$meta])*
                #[doc = concat!("(", $level, "p", $index, ")")]
                pub const $name: NcPropertyId = NcPropertyId::new($level, $index);
            )+
        }
    };
}

#[cfg(any(feature = "bcp-008-01", feature = "bcp-008-02"))]
pub(crate) use properties;

/// Defines types for the methods of a class. `Method`, `NcMethodId`, `Serialize` and `Deserialize`
/// must be in scope.
macro_rules! methods {
    ($(
        $(#[$meta:meta])*
        $name:ident = $level:literal m $index:literal {
            $($(#[$param_meta:meta])* $param:ident: $type:ty,)*
        } -> $value:ty,
    )+) => {
        $(
            $(#[$meta])*
            #[doc = concat!("(", $level, "m", $index, ")")]
            #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
            #[serde(rename_all = "camelCase")]
            pub struct $name {
                $($(#[$param_meta])* pub $param: $type,)*
            }

            impl Method for $name {
                const ID: NcMethodId = NcMethodId::new($level, $index);
                type Value = $value;
            }
        )+
    };
}

#[cfg(any(feature = "bcp-008-01", feature = "bcp-008-02", feature = "is-14"))]
pub(crate) use methods;

/// The standard descriptors of all classes defined by MS-05-02.
///
/// They don't contain inherited elements, see
/// [`with_inherited`](NcClassDescriptor::with_inherited). To be used for
/// [`CONTROL_CLASSES`](nc_class_manager::properties::CONTROL_CLASSES), together with those of other
/// specifications and of the device itself.
pub fn class_descriptors() -> Vec<NcClassDescriptor> {
    vec![
        nc_object::descriptor(),
        nc_block::descriptor(),
        nc_worker::descriptor(),
        nc_manager::descriptor(),
        nc_device_manager::descriptor(),
        nc_class_manager::descriptor(),
    ]
}

/// `NcObject`: the base class of all classes.
pub mod nc_object {
    use super::*;

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1]);

    properties! {
        /// Class ID: [`NcClassId`]
        CLASS_ID = 1 p 1,
        /// Object ID: [`NcOid`](crate::ms_05_02::v1_0::NcOid)
        OID = 1 p 2,
        /// Whether the object ID remains the same across restarts of the device: `bool`
        CONSTANT_OID = 1 p 3,
        /// Object ID of the containing block, `null` for the root block:
        /// `Option<`[`NcOid`](crate::ms_05_02::v1_0::NcOid)`>`
        OWNER = 1 p 4,
        /// Role of the object in the containing block: `String`
        ROLE = 1 p 5,
        /// User defined label, writable: `Option<String>`
        USER_LABEL = 1 p 6,
        /// Touchpoints to other contexts:
        /// `Option<Vec<`[`NcTouchpoint`](crate::ms_05_02::v1_0::NcTouchpoint)`>>`
        TOUCHPOINTS = 1 p 7,
        /// Runtime constraints of properties:
        /// `Option<Vec<`[`NcPropertyConstraints`](crate::ms_05_02::v1_0::NcPropertyConstraints)`>>`
        RUNTIME_PROPERTY_CONSTRAINTS = 1 p 8,
    }

    /// IDs of the events.
    pub mod events {
        use super::*;

        /// A property has changed. The data is of type
        /// [`NcPropertyChangedEventData`](crate::ms_05_02::v1_0::NcPropertyChangedEventData)
        /// (1e1)
        pub const PROPERTY_CHANGED: NcEventId = NcEventId::new(1, 1);
    }

    methods! {
        /// Gets the value of a property.
        Get = 1 m 1 {
            /// The property
            id: NcPropertyId,
        } -> Value,
        /// Sets the value of a property.
        Set = 1 m 2 {
            /// The property
            id: NcPropertyId,
            /// The value, may be `null`
            value: Value,
        } -> (),
        /// Gets an item of a sequence.
        GetSequenceItem = 1 m 3 {
            /// The property
            id: NcPropertyId,
            /// Index of the item
            index: NcId,
        } -> Value,
        /// Sets an item of a sequence.
        SetSequenceItem = 1 m 4 {
            /// The property
            id: NcPropertyId,
            /// Index of the item
            index: NcId,
            /// The value, may be `null`
            value: Value,
        } -> (),
        /// Adds an item to a sequence. Returns the index of the item.
        AddSequenceItem = 1 m 5 {
            /// The property
            id: NcPropertyId,
            /// The value, may be `null`
            value: Value,
        } -> NcId,
        /// Removes an item from a sequence.
        RemoveSequenceItem = 1 m 6 {
            /// The property
            id: NcPropertyId,
            /// Index of the item
            index: NcId,
        } -> (),
        /// Gets the length of a sequence. Returns `None` if the sequence is `null`.
        GetSequenceLength = 1 m 7 {
            /// The property
            id: NcPropertyId,
        } -> Option<u32>,
    }

    model::descriptor! {
        NcObject "The base class of all classes"
        properties {
            classId = CLASS_ID: NcClassId [read_only] "Class ID",
            oid = OID: NcOid [read_only] "Object ID",
            constantOid = CONSTANT_OID: NcBoolean [read_only]
                "Whether the object ID remains the same across restarts of the device",
            owner = OWNER: NcOid [read_only nullable]
                "Object ID of the containing block, null for the root block",
            role = ROLE: NcString [read_only] "Role of the object in the containing block",
            userLabel = USER_LABEL: NcString [nullable] "User defined label",
            touchpoints = TOUCHPOINTS: NcTouchpoint [read_only nullable sequence]
                "Touchpoints to other contexts",
            runtimePropertyConstraints =
                RUNTIME_PROPERTY_CONSTRAINTS: NcPropertyConstraints [read_only nullable sequence]
                    "Runtime constraints of properties",
        }
        methods {
            Get -> NcMethodResultPropertyValue "Gets the value of a property" {
                id: NcPropertyId "The property",
            }
            Set -> NcMethodResult "Sets the value of a property" {
                id: NcPropertyId "The property",
                value: Any [nullable] "The value, may be null",
            }
            GetSequenceItem -> NcMethodResultPropertyValue "Gets an item of a sequence" {
                id: NcPropertyId "The property",
                index: NcId "Index of the item",
            }
            SetSequenceItem -> NcMethodResult "Sets an item of a sequence" {
                id: NcPropertyId "The property",
                index: NcId "Index of the item",
                value: Any [nullable] "The value, may be null",
            }
            AddSequenceItem -> NcMethodResultId
                "Adds an item to a sequence. Returns the index of the item" {
                id: NcPropertyId "The property",
                value: Any [nullable] "The value, may be null",
            }
            RemoveSequenceItem -> NcMethodResult "Removes an item from a sequence" {
                id: NcPropertyId "The property",
                index: NcId "Index of the item",
            }
            GetSequenceLength -> NcMethodResultLength
                "Gets the length of a sequence. Returns null if the sequence is null" {
                id: NcPropertyId "The property",
            }
        }
        events {
            PropertyChanged = PROPERTY_CHANGED: NcPropertyChangedEventData "A property has changed",
        }
    }
}

/// `NcBlock`: a container for other objects.
pub mod nc_block {
    use super::*;
    use crate::ms_05_02::v1_0::NcOid;

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 1]);

    /// Object ID of the root block, which contains all other objects of a device.
    pub const ROOT_OID: NcOid = 1;

    /// Role of the root block.
    pub const ROOT_ROLE: &str = "root";

    properties! {
        /// Whether the block is functional: `bool`
        ENABLED = 2 p 1,
        /// Members of the block: `Vec<`[`NcBlockMemberDescriptor`]`>`
        MEMBERS = 2 p 2,
    }

    methods! {
        /// Gets the members of the block.
        GetMemberDescriptors = 2 m 1 {
            /// Whether to include the members of nested blocks
            recurse: bool,
        } -> Vec<NcBlockMemberDescriptor>,
        /// Finds members by their path.
        FindMembersByPath = 2 m 2 {
            /// Path relative to the block, i.e. without the role of the block itself
            path: NcRolePath,
        } -> Vec<NcBlockMemberDescriptor>,
        /// Finds members by their role.
        FindMembersByRole = 2 m 3 {
            /// Role or part of it
            role: String,
            /// Whether the comparison is case sensitive
            case_sensitive: bool,
            /// Whether the whole role has to match
            match_whole_string: bool,
            /// Whether to search nested blocks
            recurse: bool,
        } -> Vec<NcBlockMemberDescriptor>,
        /// Finds members by their class.
        FindMembersByClassId = 2 m 4 {
            /// Class
            class_id: NcClassId,
            /// Whether to include members of derived classes
            include_derived: bool,
            /// Whether to search nested blocks
            recurse: bool,
        } -> Vec<NcBlockMemberDescriptor>,
    }

    model::descriptor! {
        NcBlock "A container for other objects"
        properties {
            enabled = ENABLED: NcBoolean [read_only] "Whether the block is functional",
            members = MEMBERS: NcBlockMemberDescriptor [read_only sequence] "Members of the block",
        }
        methods {
            GetMemberDescriptors -> NcMethodResultBlockMemberDescriptors
                "Gets the members of the block" {
                recurse: NcBoolean "Whether to include the members of nested blocks",
            }
            FindMembersByPath -> NcMethodResultBlockMemberDescriptors
                "Finds members by their path" {
                path: NcRolePath
                    "Path relative to the block, i.e. without the role of the block itself",
            }
            FindMembersByRole -> NcMethodResultBlockMemberDescriptors
                "Finds members by their role" {
                role: NcString "Role or part of it",
                caseSensitive: NcBoolean "Whether the comparison is case sensitive",
                matchWholeString: NcBoolean "Whether the whole role has to match",
                recurse: NcBoolean "Whether to search nested blocks",
            }
            FindMembersByClassId -> NcMethodResultBlockMemberDescriptors
                "Finds members by their class" {
                classId: NcClassId "Class",
                includeDerived: NcBoolean "Whether to include members of derived classes",
                recurse: NcBoolean "Whether to search nested blocks",
            }
        }
        events {}
    }
}

/// `NcWorker`: the base class of all workers.
pub mod nc_worker {
    use super::*;

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 2]);

    properties! {
        /// Whether the worker is enabled, writable: `bool`
        ENABLED = 2 p 1,
    }

    model::descriptor! {
        NcWorker "The base class of all workers"
        properties {
            enabled = ENABLED: NcBoolean "Whether the worker is enabled",
        }
        methods {}
        events {}
    }
}

/// `NcManager`: the base class of all managers, which exist only once per device.
pub mod nc_manager {
    use super::*;

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 3]);

    model::descriptor! {
        NcManager "The base class of all managers, which exist only once per device"
        properties {}
        methods {}
        events {}
    }
}

/// `NcDeviceManager`: provides information about the device.
pub mod nc_device_manager {
    use super::*;

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 3, 1]);

    /// Role of the device manager, which is a member of the root block.
    pub const ROLE: &str = "DeviceManager";

    properties! {
        /// Version of MS-05-02 used by the device:
        /// [`NcVersionCode`](crate::ms_05_02::v1_0::NcVersionCode)
        NC_VERSION = 3 p 1,
        /// Manufacturer: [`NcManufacturer`](crate::ms_05_02::v1_0::NcManufacturer)
        MANUFACTURER = 3 p 2,
        /// Product: [`NcProduct`](crate::ms_05_02::v1_0::NcProduct)
        PRODUCT = 3 p 3,
        /// Serial number: `String`
        SERIAL_NUMBER = 3 p 4,
        /// User defined asset tracking identifier, writable: `Option<String>`
        USER_INVENTORY_CODE = 3 p 5,
        /// Name of the device (not of the product), writable: `Option<String>`
        DEVICE_NAME = 3 p 6,
        /// Role of the device in the application, writable: `Option<String>`
        DEVICE_ROLE = 3 p 7,
        /// Operational state:
        /// [`NcDeviceOperationalState`](crate::ms_05_02::v1_0::NcDeviceOperationalState)
        OPERATIONAL_STATE = 3 p 8,
        /// Reason for the most recent reset: [`NcResetCause`](crate::ms_05_02::v1_0::NcResetCause)
        RESET_CAUSE = 3 p 9,
        /// Arbitrary message from the device to the controller: `Option<String>`
        MESSAGE = 3 p 10,
    }

    model::descriptor! {
        NcDeviceManager(ROLE) "Provides information about the device"
        properties {
            ncVersion = NC_VERSION: NcVersionCode [read_only]
                "Version of MS-05-02 used by the device",
            manufacturer = MANUFACTURER: NcManufacturer [read_only] "Manufacturer",
            product = PRODUCT: NcProduct [read_only] "Product",
            serialNumber = SERIAL_NUMBER: NcString [read_only] "Serial number",
            userInventoryCode = USER_INVENTORY_CODE: NcString [nullable]
                "User defined asset tracking identifier",
            deviceName = DEVICE_NAME: NcString [nullable] "Name of the device (not of the product)",
            deviceRole = DEVICE_ROLE: NcString [nullable] "Role of the device in the application",
            operationalState = OPERATIONAL_STATE: NcDeviceOperationalState [read_only]
                "Operational state",
            resetCause = RESET_CAUSE: NcResetCause [read_only] "Reason for the most recent reset",
            message = MESSAGE: NcString [read_only nullable]
                "Arbitrary message from the device to the controller",
        }
        methods {}
        events {}
    }
}

/// `NcClassManager`: provides descriptors of the classes and datatypes used by the device.
pub mod nc_class_manager {
    use super::*;

    /// ID of the class.
    pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 3, 2]);

    /// Role of the class manager, which is a member of the root block.
    pub const ROLE: &str = "ClassManager";

    properties! {
        /// All classes, without inherited elements: `Vec<`[`NcClassDescriptor`]`>`
        CONTROL_CLASSES = 3 p 1,
        /// All datatypes, without inherited elements: `Vec<`[`NcDatatypeDescriptor`]`>`
        DATATYPES = 3 p 2,
    }

    methods! {
        /// Gets the descriptor of a class.
        GetControlClass = 3 m 1 {
            /// ID of the class
            class_id: NcClassId,
            /// Whether to include inherited elements
            include_inherited: bool,
        } -> NcClassDescriptor,
        /// Gets the descriptor of a datatype.
        GetDatatype = 3 m 2 {
            /// Name of the datatype
            name: NcName,
            /// Whether to include inherited elements
            include_inherited: bool,
        } -> NcDatatypeDescriptor,
    }

    model::descriptor! {
        NcClassManager(ROLE) "Provides descriptors of the classes and datatypes used by the device"
        properties {
            controlClasses = CONTROL_CLASSES: NcClassDescriptor [read_only sequence]
                "All classes, without inherited elements",
            datatypes = DATATYPES: NcDatatypeDescriptor [read_only sequence]
                "All datatypes, without inherited elements",
        }
        methods {
            GetControlClass -> NcMethodResultClassDescriptor "Gets the descriptor of a class" {
                classId: NcClassId "ID of the class",
                includeInherited: NcBoolean "Whether to include inherited elements",
            }
            GetDatatype -> NcMethodResultDatatypeDescriptor "Gets the descriptor of a datatype" {
                name: NcName "Name of the datatype",
                includeInherited: NcBoolean "Whether to include inherited elements",
            }
        }
        events {}
    }
}
