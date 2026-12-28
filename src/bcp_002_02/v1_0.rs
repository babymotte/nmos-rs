//! AMWA BCP-002-02 v1.0, see <https://specs.amwa.tv/bcp-002-02/v1.0>

use crate::common::Tags;

/// Name of the tag containing the [manufacturer](AssetInfo::manufacturer).
pub const MANUFACTURER: &str = "urn:x-nmos:tag:asset:manufacturer/v1.0";

/// Name of the tag containing the [product name](AssetInfo::product).
pub const PRODUCT: &str = "urn:x-nmos:tag:asset:product/v1.0";

/// Name of the tag containing the [instance identifier](AssetInfo::instance_id).
pub const INSTANCE_ID: &str = "urn:x-nmos:tag:asset:instance-id/v1.0";

/// Name of the tag containing the [functions](AssetInfo::functions).
pub const FUNCTION: &str = "urn:x-nmos:tag:asset:function/v1.0";

/// Information for distinguishing nodes and devices.
///
/// The specification requires all attributes, except for the function of a node. They are optional
/// nonetheless, since many nodes and devices don't provide them.
///
/// The combination of manufacturer, product name and instance identifier must be unique among all
/// nodes as well as among all devices, but a device may have the same ones as its node.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct AssetInfo {
    /// Name of the manufacturer
    pub manufacturer: Option<String>,
    /// Name given to the product by the manufacturer
    pub product: Option<String>,
    /// Distinguishes assets with the same product name, e.g. a serial number
    pub instance_id: Option<String>,
    /// Functions implemented by a device, e.g. `Decoder`. Must not be empty in case of a device
    pub functions: Vec<String>,
}

impl AssetInfo {
    /// Creates the information about a node. Devices also need at least one
    /// [function](Self::with_function).
    pub fn new(
        manufacturer: impl Into<String>,
        product: impl Into<String>,
        instance_id: impl Into<String>,
    ) -> Self {
        Self {
            manufacturer: Some(manufacturer.into()),
            product: Some(product.into()),
            instance_id: Some(instance_id.into()),
            functions: Vec::new(),
        }
    }

    /// Adds a function.
    pub fn with_function(mut self, function: impl Into<String>) -> Self {
        self.functions.push(function.into());
        self
    }

    /// Extracts the information from the tags of a node or device.
    ///
    /// The specification permits only one value of each tag other than the function. If there are
    /// more, the first one is used.
    pub fn from_tags(tags: &Tags) -> Self {
        let first = |name| tags.get(name).and_then(|values| values.first()).cloned();
        Self {
            manufacturer: first(MANUFACTURER),
            product: first(PRODUCT),
            instance_id: first(INSTANCE_ID),
            functions: tags.get(FUNCTION).cloned().unwrap_or_default(),
        }
    }

    /// Adds the information to the tags of a node or device. Replaces the existing one, so the tags
    /// of missing attributes are removed. Other tags are not affected.
    pub fn insert_into(&self, tags: &mut Tags) {
        let single = |value: &Option<String>| value.iter().cloned().collect();
        for (name, values) in [
            (MANUFACTURER, single(&self.manufacturer)),
            (PRODUCT, single(&self.product)),
            (INSTANCE_ID, single(&self.instance_id)),
            (FUNCTION, self.functions.clone()),
        ] {
            if values.is_empty() {
                tags.remove(name);
            } else {
                tags.insert(name.to_owned(), values);
            }
        }
    }
}
