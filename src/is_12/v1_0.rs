//! AMWA IS-12 v1.0, see <https://specs.amwa.tv/is-12/branches/v1.0.x>

use crate::common::{ApiVersion, Extensions, open_int_enum, present, take};
use crate::ms_05_02::v1_0::{
    Method, MethodError, NcEventId, NcMethodId, NcMethodResult, NcMethodStatus, NcOid,
    NcPropertyChangedEventData, classes::nc_object,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser::SerializeMap};
use serde_json::Value;

/// The protocol version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

open_int_enum! {
    /// The type of a [`Message`].
    MessageType {
        /// Commands from controller to device
        Command = 0,
        /// Responses to commands
        CommandResponse = 1,
        /// Notifications of events from device to controller
        Notification = 2,
        /// Subscription to events of objects
        Subscription = 3,
        /// Response to a subscription
        SubscriptionResponse = 4,
        /// General error
        Error = 5,
    }
}

/// A protocol message. The kind of message is determined by the attribute `messageType`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// Commands from controller to device
    Command {
        /// The commands
        commands: Vec<Command>,
        /// Attributes not defined by the schema
        extensions: Extensions,
    },
    /// Responses to commands
    CommandResponse {
        /// The responses
        responses: Vec<CommandResponse>,
        /// Attributes not defined by the schema
        extensions: Extensions,
    },
    /// Notifications of events from device to controller
    Notification {
        /// The notifications
        notifications: Vec<Notification>,
        /// Attributes not defined by the schema
        extensions: Extensions,
    },
    /// Subscription to events of objects. Replaces the previous subscription of the controller
    Subscription {
        /// All objects whose events the controller wants to receive
        subscriptions: Vec<NcOid>,
        /// Attributes not defined by the schema
        extensions: Extensions,
    },
    /// Response to a subscription
    SubscriptionResponse {
        /// The objects which have successfully been subscribed to
        subscriptions: Vec<NcOid>,
        /// Attributes not defined by the schema
        extensions: Extensions,
    },
    /// General error, sent by devices if there can't be a [`CommandResponse`](Self::CommandResponse)
    Error {
        /// Status
        status: NcMethodStatus,
        /// Error message
        error_message: String,
        /// Attributes not defined by the schema
        extensions: Extensions,
    },
}

impl Message {
    /// Creates a command message.
    pub fn command(commands: impl IntoIterator<Item = Command>) -> Self {
        Self::Command {
            commands: commands.into_iter().collect(),
            extensions: Extensions::new(),
        }
    }

    /// Creates a command response message.
    pub fn command_response(responses: impl IntoIterator<Item = CommandResponse>) -> Self {
        Self::CommandResponse {
            responses: responses.into_iter().collect(),
            extensions: Extensions::new(),
        }
    }

    /// Creates a notification message.
    pub fn notification(notifications: impl IntoIterator<Item = Notification>) -> Self {
        Self::Notification {
            notifications: notifications.into_iter().collect(),
            extensions: Extensions::new(),
        }
    }

    /// Creates a subscription message. It has to contain all objects the controller is interested
    /// in, including those which it already has subscribed to.
    pub fn subscription(subscriptions: impl IntoIterator<Item = NcOid>) -> Self {
        Self::Subscription {
            subscriptions: subscriptions.into_iter().collect(),
            extensions: Extensions::new(),
        }
    }

    /// Creates a subscription response message.
    pub fn subscription_response(subscriptions: impl IntoIterator<Item = NcOid>) -> Self {
        Self::SubscriptionResponse {
            subscriptions: subscriptions.into_iter().collect(),
            extensions: Extensions::new(),
        }
    }

    /// Creates an error message.
    pub fn error(status: NcMethodStatus, message: impl Into<String>) -> Self {
        Self::Error {
            status,
            error_message: message.into(),
            extensions: Extensions::new(),
        }
    }

    /// The type of the message.
    pub fn message_type(&self) -> MessageType {
        match self {
            Self::Command { .. } => MessageType::Command,
            Self::CommandResponse { .. } => MessageType::CommandResponse,
            Self::Notification { .. } => MessageType::Notification,
            Self::Subscription { .. } => MessageType::Subscription,
            Self::SubscriptionResponse { .. } => MessageType::SubscriptionResponse,
            Self::Error { .. } => MessageType::Error,
        }
    }
}

