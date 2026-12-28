//! AMWA IS-09 v1.0, see <https://specs.amwa.tv/is-09/v1.0>

#[doc(inline)]
pub use crate::common::{ErrorResponse, ResourceCore};

use crate::common::{ApiVersion, Extensions, present};
use serde::{Deserialize, Serialize};

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// The response to `GET /`.
pub const BASE: [&str; 1] = ["global/"];

/// The port of a [syslog](Global::syslog) server, unless specified otherwise.
pub const DEFAULT_SYSLOG_PORT: u16 = 514;

/// The port of a [syslog v2](Global::syslogv2) server, unless specified otherwise.
pub const DEFAULT_SYSLOGV2_PORT: u16 = 6514;

/// The global configuration parameters. The response to `GET /global`.
///
/// The [`id`](ResourceCore::id) identifies the system and is expected not to change during its
/// lifetime. Nodes should compare it and the [`version`](ResourceCore::version) with those of their
/// last start-up in order to find out whether the environment has changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Global {
    /// Attributes common to all resources
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Parameters related to IS-04
    pub is04: Is04,
    /// Parameters related to PTP
    pub ptp: Ptp,
    /// Syslog server which uses TLS (RFC 5425), see [`syslogv2_address`](Self::syslogv2_address)
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub syslogv2: Option<SyslogServer>,
    /// Syslog server which uses UDP (RFC 5426), see [`syslog_address`](Self::syslog_address)
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub syslog: Option<SyslogServer>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl Global {
    /// Hostname and port of the syslog server which uses TLS, taking the default port into account.
    ///
    /// Returns `None` if there is no such server or if its hostname is missing.
    pub fn syslogv2_address(&self) -> Option<(&str, u16)> {
        self.syslogv2.as_ref()?.address(DEFAULT_SYSLOGV2_PORT)
    }

    /// Hostname and port of the syslog server which uses UDP, taking the default port into account.
    ///
    /// Returns `None` if there is no such server or if its hostname is missing.
    pub fn syslog_address(&self) -> Option<(&str, u16)> {
        self.syslog.as_ref()?.address(DEFAULT_SYSLOG_PORT)
    }
}

/// Parameters related to IS-04.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Is04 {
    /// Interval in seconds at which nodes should send heartbeats to the Registration API, from 1 to
    /// 1000
    pub heartbeat_interval: u32,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// An interval of 5 seconds
impl Default for Is04 {
    fn default() -> Self {
        Self {
            heartbeat_interval: 5,
            extensions: Extensions::new(),
        }
    }
}

/// Parameters related to PTP (IEEE 1588-2008 or later).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ptp {
    /// Number of announce intervals without an announce message before a timeout is declared, from 2
    /// to 10
    pub announce_receipt_timeout: u8,
    /// Domain number, from 0 to 127
    pub domain_number: u8,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// The address of a syslog server (RFC 5424).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SyslogServer {
    /// Hostname or IP address
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub hostname: Option<String>,
    /// Port number. The default depends on the protocol, see [`DEFAULT_SYSLOG_PORT`] and
    /// [`DEFAULT_SYSLOGV2_PORT`]
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub port: Option<u16>,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl SyslogServer {
    fn address(&self, default_port: u16) -> Option<(&str, u16)> {
        Some((self.hostname.as_deref()?, self.port.unwrap_or(default_port)))
    }
}
