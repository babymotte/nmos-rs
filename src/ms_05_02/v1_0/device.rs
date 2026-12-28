use super::{NcOrganizationId, NcUri, NcUuid};
use crate::common::{Extensions, open_int_enum, required_nullable};
use serde::{Deserialize, Serialize};

/// The manufacturer of a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcManufacturer {
    /// Name
    pub name: String,
    /// IEEE OUI or CID
    #[serde(deserialize_with = "required_nullable")]
    pub organization_id: Option<NcOrganizationId>,
    /// URL of the website
    #[serde(deserialize_with = "required_nullable")]
    pub website: Option<NcUri>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The product a device is an instance of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcProduct {
    /// Name
    pub name: String,
    /// The manufacturer's unique key, e.g. model number or SKU
    pub key: String,
    /// The manufacturer's revision level code
    pub revision_level: String,
    /// Name of the brand under which the product is sold
    #[serde(deserialize_with = "required_nullable")]
    pub brand_name: Option<String>,
    /// UUID of the product, not of the individual device
    #[serde(deserialize_with = "required_nullable")]
    pub uuid: Option<NcUuid>,
    /// Description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

open_int_enum! {
    /// Generic operational state of a device.
    NcDeviceGenericState {
        /// Unknown
        Unknown = 0,
        /// Normal operation
        NormalOperation = 1,
        /// The device is initializing
        Initializing = 2,
        /// The device is performing a software or firmware update
        Updating = 3,
        /// The device is experiencing a licensing error
        LicensingError = 4,
        /// The device is experiencing an internal error
        InternalError = 5,
    }
}

/// Operational state of a device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcDeviceOperationalState {
    /// Generic state
    pub generic: NcDeviceGenericState,
    /// Details specific to the device
    #[serde(deserialize_with = "required_nullable")]
    pub device_specific_details: Option<String>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

open_int_enum! {
    /// Reason for the most recent reset of a device.
    NcResetCause {
        /// Unknown
        Unknown = 0,
        /// Power on
        PowerOn = 1,
        /// Internal error
        InternalError = 2,
        /// Upgrade
        Upgrade = 3,
        /// Request by a controller
        ControllerRequest = 4,
        /// Manual request from the front panel
        ManualReset = 5,
    }
}
