//! AMWA IS-13 v1.0, see <https://specs.amwa.tv/is-13/v1.0>

#[doc(inline)]
pub use crate::common::{ErrorResponse, ResourceCore, ResourceListEntry, Tags};

use crate::common::{ApiVersion, Extensions, present};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The API version implemented by this module.
pub const API_VERSION: ApiVersion = ApiVersion::new(1, 0);

/// The response to `GET /`.
pub const BASE: [&str; 1] = ["node/"];

/// The response to `GET /node`.
pub const NODE: [&str; 6] = [
    "self/",
    "sources/",
    "flows/",
    "devices/",
    "senders/",
    "receivers/",
];

/// The type of the service by means of which an IS-04 node advertises the API. The URL of the
/// service includes the version of the API.
pub const SERVICE_TYPE: &str = "urn:x-nmos:service:annotation/v1.0";

/// The prefix of tags defined by users. Nodes have to permit changes of these tags.
pub const USER_TAG_PREFIX: &str = "urn:x-nmos:tag:user:";

/// The size in bytes up to which nodes have to support labels, as well as names and values of user
/// defined tags. They should also support descriptions of this size.
pub const MIN_SUPPORTED_SIZE: usize = 64;

/// The number of user defined tags nodes have to support for each resource, with one value each.
pub const MIN_SUPPORTED_TAGS: usize = 5;

/// A node, device, source, flow, sender or receiver. The response to `GET` and `PATCH` requests to
/// `/node/self` and `/node/{resourceType}/{resourceId}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    /// The attributes, which are the same as those of the IS-04 resource
    #[serde(flatten)]
    pub core: ResourceCore,
    /// Attributes not defined by the schema
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl From<ResourceCore> for Resource {
    fn from(core: ResourceCore) -> Self {
        Self {
            core,
            extensions: Extensions::new(),
        }
    }
}

/// Changes of tags by name. `None` resets a tag. Tags which are not included remain unchanged.
pub type TagsPatch = BTreeMap<String, Option<Vec<String>>>;

/// The body of `PATCH /node/self` and `PATCH /node/{resourceType}/{resourceId}`.
///
/// Missing attributes (`None`) remain unchanged, and `null` (`Some(None)`) resets the attribute to
/// a default value chosen by the node. Controllers should only include what the user wants to
/// change.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourcePatch {
    /// Freeform label
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub label: Option<Option<String>>,
    /// Detailed description
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub description: Option<Option<String>>,
    /// Freeform tags. `Some(None)` resets all of them, except for read-only ones
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    pub tags: Option<Option<TagsPatch>>,
}

impl ResourcePatch {
    /// Creates a patch which resets the label, the description and all tags.
    pub fn reset_all() -> Self {
        Self {
            label: Some(None),
            description: Some(None),
            tags: Some(None),
        }
    }

    /// Sets the label.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(Some(label.into()));
        self
    }

    /// Sets the description.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sets the values of a tag, replacing existing ones.
    ///
    /// A patch can't both reset all tags and set individual ones, so this replaces a reset of all
    /// tags.
    pub fn with_tag<T: Into<String>>(
        self,
        name: impl Into<String>,
        values: impl IntoIterator<Item = T>,
    ) -> Self {
        self.insert_tag(
            name.into(),
            Some(values.into_iter().map(Into::into).collect()),
        )
    }

    /// Resets a tag, i.e. restores its default values or removes it.
    ///
    /// Like [`with_tag`](Self::with_tag), this replaces a reset of all tags.
    pub fn with_tag_reset(self, name: impl Into<String>) -> Self {
        self.insert_tag(name.into(), None)
    }

    fn insert_tag(mut self, name: String, values: Option<Vec<String>>) -> Self {
        self.tags
            .get_or_insert_default()
            .get_or_insert_default()
            .insert(name, values);
        self
    }

    /// Applies the patch to a resource.
    ///
    /// Attributes and tags are reset to the given defaults. Tags without defaults are removed.
    /// `is_read_only` tells whether the tag with the given name must not be changed. Use
    /// [`is_read_only_tag`] unless there are further ones. Resetting all tags doesn't affect
    /// read-only tags.
    ///
    /// Fails without changing the resource if the patch contains a read-only tag. The specification
    /// permits this for any such request, and demands the status code 500.
    ///
    /// This does not set the [`version`](ResourceCore::version). The caller has to increase it
    /// after every successful request, and to update the IS-04 resource accordingly. The caller
    /// also has to check any limits on the size and number of values beforehand.
    pub fn apply_to(
        &self,
        resource: &mut ResourceCore,
        defaults: &Annotations,
        is_read_only: impl Fn(&str) -> bool,
    ) -> Result<(), ReadOnlyTagError> {
        if let Some(Some(tags)) = &self.tags
            && let Some(name) = tags.keys().find(|name| is_read_only(name))
        {
            return Err(ReadOnlyTagError { name: name.clone() });
        }

        if let Some(label) = &self.label {
            resource.label = label.as_ref().unwrap_or(&defaults.label).clone();
        }
        if let Some(description) = &self.description {
            resource.description = description
                .as_ref()
                .unwrap_or(&defaults.description)
                .clone();
        }
        match &self.tags {
            None => {}
            Some(None) => {
                resource.tags.retain(|name, _| is_read_only(name));
                let defaults = defaults.tags.iter().filter(|(name, _)| !is_read_only(name));
                resource
                    .tags
                    .extend(defaults.map(|(name, values)| (name.clone(), values.clone())));
            }
            Some(Some(tags)) => {
                for (name, values) in tags {
                    match values.as_ref().or_else(|| defaults.tags.get(name)) {
                        Some(values) => resource.tags.insert(name.clone(), values.clone()),
                        None => resource.tags.remove(name),
                    };
                }
            }
        }
        Ok(())
    }
}

/// The values restored when resetting the attributes of a resource, see
/// [`ResourcePatch::apply_to`]. Empty by default.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Annotations {
    /// Freeform label
    pub label: String,
    /// Detailed description
    pub description: String,
    /// Freeform tags. Read-only ones are ignored
    pub tags: Tags,
}

/// Whether a tag is defined by BCP-002-01 or BCP-002-02 and thus intended to be read-only.
///
/// Nodes may have further read-only tags, except for those with the [`USER_TAG_PREFIX`].
pub fn is_read_only_tag(name: &str) -> bool {
    ["urn:x-nmos:tag:grouphint/", "urn:x-nmos:tag:asset:"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

/// A [`ResourcePatch`] contains a read-only tag.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("tag `{name}` is read-only")]
pub struct ReadOnlyTagError {
    /// Name of the tag
    pub name: String,
}