impl Serialize for Message {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("messageType", &self.message_type())?;
        let extensions = match self {
            Self::Command {
                commands,
                extensions,
            } => {
                map.serialize_entry("commands", commands)?;
                extensions
            }
            Self::CommandResponse {
                responses,
                extensions,
            } => {
                map.serialize_entry("responses", responses)?;
                extensions
            }
            Self::Notification {
                notifications,
                extensions,
            } => {
                map.serialize_entry("notifications", notifications)?;
                extensions
            }
            Self::Subscription {
                subscriptions,
                extensions,
            }
            | Self::SubscriptionResponse {
                subscriptions,
                extensions,
            } => {
                map.serialize_entry("subscriptions", subscriptions)?;
                extensions
            }
            Self::Error {
                status,
                error_message,
                extensions,
            } => {
                map.serialize_entry("status", status)?;
                map.serialize_entry("errorMessage", error_message)?;
                extensions
            }
        };
        for (name, value) in extensions {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Message {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut object = Extensions::deserialize(deserializer)?;
        Ok(match take(&mut object, "messageType")? {
            MessageType::Command => Self::Command {
                commands: take(&mut object, "commands")?,
                extensions: object,
            },
            MessageType::CommandResponse => Self::CommandResponse {
                responses: take(&mut object, "responses")?,
                extensions: object,
            },
            MessageType::Notification => Self::Notification {
                notifications: take(&mut object, "notifications")?,
                extensions: object,
            },
            MessageType::Subscription => Self::Subscription {
                subscriptions: take(&mut object, "subscriptions")?,
                extensions: object,
            },
            MessageType::SubscriptionResponse => Self::SubscriptionResponse {
                subscriptions: take(&mut object, "subscriptions")?,
                extensions: object,
            },
            MessageType::Error => Self::Error {
                status: take(&mut object, "status")?,
                error_message: take(&mut object, "errorMessage")?,
                extensions: object,
            },
            MessageType::Other(value) => {
                return Err(de::Error::custom(format_args!(
                    "unknown type of message: {value}"
                )));
            }
        })
    }
}

/// A method call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Command {
    /// Identifies the [response](CommandResponse::handle), at least 1
    pub handle: u16,
    /// The object
    pub oid: NcOid,
    /// The method of the object
    pub method_id: NcMethodId,
    /// Arguments by name, may be missing if the method doesn't have any parameters
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub arguments: Option<serde_json::Map<String, Value>>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl Command {
    /// Creates a command from a method and its arguments.
    ///
    /// Fails if the arguments can't be represented as a JSON object.
    pub fn new<M: Method>(handle: u16, oid: NcOid, method: &M) -> Result<Self, serde_json::Error> {
        Ok(Self {
            handle,
            oid,
            method_id: M::ID,
            arguments: serde_json::from_value(serde_json::to_value(method)?)?,
            extensions: Extensions::new(),
        })
    }

    /// The arguments of the given method. Fails if they are missing or of the wrong type.
    ///
    /// This does not check the [`method_id`](Self::method_id), which is supposed to be used for
    /// choosing the method:
    ///
    /// ```
    /// use nmos_rs::is_12::v1_0::{Command, CommandResponse};
    /// use nmos_rs::ms_05_02::v1_0::classes::nc_object::{Get, Set, properties::OID};
    /// use nmos_rs::ms_05_02::v1_0::{Method, NcMethodResult, NcMethodStatus};
    ///
    /// fn execute(command: &Command) -> Result<NcMethodResult, serde_json::Error> {
    ///     match command.method_id {
    ///         Get::ID => match command.arguments_of::<Get>()?.id {
    ///             OID => NcMethodResult::with_value(&command.oid),
    ///             id => Ok(NcMethodResult::error(
    ///                 NcMethodStatus::PropertyNotImplemented,
    ///                 format!("unknown property: {id}"),
    ///             )),
    ///         },
    ///         Set::ID => Ok(NcMethodResult::error(NcMethodStatus::Readonly, "read-only")),
    ///         id => Ok(NcMethodResult::error(
    ///             NcMethodStatus::MethodNotImplemented,
    ///             format!("unknown method: {id}"),
    ///         )),
    ///     }
    /// }
    ///
    /// let command = Command::new(5, 7777, &Get { id: OID })?;
    /// let result = execute(&command)
    ///     .unwrap_or_else(|e| NcMethodResult::error(NcMethodStatus::ParameterError, e.to_string()));
    /// let response = CommandResponse::new(command.handle, result);
    /// assert_eq!(response.result_of::<Get>().unwrap(), 7777);
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn arguments_of<M: Method>(&self) -> Result<M, serde_json::Error> {
        let arguments = self.arguments.clone().unwrap_or_default();
        serde_json::from_value(Value::Object(arguments))
    }
}

/// The response to a [`Command`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandResponse {
    /// The [handle](Command::handle) of the command
    pub handle: u16,
    /// Result of the method call
    pub result: NcMethodResult,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl CommandResponse {
    /// Creates a response.
    pub fn new(handle: u16, result: NcMethodResult) -> Self {
        Self {
            handle,
            result,
            extensions: Extensions::new(),
        }
    }

    /// The value returned by the given method, see [`NcMethodResult::into_value`].
    ///
    /// The method has to be the one of the command with the same handle.
    pub fn result_of<M: Method>(self) -> Result<M::Value, MethodError> {
        self.result.into_value()
    }
}

/// Notification of an event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    /// The object which emitted the event
    pub oid: NcOid,
    /// The event, i.e. [`PROPERTY_CHANGED`](nc_object::events::PROPERTY_CHANGED)
    pub event_id: NcEventId,
    /// Data of the event. The schema only permits those of the event mentioned above
    pub event_data: NcPropertyChangedEventData,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl Notification {
    /// Creates a notification of a changed property.
    pub fn property_changed(oid: NcOid, event_data: NcPropertyChangedEventData) -> Self {
        Self {
            oid,
            event_id: nc_object::events::PROPERTY_CHANGED,
            event_data,
            extensions: Extensions::new(),
        }
    }
}
