use crate::common::ParseError;
use crate::ms_05_02::v1_0::NcRolePath;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{fmt, str::FromStr};

/// A role path as it appears in URLs, e.g. `root.receivers.monitor-01`.
///
/// The roles are percent-encoded and separated by dots. A role must not contain dots itself. When
/// parsing, characters are accepted regardless of whether they are encoded.
///
/// ```
/// use nmos_rs::is_14::v1_0::RolePath;
/// use nmos_rs::ms_05_02::v1_0::classes::nc_object::properties::USER_LABEL;
///
/// let path = RolePath(vec!["root".to_owned(), "Input 1/2".to_owned()]);
/// assert_eq!(
///     format!("/rolePaths/{path}/properties/{USER_LABEL}/value"),
///     "/rolePaths/root.Input%201%2F2/properties/1p6/value"
/// );
/// assert_eq!("root.Input%201%2F2".parse(), Ok(path));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RolePath(pub NcRolePath);

impl fmt::Display for RolePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, role) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(".")?;
            }
            for byte in role.bytes() {
                // unreserved characters according to RFC 3986
                if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                    write!(f, "{}", char::from(byte))?;
                } else {
                    write!(f, "%{byte:02X}")?;
                }
            }
        }
        Ok(())
    }
}

impl FromStr for RolePath {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split('.')
            .map(|role| decode(role).filter(|role| !role.is_empty()))
            .collect::<Option<_>>()
            .map(Self)
            .ok_or_else(|| ParseError::new("role path", s))
    }
}

/// Decodes percent-encoded characters. Any `%` which is not part of one is kept.
fn decode(s: &str) -> Option<String> {
    let hex_digit = |byte: Option<&u8>| char::from(*byte?).to_digit(16);
    let bytes = s.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (
            bytes[i],
            hex_digit(bytes.get(i + 1)),
            hex_digit(bytes.get(i + 2)),
        ) {
            (b'%', Some(high), Some(low)) => {
                decoded.push((high * 16 + low) as u8);
                i += 3;
            }
            (byte, ..) => {
                decoded.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

/// An element of the response to one of these requests:
///
/// * `GET /rolePaths`, with `T` being [`RolePath`]
/// * `GET /rolePaths/{rolePath}/properties`, with `T` being
///   [`NcPropertyId`](crate::ms_05_02::v1_0::NcPropertyId)
/// * `GET /rolePaths/{rolePath}/methods`, with `T` being
///   [`NcMethodId`](crate::ms_05_02::v1_0::NcMethodId)
///
/// Represented by the path or ID followed by a slash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceListEntry<T>(pub T);

impl<T: fmt::Display> fmt::Display for ResourceListEntry<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/", self.0)
    }
}

impl<T: FromStr> FromStr for ResourceListEntry<T> {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.strip_suffix('/')
            .and_then(|entry| entry.parse().ok())
            .map(Self)
            .ok_or_else(|| ParseError::new("resource list entry", s))
    }
}

impl<T: fmt::Display> Serialize for ResourceListEntry<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de, T: FromStr> Deserialize<'de> for ResourceListEntry<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(D::Error::custom)
    }
}
