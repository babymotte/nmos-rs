use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

/// The response to `GET /`.
pub const BASE: [&str; 2] = ["resource/", "health/"];

/// The response to `GET` and `POST /health/nodes/{nodeId}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// TAI time in seconds at which the server recorded the heartbeat
    #[serde(
        serialize_with = "serialize_secs",
        deserialize_with = "deserialize_secs"
    )]
    pub health: u64,
}

fn serialize_secs<S: Serializer>(secs: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(secs)
}

fn deserialize_secs<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    String::deserialize(deserializer)?
        .parse()
        .map_err(D::Error::custom)
}

/// Defines the requests and responses specific to the Registration API of the respective version.
macro_rules! define_registration_api {
    () => {
        pub use crate::is_04::shared::registration_api::{BASE, HealthResponse};

        use super::{Device, Flow, Node, Receiver, Resource, Sender, Source};
        use serde::{Deserialize, Serialize};

        /// The body of `POST /resource`, which registers or updates a resource.
        ///
        /// The response consists of the plain [`Resource`].
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct RegistrationRequest(#[serde(with = "TaggedResource")] pub Resource);

        /// Mirrors [`Resource`] with an explicit type.
        #[derive(Serialize, Deserialize)]
        #[serde(
            remote = "Resource",
            tag = "type",
            content = "data",
            rename_all = "lowercase"
        )]
        enum TaggedResource {
            Node(Node),
            Device(Device),
            Source(Source),
            Flow(Flow),
            Sender(Sender),
            Receiver(Receiver),
        }

        impl<T: Into<Resource>> From<T> for RegistrationRequest {
            fn from(value: T) -> Self {
                Self(value.into())
            }
        }
    };
}
pub(crate) use define_registration_api;
