use crate::common::{Extensions, open_int_enum, required_nullable};
use crate::ms_05_02::v1_0::{
    NcClassId, NcDatatypeDescriptor, NcName, NcPropertyDescriptor, NcPropertyId, NcRolePath, model,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The properties of any number of objects, e.g. a backup of a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcBulkPropertiesHolder {
    /// Vendor specific information used by the device for validating the data set, e.g. the version
    /// of its software
    #[serde(deserialize_with = "required_nullable")]
    pub validation_fingerprint: Option<String>,
    /// The objects
    pub values: Vec<NcObjectPropertiesHolder>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The properties of an object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcObjectPropertiesHolder {
    /// The object
    pub path: NcRolePath,
    /// Other objects this one depends on, which should be restored together with it
    pub dependency_paths: Vec<NcRolePath>,
    /// Classes of objects which may be members of this block. Empty if the object is not a block
    pub allowed_members_classes: Vec<NcClassId>,
    /// The properties
    pub values: Vec<NcPropertyHolder>,
    /// Whether [`Rebuild`](NcRestoreMode::Rebuild) may change read-only properties, and in case of
    /// a block add and remove members
    pub is_rebuildable: bool,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The value of a property.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NcPropertyHolder {
    /// The property
    pub id: NcPropertyId,
    /// Description of the property, if requested
    #[serde(deserialize_with = "required_nullable")]
    pub descriptor: Option<NcPropertyDescriptor>,
    /// The value, may be `null`
    pub value: Value,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

open_int_enum! {
    /// The changes permitted when restoring a data set.
    NcRestoreMode {
        /// Only change writable properties of existing objects
        Modify = 0,
        /// Also change read-only properties of rebuildable objects, and add and remove members of
        /// rebuildable blocks
        Rebuild = 1,
    }
}

/// The result of restoring or validating an object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcObjectPropertiesSetValidation {
    /// The object
    pub path: NcRolePath,
    /// Status
    pub status: NcRestoreValidationStatus,
    /// Problems with individual properties. There may also be warnings if the status is
    /// [`Ok`](NcRestoreValidationStatus::Ok)
    pub notices: Vec<NcPropertyRestoreNotice>,
    /// Details regarding the status
    #[serde(deserialize_with = "required_nullable")]
    pub status_message: Option<String>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

open_int_enum! {
    /// Whether an object could be restored.
    NcRestoreValidationStatus {
        /// The object was restored
        Ok = 200,
        /// The object could not be restored
        Failed = 400,
        /// The object does not exist and can't be created
        NotFound = 404,
        /// The object could not be restored because of an internal error of the device
        DeviceError = 500,
    }
}

/// A problem with a property when restoring an object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcPropertyRestoreNotice {
    /// The property
    pub id: NcPropertyId,
    /// Name of the property
    pub name: NcName,
    /// Severity
    pub notice_type: NcPropertyRestoreNoticeType,
    /// Message
    pub notice_message: String,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

open_int_enum! {
    /// The severity of an [`NcPropertyRestoreNotice`].
    NcPropertyRestoreNoticeType {
        /// The object can be restored regardless, e.g. without changing the property
        Warning = 300,
        /// The object can't be restored
        Error = 400,
    }
}

/// The standard descriptors of the datatypes used by `NcBulkPropertiesManager`, except for those of
/// MS-05-02, see [`ms_05_02`](crate::ms_05_02::v1_0::datatype_descriptors).
pub fn datatype_descriptors() -> Vec<NcDatatypeDescriptor> {
    vec![
        model::struct_type!(NcBulkPropertiesHolder
            "The properties of any number of objects, e.g. a backup of a device" {
            validationFingerprint: NcString [nullable]
                "Vendor specific information used by the device for validating the data set, e.g. \
                 the version of its software",
            values: NcObjectPropertiesHolder [sequence] "The objects",
        }),
        model::struct_type!(NcMethodResultBulkPropertiesHolder: NcMethodResult
            "Method result containing the properties of objects" {
            value: NcBulkPropertiesHolder "The properties",
        }),
        model::struct_type!(NcMethodResultObjectPropertiesSetValidation: NcMethodResult
            "Method result containing the outcome for each object" {
            value: NcObjectPropertiesSetValidation [sequence] "The outcome for each object",
        }),
        model::struct_type!(NcObjectPropertiesHolder "The properties of an object" {
            path: NcRolePath "The object",
            dependencyPaths: NcRolePath [sequence]
                "Other objects this one depends on, which should be restored together with it",
            allowedMembersClasses: NcClassId [sequence]
                "Classes of objects which may be members of this block. Empty if the object is \
                 not a block",
            values: NcPropertyHolder [sequence] "The properties",
            isRebuildable: NcBoolean
                "Whether Rebuild may change read-only properties, and in case of a block add and \
                 remove members",
        }),
        model::struct_type!(NcObjectPropertiesSetValidation
            "The result of restoring or validating an object" {
            path: NcRolePath "The object",
            status: NcRestoreValidationStatus "Status",
            notices: NcPropertyRestoreNotice [sequence]
                "Problems with individual properties. There may also be warnings if the status is \
                 Ok",
            statusMessage: NcString [nullable] "Details regarding the status",
        }),
        model::struct_type!(NcPropertyHolder "The value of a property" {
            id: NcPropertyId "The property",
            descriptor: NcPropertyDescriptor [nullable] "Description of the property, if requested",
            value: Any [nullable] "The value, may be null",
        }),
        model::struct_type!(NcPropertyRestoreNotice
            "A problem with a property when restoring an object" {
            id: NcPropertyId "The property",
            name: NcName "Name of the property",
            noticeType: NcPropertyRestoreNoticeType "Severity",
            noticeMessage: NcString "Message",
        }),
        model::enum_type!(NcPropertyRestoreNoticeType "The severity of a problem with a property" {
            Warning = 300
                "The object can be restored regardless, e.g. without changing the property",
            Error = 400 "The object can't be restored",
        }),
        model::enum_type!(NcRestoreMode "The changes permitted when restoring a data set" {
            Modify = 0 "Only change writable properties of existing objects",
            Rebuild = 1
                "Also change read-only properties of rebuildable objects, and add and remove \
                 members of rebuildable blocks",
        }),
        model::enum_type!(NcRestoreValidationStatus "Whether an object could be restored" {
            Ok = 200 "The object was restored",
            Failed = 400 "The object could not be restored",
            NotFound = 404 "The object does not exist and can't be created",
            DeviceError = 500
                "The object could not be restored because of an internal error of the device",
        }),
    ]
}
