use crate::common::{Extensions, Tags, TaiTimestamp};
use serde::{Deserialize, Serialize};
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

/// The type of a resource.
pub(crate) enum ResourceType {
    Node,
    Device,
    Source,
    Flow,
    Sender,
    Receiver,
}

impl ResourceType {
    /// Determines the type of a resource based on its attributes.
    ///
    /// Only considers attributes which are required in all versions of the specification. The order
    /// matters, as some of them are not exclusive to a single type.
    pub(crate) fn detect(attributes: &Extensions) -> Option<Self> {
        let has = |key| attributes.contains_key(key);
        if has("services") {
            Some(Self::Node)
        } else if has("node_id") {
            Some(Self::Device)
        } else if has("source_id") {
            Some(Self::Flow)
        } else if has("parents") {
            // also required for flows
            Some(Self::Source)
        } else if has("manifest_href") {
            Some(Self::Sender)
        } else if has("transport") {
            // also required for senders
            Some(Self::Receiver)
        } else {
            None
        }
    }
}

/// Defines `Resource` in terms of the types of the respective version.
macro_rules! define_resource {
    () => {
        use super::{Device, Flow, Node, Receiver, ResourceCore, Sender, Source};
        use crate::{common::Extensions, is_04::shared::ResourceType};
        use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned, de::Error};
        use serde_json::Value;
        use uuid::Uuid;

        /// Any of the IS-04 resources.
        ///
        /// The JSON representation is that of the contained resource without any indication of its
        /// type. When deserializing, the type is determined by looking for an attribute which is
        /// characteristic for one type of resource.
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
                match ResourceType::detect(&attributes) {
                    Some(ResourceType::Node) => resource(attributes).map(Self::Node),
                    Some(ResourceType::Device) => resource(attributes).map(Self::Device),
                    Some(ResourceType::Source) => resource(attributes).map(Self::Source),
                    Some(ResourceType::Flow) => resource(attributes).map(Self::Flow),
                    Some(ResourceType::Sender) => resource(attributes).map(Self::Sender),
                    Some(ResourceType::Receiver) => resource(attributes).map(Self::Receiver),
                    None => Err(D::Error::custom("not an IS-04 resource")),
                }
            }
        }

        impl From<Node> for Resource {
            fn from(value: Node) -> Self {
                Self::Node(value)
            }
        }

        impl From<Device> for Resource {
            fn from(value: Device) -> Self {
                Self::Device(value)
            }
        }

        impl From<Source> for Resource {
            fn from(value: Source) -> Self {
                Self::Source(value)
            }
        }

        impl From<Flow> for Resource {
            fn from(value: Flow) -> Self {
                Self::Flow(value)
            }
        }

        impl From<Sender> for Resource {
            fn from(value: Sender) -> Self {
                Self::Sender(value)
            }
        }

        impl From<Receiver> for Resource {
            fn from(value: Receiver) -> Self {
                Self::Receiver(value)
            }
        }
    };
}
pub(crate) use define_resource;
