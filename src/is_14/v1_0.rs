//! AMWA IS-14 v1.0, see <https://specs.amwa.tv/is-14/branches/v1.0.x>

mod datatypes;
mod path;

pub use datatypes::*;
pub use path::*;

use crate::common::{ApiVersion, Extensions};
use crate::ms_05_02::v1_0::{Method, NcClassDescriptor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// The response to `GET /`.
pub const BASE: [&str; 1] = ["rolePaths/"];

/// The response to `GET /rolePaths/{rolePath}`.
pub const OBJECT: [&str; 4] = ["bulkProperties/", "descriptor/", "methods/", "properties/"];

/// The response to `GET /rolePaths/{rolePath}/properties/{propertyId}`.
pub const PROPERTY: [&str; 2] = ["descriptor/", "value/"];

/// The body of `PUT /rolePaths/{rolePath}/properties/{propertyId}/value`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyValueRequest {
    /// The new value, may be `null`
    pub value: Value,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl PropertyValueRequest {
    /// Creates a request.
    pub fn new(value: impl Into<Value>) -> Self {
        Self {
            value: value.into(),
            extensions: Extensions::new(),
        }
    }
}

/// The body of `PATCH /rolePaths/{rolePath}/methods/{methodId}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodRequest {
    /// Arguments by name. Empty if the method doesn't have any parameters
    pub arguments: serde_json::Map<String, Value>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl MethodRequest {
    /// Creates a request from a method and its arguments. The ID of the method, which is part of
    /// the URL, is [`Method::ID`].
    ///
    /// Fails if the arguments can't be represented as a JSON object.
    ///
    /// ```
    /// use nmos_rs::is_14::v1_0::MethodRequest;
    /// use nmos_rs::ms_05_02::v1_0::{Method, classes::nc_block::GetMemberDescriptors};
    ///
    /// let request = MethodRequest::new(&GetMemberDescriptors { recurse: true })?;
    /// assert_eq!(serde_json::to_string(&request)?, r#"{"arguments":{"recurse":true}}"#);
    /// assert_eq!(GetMemberDescriptors::ID.to_string(), "2m1");
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn new<M: Method>(method: &M) -> Result<Self, serde_json::Error> {
        Ok(Self {
            arguments: serde_json::from_value(serde_json::to_value(method)?)?,
            extensions: Extensions::new(),
        })
    }

    /// The arguments of the given method, which has to be the one specified by the URL. Fails if
    /// they are of the wrong type.
    pub fn arguments_of<M: Method>(&self) -> Result<M, serde_json::Error> {
        serde_json::from_value(Value::Object(self.arguments.clone()))
    }
}

/// The query parameters of `GET /rolePaths/{rolePath}/bulkProperties`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BulkPropertiesQuery {
    /// Whether to include nested objects. `true` if missing
    pub recurse: bool,
    /// Whether to include the descriptors of properties, and the class manager if it is one of the
    /// requested objects. `true` if missing
    pub include_descriptors: bool,
}

/// Includes nested objects and descriptors
impl Default for BulkPropertiesQuery {
    fn default() -> Self {
        Self {
            recurse: true,
            include_descriptors: true,
        }
    }
}

/// The body of `PATCH /rolePaths/{rolePath}/bulkProperties`, which validates a data set, and
/// `PUT /rolePaths/{rolePath}/bulkProperties`, which restores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BulkPropertiesRequest {
    /// The arguments
    pub arguments: BulkPropertiesArguments,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl BulkPropertiesRequest {
    /// Creates a request.
    pub fn new(data_set: NcBulkPropertiesHolder, recurse: bool, mode: NcRestoreMode) -> Self {
        Self {
            arguments: BulkPropertiesArguments {
                data_set,
                recurse,
                restore_mode: mode,
                extensions: Extensions::new(),
            },
            extensions: Extensions::new(),
        }
    }
}

/// The arguments of a [`BulkPropertiesRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkPropertiesArguments {
    /// The data set, e.g. a backup. It may contain objects other than the requested ones, which are
    /// ignored
    pub data_set: NcBulkPropertiesHolder,
    /// Whether to include objects nested in the one specified by the URL
    pub recurse: bool,
    /// Whether to permit structural changes
    pub restore_mode: NcRestoreMode,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The standard descriptor of `NcBulkPropertiesManager`, see
