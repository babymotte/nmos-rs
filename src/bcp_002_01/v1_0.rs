//! AMWA BCP-002-01 v1.0, see <https://specs.amwa.tv/bcp-002-01/v1.0>
//!
//! The format of the tag is defined by the
//! [Tags register](https://specs.amwa.tv/nmos-parameter-registers/branches/main/tags/grouphint.html).

use crate::common::{ParseError, Tags};
use std::{fmt, str::FromStr};
use uuid::Uuid;

/// Name of the tag containing [`GroupHint`]s.
pub const GROUP_HINT: &str = "urn:x-nmos:tag:grouphint/v1.0";

/// The natural group a sender or receiver belongs to, i.e. the default relationship between senders
/// and receivers as defined by the manufacturer.
///
/// This is the first group hint. Returns `None` if the resource doesn't belong to a natural group,
/// and fails if the first group hint is malformed.
pub fn natural_group(tags: &Tags) -> Result<Option<GroupHint>, ParseError> {
    match tags.get(GROUP_HINT).and_then(|hints| hints.first()) {
        Some(hint) if !hint.is_empty() => hint.parse().map(Some),
        _ => Ok(None),
    }
}

/// All groups a resource belongs to, including the [natural group](natural_group).
pub fn group_hints(tags: &Tags) -> impl Iterator<Item = Result<GroupHint, ParseError>> {
    tags.get(GROUP_HINT)
        .into_iter()
        .flatten()
        .filter(|hint| !hint.is_empty())
        .map(|hint| hint.parse())
}

/// Sets the groups a resource belongs to, replacing existing ones.
///
/// Natural groups only apply to senders and receivers. Group hints must not change during the
/// lifetime of a resource.
pub fn set_group_hints(
    tags: &mut Tags,
    natural_group: Option<GroupHint>,
    others: impl IntoIterator<Item = GroupHint>,
) {
    // an empty string indicates that there is no natural group
    let natural_group = natural_group.map_or(String::new(), |hint| hint.to_string());
    let others = others.into_iter().map(|hint| hint.to_string());
    let hints: Vec<_> = std::iter::once(natural_group).chain(others).collect();
    if hints == [""] {
        tags.remove(GROUP_HINT);
    } else {
        tags.insert(GROUP_HINT.to_owned(), hints);
    }
}

/// Membership of a resource in a group.
///
/// Formatted as `<group name>:<role>[:<scope>]`. The scope is omitted if it is
/// [`GroupScope::Device`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GroupHint {
    group: String,
    role: String,
    scope: GroupScope,
}

impl GroupHint {
    /// Creates a group hint for a group within a device.
    ///
    /// The role must be unique among all resources of the same type in the group. Fails if the name
    /// of the group or the role contains a colon.
    pub fn new(group: impl Into<String>, role: impl Into<String>) -> Result<Self, ParseError> {
        let (group, role) = (group.into(), role.into());
        if group.contains(':') {
            return Err(ParseError::new("group name", &group));
        }
        if role.contains(':') {
            return Err(ParseError::new("role in group", &role));
        }
        Ok(Self {
            group,
            role,
            scope: GroupScope::default(),
        })
    }

    /// Changes the scope of the group.
    pub fn with_scope(mut self, scope: GroupScope) -> Self {
        self.scope = scope;
        self
    }

    /// Name of the group. Only unique within its [scope](Self::scope), see
    /// [`group_id`](Self::group_id).
    pub fn group(&self) -> &str {
        &self.group
    }

    /// Role of the resource within the group.
    pub fn role(&self) -> &str {
        &self.role
    }

    /// Where the members of the group are to be found.
    pub fn scope(&self) -> GroupScope {
        self.scope
    }

    /// Identifies the group across all devices and nodes.
    ///
    /// Takes the IDs of the device and node the resource belongs to. Resources with the same result
    /// are members of the same group.
    pub fn group_id(&self, device_id: Uuid, node_id: Uuid) -> GroupId {
        let name = self.group.clone();
        match self.scope {
            GroupScope::Device => GroupId::Device { device_id, name },
            GroupScope::Node => GroupId::Node { node_id, name },
        }
    }
}

impl fmt::Display for GroupHint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.group, self.role)?;
        match self.scope {
            GroupScope::Device => Ok(()),
            GroupScope::Node => f.write_str(":node"),
        }
    }
}

impl FromStr for GroupHint {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let error = || ParseError::new("group hint", s);
        let mut parts = s.split(':');
        let (Some(group), Some(role)) = (parts.next(), parts.next()) else {
            return Err(error());
        };
        let scope = match parts.next() {
            None | Some("device") => GroupScope::Device,
            Some("node") => GroupScope::Node,
            Some(_) => return Err(error()),
        };
        if parts.next().is_some() {
            return Err(error());
        }
        Ok(Self {
            group: group.to_owned(),
            role: role.to_owned(),
            scope,
        })
    }
}

/// Where the members of a group are to be found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum GroupScope {
    /// All members of the group belong to the same device
    #[default]
    Device,
    /// All members of the group belong to the same node, but may belong to different devices
    Node,
}

/// Identifies a group across all devices and nodes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupId {
    /// A group within a device
    Device {
        /// ID of the device
        device_id: Uuid,
        /// Name of the group
        name: String,
    },
    /// A group within a node
    Node {
        /// ID of the node
        node_id: Uuid,
        /// Name of the group
        name: String,
    },
}
