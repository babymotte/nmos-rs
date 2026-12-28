use super::NcMethodId;
use crate::common::{Extensions, open_int_enum, present};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::fmt;

open_int_enum! {
    /// The status of a method call.
    NcMethodStatus {
        /// The call was successful
        Ok = 200,
        /// The call was successful, but the property is deprecated
        PropertyDeprecated = 298,
        /// The call was successful, but the method is deprecated
        MethodDeprecated = 299,
        /// The command is malformed
        BadCommandFormat = 400,
        /// The client is not authorized
        Unauthorized = 401,
        /// The object does not exist
        BadOid = 404,
        /// Attempt to change a read-only state
        Readonly = 405,
        /// The call is invalid in the current context, e.g. because the object is disabled
        InvalidRequest = 406,
        /// There is a conflict with the current state of the device
        Conflict = 409,
        /// Something was too big
        BufferOverflow = 413,
        /// The index is out of bounds
        IndexOutOfBounds = 414,
        /// A parameter does not meet the expectations, e.g. because of its type
        ParameterError = 417,
        /// The object is locked
        Locked = 423,
        /// Internal error of the device
        DeviceError = 500,
        /// The object does not implement the method
        MethodNotImplemented = 501,
        /// The object does not implement the property
        PropertyNotImplemented = 502,
        /// The device is not ready to handle commands
        NotReady = 503,
        /// The call did not finish within the allotted time
        Timeout = 504,
    }
}

impl NcMethodStatus {
    /// Whether the call was successful, i.e. whether the status is in the range from 200 to 299.
    pub fn is_success(self) -> bool {
        (200..300).contains(&u16::from(self))
    }
}

impl fmt::Display for NcMethodStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Other(value) => write!(f, "{value}"),
            _ => write!(f, "{} {self:?}", u16::from(*self)),
        }
    }
}

/// A method of a class. Implemented by types which contain the arguments of a method call.
///
/// The methods of the standard classes are defined in [`classes`](super::classes). Implement this
/// trait in order to add methods of other classes.
pub trait Method: Serialize + DeserializeOwned {
    /// ID of the method.
    const ID: NcMethodId;

    /// Type of the [value](NcMethodResult::value) returned by the method, `()` if there is none.
    type Value: Serialize + DeserializeOwned;
}

/// The result of a method call.
///
/// This type represents all of the result datatypes: `NcMethodResult` only consists of a status,
/// `NcMethodResultError` has an additional error message, and all others have a value.
/// [`Method::Value`] is the type of the value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcMethodResult {
    /// Status
    pub status: NcMethodStatus,
    /// The returned value. `null` (`Some(Value::Null)`) is not the same as no value (`None`)
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub value: Option<Value>,
    /// Error message, required if the call was not successful
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub error_message: Option<String>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl NcMethodResult {
    /// Result of a successful call of a method which does not return a value.
    pub fn ok() -> Self {
        Self {
            status: NcMethodStatus::Ok,
            value: None,
            error_message: None,
            extensions: Extensions::new(),
        }
    }

    /// Result of a successful call of a method which returns a value.
    ///
    /// Fails if the value can't be represented as JSON.
    pub fn with_value<T: Serialize + ?Sized>(value: &T) -> Result<Self, serde_json::Error> {
        Ok(Self {
            value: Some(serde_json::to_value(value)?),
            ..Self::ok()
        })
    }

    /// Result of a failed call.
    pub fn error(status: NcMethodStatus, message: impl Into<String>) -> Self {
        Self {
            status,
            error_message: Some(message.into()),
            ..Self::ok()
        }
    }

    /// The returned value, or an error if the call was not successful or the value is not of the
    /// expected type. A missing value is treated like `null`.
    ///
    /// ```
    /// use nmos_rs::ms_05_02::v1_0::{NcMethodResult, NcMethodStatus};
    ///
    /// let result = NcMethodResult::with_value("Input 1")?;
    /// assert_eq!(result.into_value::<String>().unwrap(), "Input 1");
    ///
    /// let result = NcMethodResult::error(NcMethodStatus::BadOid, "no such object");
    /// let error = result.into_value::<String>().unwrap_err();
    /// assert_eq!(error.to_string(), "method call failed with status 404 BadOid: no such object");
    /// # Ok::<(), nmos_rs::serde_json::Error>(())
    /// ```
    pub fn into_value<T: DeserializeOwned>(self) -> Result<T, MethodError> {
        if self.status.is_success() {
            Ok(serde_json::from_value(self.value.unwrap_or_default())?)
        } else {
            Err(MethodError::Failed {
                status: self.status,
                message: self.error_message.unwrap_or_default(),
            })
        }
    }
}

/// A method call did not return the expected value, see [`NcMethodResult::into_value`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MethodError {
    /// The call was not successful
    #[error("method call failed with status {status}: {message}")]
    Failed {
        /// Status
        status: NcMethodStatus,
        /// Error message, empty if missing
        message: String,
    },
    /// The value is not of the expected type
    #[error("unexpected value: {0}")]
    InvalidValue(#[from] serde_json::Error),
}