/// [`ms_05_02`](crate::ms_05_02::v1_0::class_descriptors).
pub fn class_descriptors() -> Vec<NcClassDescriptor> {
    vec![classes::nc_bulk_properties_manager::descriptor()]
}

/// The classes: identifiers, descriptors, and the arguments of their methods.
pub mod classes {
    /// `NcBulkPropertiesManager`: provides the functionality of the endpoint `bulkProperties` via
    /// MS-05-02 methods. It is derived from
    /// [`NcManager`](crate::ms_05_02::v1_0::classes::nc_manager).
    pub mod nc_bulk_properties_manager {
        use super::super::{
            NcBulkPropertiesHolder, NcObjectPropertiesSetValidation, NcRestoreMode,
        };
        use crate::ms_05_02::v1_0::{
            Method, NcClassId, NcMethodId, NcRolePath, classes::methods, model,
        };
        use serde::{Deserialize, Serialize};

        /// ID of the class.
        pub const CLASS_ID: NcClassId = NcClassId::from_static(&[1, 3, 3]);

        /// Role of the bulk properties manager, which is a member of the root block.
        pub const ROLE: &str = "BulkPropertiesManager";

        methods! {
            /// Gets the properties of one or more objects.
            GetPropertiesByPath = 3 m 1 {
                /// The object
                path: NcRolePath,
                /// Whether to include nested objects
                recurse: bool,
                /// Whether to include the descriptors of properties, and the class manager if it is
                /// one of the requested objects
                include_descriptors: bool,
            } -> NcBulkPropertiesHolder,
            /// Tells what would happen if the data set was restored, without changing anything.
            ValidateSetPropertiesByPath = 3 m 2 {
                /// The data set. It may contain objects other than the requested ones
                data_set: NcBulkPropertiesHolder,
                /// The object
                path: NcRolePath,
                /// Whether to include nested objects
                recurse: bool,
                /// Whether to permit structural changes
                restore_mode: NcRestoreMode,
            } -> Vec<NcObjectPropertiesSetValidation>,
            /// Restores the properties of one or more objects.
            SetPropertiesByPath = 3 m 3 {
                /// The data set. It may contain objects other than the requested ones
                data_set: NcBulkPropertiesHolder,
                /// The object
                path: NcRolePath,
                /// Whether to include nested objects
                recurse: bool,
                /// Whether to permit structural changes
                restore_mode: NcRestoreMode,
            } -> Vec<NcObjectPropertiesSetValidation>,
        }

        model::descriptor! {
            NcBulkPropertiesManager(ROLE) "Provides backup and restoration of properties"
            properties {}
            methods {
                GetPropertiesByPath -> NcMethodResultBulkPropertiesHolder
                    "Gets the properties of one or more objects" {
                    path: NcRolePath "The object",
                    recurse: NcBoolean "Whether to include nested objects",
                    includeDescriptors: NcBoolean
                        "Whether to include the descriptors of properties, and the class manager \
                         if it is one of the requested objects",
                }
                ValidateSetPropertiesByPath -> NcMethodResultObjectPropertiesSetValidation
                    "Tells what would happen if the data set was restored, without changing \
                     anything" {
                    dataSet: NcBulkPropertiesHolder
                        "The data set. It may contain objects other than the requested ones",
                    path: NcRolePath "The object",
                    recurse: NcBoolean "Whether to include nested objects",
                    restoreMode: NcRestoreMode "Whether to permit structural changes",
                }
                SetPropertiesByPath -> NcMethodResultObjectPropertiesSetValidation
                    "Restores the properties of one or more objects" {
                    dataSet: NcBulkPropertiesHolder
                        "The data set. It may contain objects other than the requested ones",
                    path: NcRolePath "The object",
                    recurse: NcBoolean "Whether to include nested objects",
                    restoreMode: NcRestoreMode "Whether to permit structural changes",
                }
            }
            events {}
        }
    }
}
