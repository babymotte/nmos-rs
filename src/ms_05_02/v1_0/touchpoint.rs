use super::NcUuid;
use crate::common::{Extensions, open_enum, take};
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeMap};

/// Associates an object with a resource of another context, e.g. with an IS-04 receiver.
///
/// The kind of touchpoint is determined by the attribute `contextNamespace`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NcTouchpoint {
    /// A resource of IS-04, IS-05 or IS-07. The namespace is [`x-nmos`](Self::NMOS)
    Nmos(NcTouchpointNmos),
    /// An input or output of IS-08. The namespace is
    /// [`x-nmos/channelmapping`](Self::NMOS_CHANNEL_MAPPING)
    NmosChannelMapping(NcTouchpointNmosChannelMapping),
    /// A touchpoint with any other namespace
    Other(NcTouchpointOther),
}

/// A touchpoint for a resource of IS-04, IS-05 or IS-07.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NcTouchpointNmos {
    /// The resource
    pub resource: NcTouchpointResourceNmos,
    /// Attributes not defined by the specification
    pub extensions: Extensions,
}

/// A touchpoint for an input or output of IS-08.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NcTouchpointNmosChannelMapping {
    /// The input or output
    pub resource: NcTouchpointResourceNmosChannelMapping,
    /// Attributes not defined by the specification
    pub extensions: Extensions,
}

/// A touchpoint with a namespace not defined by the specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NcTouchpointOther {
    /// The namespace
    pub context_namespace: String,
    /// All other attributes, including the resource
    pub extensions: Extensions,
}

impl NcTouchpoint {
    /// The namespace of [`Nmos`](Self::Nmos).
    pub const NMOS: &str = "x-nmos";

    /// The namespace of [`NmosChannelMapping`](Self::NmosChannelMapping).
    pub const NMOS_CHANNEL_MAPPING: &str = "x-nmos/channelmapping";

    /// Creates a touchpoint for a resource of IS-04, IS-05 or IS-07.
    pub fn nmos(resource_type: NcTouchpointResourceNmosType, id: NcUuid) -> Self {
        Self::Nmos(NcTouchpointNmos {
            resource: NcTouchpointResourceNmos {
                resource_type,
                id,
                extensions: Extensions::new(),
            },
            extensions: Extensions::new(),
        })
    }

    /// Creates a touchpoint for an input or output of IS-08.
    pub fn nmos_channel_mapping(
        resource_type: NcTouchpointResourceNmosChannelMappingType,
        id: NcUuid,
        io_id: impl Into<String>,
    ) -> Self {
        Self::NmosChannelMapping(NcTouchpointNmosChannelMapping {
            resource: NcTouchpointResourceNmosChannelMapping {
                resource_type,
                id,
                io_id: io_id.into(),
                extensions: Extensions::new(),
            },
            extensions: Extensions::new(),
        })
    }

    /// The namespace.
    pub fn context_namespace(&self) -> &str {
        match self {
            Self::Nmos(_) => Self::NMOS,
            Self::NmosChannelMapping(_) => Self::NMOS_CHANNEL_MAPPING,
            Self::Other(touchpoint) => &touchpoint.context_namespace,
        }
    }
}

impl Serialize for NcTouchpoint {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("contextNamespace", self.context_namespace())?;
        let extensions = match self {
            Self::Nmos(touchpoint) => {
                map.serialize_entry("resource", &touchpoint.resource)?;
                &touchpoint.extensions
            }
            Self::NmosChannelMapping(touchpoint) => {
                map.serialize_entry("resource", &touchpoint.resource)?;
                &touchpoint.extensions
            }
            Self::Other(touchpoint) => &touchpoint.extensions,
        };
        for (name, value) in extensions {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for NcTouchpoint {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut object = Extensions::deserialize(deserializer)?;
        let context_namespace: String = take(&mut object, "contextNamespace")?;
        Ok(match context_namespace.as_str() {
            Self::NMOS => Self::Nmos(NcTouchpointNmos {
                resource: take(&mut object, "resource")?,
                extensions: object,
            }),
            Self::NMOS_CHANNEL_MAPPING => {
                Self::NmosChannelMapping(NcTouchpointNmosChannelMapping {
                    resource: take(&mut object, "resource")?,
                    extensions: object,
                })
            }
            _ => Self::Other(NcTouchpointOther {
                context_namespace,
                extensions: object,
            }),
        })
    }
}

open_enum! {
    /// The type of an [`NcTouchpointResourceNmos`].
    NcTouchpointResourceNmosType {
        /// IS-04 node
        Node = "node",
        /// IS-04 device
        Device = "device",
        /// IS-04 source
        Source = "source",
        /// IS-04 flow
        Flow = "flow",
        /// IS-04 sender
        Sender = "sender",
        /// IS-04 receiver
        Receiver = "receiver",
    }
}

open_enum! {
    /// The type of an [`NcTouchpointResourceNmosChannelMapping`].
    NcTouchpointResourceNmosChannelMappingType {
        /// IS-08 input
        Input = "input",
        /// IS-08 output
        Output = "output",
    }
}

/// A resource of IS-04, IS-05 or IS-07.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcTouchpointResourceNmos {
    /// Type of the resource
    pub resource_type: NcTouchpointResourceNmosType,
    /// ID of the resource
    pub id: NcUuid,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// An input or output of IS-08.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcTouchpointResourceNmosChannelMapping {
    /// Whether this is an input or an output
    pub resource_type: NcTouchpointResourceNmosChannelMappingType,
    /// ID of the NMOS resource
    pub id: NcUuid,
    /// ID of the input or output
    pub io_id: String,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}
