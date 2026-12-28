use crate::common::ParseError;
use serde::{Deserialize, Serialize};
use std::{borrow::Cow, fmt, str::FromStr};

/// Object ID. It is unique within the device, but may change when the device restarts unless it is
/// marked as constant.
pub type NcOid = u32;

/// Identifier of an item, i.e. its index in a sequence.
pub type NcId = u32;

/// Defines an ID which consists of a level and an index.
macro_rules! element_id {
    ($(#[$meta:meta])* $name:ident, $key:literal, $expected:literal) => {
        $(#[$meta])*
        ///
        #[doc = concat!("The string representation is `<level>", $key, "<index>`, like in the specification.")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub struct $name {
            /// Inheritance level of the class which defines the element, starting with 1
            pub level: u16,
            /// Index of the element within the class, starting with 1
            pub index: u16,
        }

        impl $name {
            /// Creates an ID.
            pub const fn new(level: u16, index: u16) -> Self {
                Self { level, index }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, concat!("{}", $key, "{}"), self.level, self.index)
            }
        }

        impl FromStr for $name {
            type Err = ParseError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let digits = |s: &str| {
                    s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse().ok()).flatten()
                };
                s.split_once($key)
                    .and_then(|(level, index)| Some(Self::new(digits(level)?, digits(index)?)))
                    .ok_or_else(|| ParseError::new($expected, s))
            }
        }
    };
}

element_id!(
    /// Identifies a property of a class.
    NcPropertyId,
    'p',
    "property ID"
);

element_id!(
    /// Identifies a method of a class.
    NcMethodId,
    'm',
    "method ID"
);

element_id!(
    /// Identifies an event of a class.
    NcEventId,
    'e',
    "event ID"
);

/// Identifies a class and its ancestors.
///
/// Each class appends its index to the ID of its parent class. If a non-standard class is derived
/// from a standard one, there is an authority key in between: the negated
/// [organization ID](super::NcOrganizationId), or 0 if the organization doesn't have any.
///
/// The string representation is separated by dots, e.g. `1.2.0.1`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NcClassId(Cow<'static, [i32]>);

impl NcClassId {
    /// Creates a class ID that can be used as a constant.
    pub const fn from_static(fields: &'static [i32]) -> Self {
        Self(Cow::Borrowed(fields))
    }

    /// The indices and authority keys.
    pub fn fields(&self) -> &[i32] {
        &self.0
    }

    /// Whether this is the given class or directly or indirectly derived from it.
    pub fn is_or_derives_from(&self, ancestor: &NcClassId) -> bool {
        self.0.starts_with(&ancestor.0)
    }

    /// The class this one is directly derived from, `None` if there isn't any. Authority keys are
    /// skipped, e.g. the parent of `1.2.0.1` is `1.2`.
    pub fn parent(&self) -> Option<Self> {
        let (_, ancestors) = self.0.split_last()?;
        let length = ancestors.iter().rposition(|field| *field > 0)? + 1;
        Some(Self::from(ancestors[..length].to_vec()))
    }

    /// Whether this is a non-standard class, i.e. whether there is an authority key.
    pub fn is_non_standard(&self) -> bool {
        self.0.iter().any(|field| *field <= 0)
    }

    /// The inheritance level, i.e. the number of fields which are not authority keys. The elements
    /// defined by a class have IDs with this level.
    pub fn level(&self) -> usize {
        self.0.iter().filter(|field| **field > 0).count()
    }
}

impl From<Vec<i32>> for NcClassId {
    fn from(fields: Vec<i32>) -> Self {
        Self(Cow::Owned(fields))
    }
}

impl fmt::Display for NcClassId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, field) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(".")?;
            }
            write!(f, "{field}")?;
        }
        Ok(())
    }
}

impl FromStr for NcClassId {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split('.')
            .map(|field| field.parse().ok().filter(|_| !field.starts_with('+')))
            .collect::<Option<Vec<i32>>>()
            .map(Into::into)
            .ok_or_else(|| ParseError::new("class ID", s))
    }
}
