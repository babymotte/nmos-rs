use super::{Device, Flow, Node, Receiver, Sender, Source};
use crate::common::{Extensions, Tags, TaiTimestamp};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned, de::Error};
use serde_json::Value;
use uuid::Uuid;

/// The attributes common to all resources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceCore {
    /// Globally unique identifier
    pub id: Uuid,
    /// The instant at which an attribute of the resource last changed
    pub version: TaiTimestamp,
    /// Freeform label
    pub label: String,
    /// Detailed description
    pub description: String,
    /// Freeform tags
    pub tags: Tags,
}

/// Any of the IS-04 resources.
///
/// The JSON representation is that of the contained resource without any indication of its type.
/// When deserializing, the type is determined by looking for an attribute which is required for one
/// type of resource and not defined for the others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
#[allow(missing_docs)]
pub enum Resource {
    Node(Node),
    Device(Device),
    Source(Source),
    Flow(Flow),
    Sender(Sender),
    Receiver(Receiver),
}

impl Resource {
    /// The attributes common to all resources.
    pub fn core(&self) -> &ResourceCore {
        match self {
            Self::Node(node) => &node.core,
            Self::Device(device) => &device.core,
            Self::Source(source) => &source.core,
            Self::Flow(flow) => &flow.core,
            Self::Sender(sender) => &sender.core,
            Self::Receiver(receiver) => &receiver.core,
        }
    }

    /// The globally unique identifier of the resource.
    pub fn id(&self) -> Uuid {
        self.core().id
    }
}

impl<'de> Deserialize<'de> for Resource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        fn resource<T: DeserializeOwned, E: Error>(attributes: Extensions) -> Result<T, E> {
            serde_json::from_value(Value::Object(attributes)).map_err(E::custom)
        }

        let attributes = Extensions::deserialize(deserializer)?;
        let has = |key| attributes.contains_key(key);

        if has("api") {
            resource(attributes).map(Self::Node)
        } else if has("node_id") {
            resource(attributes).map(Self::Device)
        } else if has("clock_name") {
            resource(attributes).map(Self::Source)
        } else if has("source_id") {
            resource(attributes).map(Self::Flow)
        } else if has("manifest_href") {
            resource(attributes).map(Self::Sender)
        } else if has("transport") {
            // also required for senders, which have been ruled out above
            resource(attributes).map(Self::Receiver)
        } else {
            Err(D::Error::custom("not an IS-04 resource"))
        }
    }
}

macro_rules! impl_from {
    ($($name:ident),+) => {
        $(
            impl From<$name> for Resource {
                fn from(value: $name) -> Self {
                    Self::$name(value)
                }
            }
        )+
    };
}

impl_from!(Node, Device, Source, Flow, Sender, Receiver);
