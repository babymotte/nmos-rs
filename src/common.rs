//! Building blocks shared by several NMOS specifications.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::{collections::BTreeMap, fmt, str::FromStr};

/// Attributes that are not part of the respective JSON schema.
///
/// NMOS resources may carry attributes defined elsewhere, e.g. in the NMOS Parameter Registers,
/// in a BCP document or by a vendor. They are collected here rather than being dropped, so a
/// resource can be deserialized and serialized again without losing information.
///
/// Do not insert keys that exist as regular struct fields: they would be serialized twice.
pub type Extensions = serde_json::Map<String, serde_json::Value>;

/// Freeform tags. Each tag name maps to any number of values.
pub type Tags = BTreeMap<String, Vec<String>>;

/// A string did not have the format required by the NMOS specifications.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid {expected}: {value:?}")]
pub struct ParseError {
    expected: &'static str,
    value: String,
}

impl ParseError {
    pub(crate) fn new(expected: &'static str, value: &str) -> Self {
        Self {
            expected,
            value: value.to_owned(),
        }
    }
}

/// Implements `Serialize`/`Deserialize` in terms of `Display`/`FromStr`.
macro_rules! serde_as_string {
    ($name:ident) => {
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                String::deserialize(deserializer)?
                    .parse()
                    .map_err(de::Error::custom)
            }
        }
    };
}

/// Defines an enum for a string value whose set of permitted values may grow over time.
/// Values without a dedicated variant are preserved in `Other`.
macro_rules! open_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $($(#[$variant_meta:meta])* $variant:ident = $value:literal,)+ }
    ) => {
        $(#[$meta])*
        ///
        /// This set of values is extensible. Create values from strings using `From`, which picks
        /// the dedicated variant if there is one, instead of constructing `Other` directly.
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[$variant_meta])*
                #[doc = concat!("`", $value, "`")]
                $variant,
            )+
            /// Any value without a dedicated variant.
            Other(String),
        }

        impl $name {
            /// The value as it appears in JSON.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $value,)+
                    Self::Other(value) => value,
                }
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                match value.as_str() {
                    $($value => Self::$variant,)+
                    _ => Self::Other(value),
                }
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                value.to_owned().into()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <String as serde::Deserialize>::deserialize(deserializer).map(Into::into)
            }
        }
    };
}
#[cfg(any(feature = "is-04", feature = "ms-05-02"))]
pub(crate) use open_enum;

/// Defines an enum for a 16 bit integer value whose set of permitted values may grow over time.
/// Values without a dedicated variant are preserved in `Other`.
#[cfg(feature = "ms-05-02")]
macro_rules! open_int_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $($(#[$variant_meta:meta])* $variant:ident = $value:literal,)+ }
    ) => {
        $(#[$meta])*
        ///
        /// This set of values is extensible. Create values from integers using `From`, which picks
        /// the dedicated variant if there is one, instead of constructing `Other` directly.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(
                $(#[$variant_meta])*
                #[doc = concat!("(", $value, ")")]
                $variant,
            )+
            /// Any value without a dedicated variant.
            Other(u16),
        }

        impl From<u16> for $name {
            fn from(value: u16) -> Self {
                match value {
                    $($value => Self::$variant,)+
                    _ => Self::Other(value),
                }
            }
        }

        impl From<$name> for u16 {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => $value,)+
                    $name::Other(value) => value,
                }
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_u16((*self).into())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <u16 as serde::Deserialize>::deserialize(deserializer).map(Into::into)
            }
        }
    };
}
#[cfg(feature = "ms-05-02")]
pub(crate) use open_int_enum;

/// Removes a required attribute from a JSON object and deserializes it.
#[cfg(feature = "ms-05-02")]
pub(crate) fn take<T: de::DeserializeOwned, E: de::Error>(
    object: &mut Extensions,
    name: &'static str,
) -> Result<T, E> {
    let value = object.remove(name).ok_or_else(|| E::missing_field(name))?;
    serde_json::from_value(value).map_err(|e| E::custom(format_args!("{name}: {e}")))
}

/// Deserializes a nullable attribute that must be present.
///
/// By default serde treats a missing `Option` field like `null`; using this function via
/// `deserialize_with` makes it an error instead.
pub(crate) fn required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

/// Deserializes an optional attribute that must not be `null` unless `T` permits it.
///
/// To be used with `default` and `deserialize_with`. By default serde treats `null` like a missing
/// attribute.
#[cfg(any(
    feature = "is-05",
    feature = "is-08",
    feature = "is-09",
    feature = "is-13",
    feature = "bcp-004-01",
    feature = "ms-05-02"
))]
pub(crate) fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[cfg(any(feature = "constraint-check", feature = "bcp-004-01"))]
/// Compares numbers by value, regardless of whether they are represented as integer or float.
pub(crate) fn compare(
    a: &serde_json::Number,
    b: &serde_json::Number,
) -> Option<std::cmp::Ordering> {
    match (a.as_i128(), b.as_i128()) {
        (Some(a), Some(b)) => Some(a.cmp(&b)),
        _ => a.as_f64()?.partial_cmp(&b.as_f64()?),
    }
}

