use super::ClockName;
use crate::common::{ClockIdentity, Extensions, MacAddress};
use serde::{Deserialize, Serialize};

/// The protocol of an `Endpoint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// HTTP
    Http,
    /// HTTPS
    Https,
}

/// A clock provided by a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ref_type", rename_all = "lowercase")]
pub enum Clock {
    /// A clock without external reference
    Internal(InternalClock),
    /// A clock referenced to PTP
    Ptp(PtpClock),
}

impl Clock {
    /// The name of the clock.
    pub fn name(&self) -> &ClockName {
        match self {
            Self::Internal(clock) => &clock.name,
            Self::Ptp(clock) => &clock.name,
        }
    }
}

/// A clock without external reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InternalClock {
    /// Name of the clock, unique within the node
    pub name: ClockName,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// A clock referenced to PTP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtpClock {
    /// Name of the clock, unique within the node
    pub name: ClockName,
    /// Whether the reference is synchronized to TAI
    pub traceable: bool,
    /// Version of PTP
    pub version: PtpVersion,
    /// Identity of the grandmaster
    pub gmid: ClockIdentity,
    /// Whether the clock is locked to the reference
    pub locked: bool,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The version of PTP used by a [`PtpClock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PtpVersion {
    /// PTPv2, the only version permitted by the specification
    #[serde(rename = "IEEE1588-2008")]
    Ieee1588_2008,
}

/// A chassis or port ID as signalled via LLDP.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LldpId {
    /// A MAC address
    Mac(MacAddress),
    /// Anything else
    Other(String),
}
