use crate::common::{Extensions, open_int_enum, required_nullable};
use crate::ms_05_02::v1_0::{NcClassId, NcName, NcPropertyDescriptor, NcPropertyId, NcRolePath};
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