/// Parses a non-empty string of ASCII digits (unlike `from_str`, this rejects a leading `+`).
fn parse_digits<T: FromStr>(s: &str) -> Option<T> {
    if s.bytes().all(|b| b.is_ascii_digit()) {
        s.parse().ok()
    } else {
        None
    }
}

/// A TAI timestamp, formatted as `<seconds>:<nanoseconds>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TaiTimestamp {
    seconds: u64,
    nanoseconds: u32,
}

impl TaiTimestamp {
    /// Creates a timestamp. Returns `None` if `nanoseconds` is a full second or more.
    pub const fn new(seconds: u64, nanoseconds: u32) -> Option<Self> {
        if nanoseconds < 1_000_000_000 {
            Some(Self {
                seconds,
                nanoseconds,
            })
        } else {
            None
        }
    }

    /// Whole seconds since the TAI epoch.
    pub const fn seconds(&self) -> u64 {
        self.seconds
    }

    /// Nanoseconds within the current second.
    pub const fn nanoseconds(&self) -> u32 {
        self.nanoseconds
    }
}

impl fmt::Display for TaiTimestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.seconds, self.nanoseconds)
    }
}

impl FromStr for TaiTimestamp {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split_once(':')
            .and_then(|(secs, nanos)| Self::new(parse_digits(secs)?, parse_digits(nanos)?))
            .ok_or_else(|| ParseError::new("TAI timestamp", s))
    }
}

serde_as_string!(TaiTimestamp);

/// An API version, formatted as `v<major>.<minor>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ApiVersion {
    /// Major version
    pub major: u32,
    /// Minor version
    pub minor: u32,
}

impl ApiVersion {
    /// Creates an API version.
    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}.{}", self.major, self.minor)
    }
}

impl FromStr for ApiVersion {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.strip_prefix('v')
            .and_then(|s| s.split_once('.'))
            .and_then(|(major, minor)| Some(Self::new(parse_digits(major)?, parse_digits(minor)?)))
            .ok_or_else(|| ParseError::new("API version", s))
    }
}

serde_as_string!(ApiVersion);

/// Defines an identifier consisting of octets, formatted as dash separated lowercase hex.
macro_rules! octet_id {
    ($(#[$meta:meta])* $name:ident, $len:literal, $expected:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub [u8; $len]);

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                for (i, octet) in self.0.iter().enumerate() {
                    if i > 0 {
                        f.write_str("-")?;
                    }
                    write!(f, "{octet:02x}")?;
                }
                Ok(())
            }
        }

        impl FromStr for $name {
            type Err = ParseError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                parse_octets(s)
                    .map(Self)
                    .ok_or_else(|| ParseError::new($expected, s))
            }
        }

        serde_as_string!($name);
    };
}

fn parse_octets<const N: usize>(s: &str) -> Option<[u8; N]> {
    let mut octets = [0; N];
    let mut parts = s.split('-');
    for octet in &mut octets {
        let part = parts.next()?;
        let is_lower_hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
        if part.len() != 2 || !part.bytes().all(is_lower_hex) {
            return None;
        }
        *octet = u8::from_str_radix(part, 16).ok()?;
    }
    parts.next().is_none().then_some(octets)
}

octet_id!(
    /// A MAC address, formatted like `74-26-96-db-87-31`.
    MacAddress,
    6,
    "MAC address"
);

octet_id!(
    /// A PTP clock identity, formatted like `08-00-11-ff-fe-21-e1-b0`.
    ClockIdentity,
    8,
    "PTP clock identity"
);

/// A rational number, e.g. a frame rate or a sample rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rational {
    /// Numerator
    pub numerator: u64,
    /// Denominator, defaults to 1 if missing
    #[serde(default = "one")]
    pub denominator: u64,
}

fn one() -> u64 {
    1
}

impl Rational {
    /// Creates a rational number.
    pub const fn new(numerator: u64, denominator: u64) -> Self {
        Self {
            numerator,
            denominator,
        }
    }
}

impl From<u64> for Rational {
    fn from(value: u64) -> Self {
        Self::new(value, 1)
    }
}

open_enum! {
    /// The transport used by a sender or accepted by a receiver.
    Transport {
        /// RTP, either unicast or multicast:
        Rtp = "urn:x-nmos:transport:rtp",
        /// RTP multicast:
        RtpMulticast = "urn:x-nmos:transport:rtp.mcast",
        /// RTP unicast:
        RtpUnicast = "urn:x-nmos:transport:rtp.ucast",
        /// MPEG-DASH:
        Dash = "urn:x-nmos:transport:dash",
        /// MQTT:
        Mqtt = "urn:x-nmos:transport:mqtt",
        /// WebSocket:
        WebSocket = "urn:x-nmos:transport:websocket",
        /// NDI:
        Ndi = "urn:x-nmos:transport:ndi",
        /// USB:
        Usb = "urn:x-nmos:transport:usb",
    }
}

/// The attributes common to all resources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceCore {
    /// Globally unique identifier
    pub id: uuid::Uuid,
    /// The instant at which an attribute of the resource last changed
    pub version: TaiTimestamp,
    /// Freeform label
    pub label: String,
    /// Detailed description
    pub description: String,
    /// Freeform tags
    pub tags: Tags,
}

/// An element of a list of resources, e.g. the response to `GET /single/senders` of IS-05 or
/// `GET /node/senders` of IS-13.
///
/// Represented by the ID of the resource followed by a slash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceListEntry(pub uuid::Uuid);

impl fmt::Display for ResourceListEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/", self.0)
    }
}

impl FromStr for ResourceListEntry {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.strip_suffix('/')
            .and_then(|id| id.parse().ok())
            .map(Self)
            .ok_or_else(|| ParseError::new("resource list entry", s))
    }
}

serde_as_string!(ResourceListEntry);

/// When to apply changes, e.g. the staged parameters of a sender or receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActivationMode {
    /// Upon receipt of the request
    #[serde(rename = "activate_immediate")]
    Immediate,
    /// At the requested time
    #[serde(rename = "activate_scheduled_absolute")]
    ScheduledAbsolute,
    /// After the requested time has elapsed since the receipt of the request
    #[serde(rename = "activate_scheduled_relative")]
    ScheduledRelative,
}

/// The state of an activation, e.g. that of the staged parameters of a sender or receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activation {
    /// Mode of activation, `None` if no activation is scheduled
    #[serde(deserialize_with = "required_nullable")]
    pub mode: Option<ActivationMode>,
    /// The time which was requested. Point in time or, if the mode is
    /// [`ActivationMode::ScheduledRelative`], a duration
    #[serde(deserialize_with = "required_nullable")]
    pub requested_time: Option<TaiTimestamp>,
    /// Point in time at which the activation did or will actually occur
    #[serde(deserialize_with = "required_nullable")]
    pub activation_time: Option<TaiTimestamp>,
}

/// The body of all responses with an HTTP status code of 400 and above.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorResponse {
    /// HTTP status code
    pub code: u16,
    /// Human readable message suitable for being displayed to the user
    pub error: String,
    /// Information which may help a programmer working with the API
    #[serde(deserialize_with = "required_nullable")]
    pub debug: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tai_timestamp() {
        let ts: TaiTimestamp = "1439299836:10".parse().unwrap();
        assert_eq!(TaiTimestamp::new(1439299836, 10), Some(ts));
        assert_eq!(ts.to_string(), "1439299836:10");
        assert!(ts < "1439299836:9999".parse().unwrap());
        for invalid in [
            "",
            ":",
            "1",
            "1:",
            ":1",
            "+1:0",
            "1:-1",
            "1:2:3",
            "1:1000000000",
        ] {
            assert!(invalid.parse::<TaiTimestamp>().is_err(), "{invalid}");
        }
    }

    #[test]
    fn api_version() {
        assert_eq!("v1.3".parse(), Ok(ApiVersion::new(1, 3)));
        assert_eq!(ApiVersion::new(1, 3).to_string(), "v1.3");
        assert!(ApiVersion::new(1, 10) > ApiVersion::new(1, 9));
        for invalid in ["", "v", "1.3", "v1", "v1.", "v1.3.3", "v+1.3"] {
            assert!(invalid.parse::<ApiVersion>().is_err(), "{invalid}");
        }
    }

    #[test]
    fn octet_ids() {
        let mac: MacAddress = "74-26-96-db-87-31".parse().unwrap();
        assert_eq!(mac, MacAddress([0x74, 0x26, 0x96, 0xdb, 0x87, 0x31]));
        assert_eq!(mac.to_string(), "74-26-96-db-87-31");
        for invalid in [
            "",
            "74-26-96-db-87",
            "74-26-96-db-87-31-00",
            "74-26-96-DB-87-31",
            "74:26:96:db:87:31",
            "+4-26-96-db-87-31",
        ] {
            assert!(invalid.parse::<MacAddress>().is_err(), "{invalid}");
        }
    }
}
