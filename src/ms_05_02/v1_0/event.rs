use super::{NcId, NcPropertyId};
use crate::common::{Extensions, open_int_enum, required_nullable};
use serde::{Deserialize, Serialize};
use serde_json::Value;

open_int_enum! {
    /// The way in which a property has changed.
    NcPropertyChangeType {
        /// The value has changed
        ValueChanged = 0,
        /// An item was added to the sequence
        SequenceItemAdded = 1,
        /// An item of the sequence has changed
        SequenceItemChanged = 2,
        /// An item was removed from the sequence
        SequenceItemRemoved = 3,
    }
}

/// The data of a [`PROPERTY_CHANGED`](super::classes::nc_object::events::PROPERTY_CHANGED) event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcPropertyChangedEventData {
    /// The property that has changed
    pub property_id: NcPropertyId,
    /// The way in which it has changed
    pub change_type: NcPropertyChangeType,
    /// The value of the property or sequence item, may be `null`
    pub value: Value,
    /// Index of the affected item if the property is a sequence
    #[serde(deserialize_with = "required_nullable")]
    pub sequence_item_index: Option<NcId>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl NcPropertyChangedEventData {
    /// Creates the event data for a property whose value has changed as a whole.
    pub fn value_changed(property_id: NcPropertyId, value: impl Into<Value>) -> Self {
        Self {
            property_id,
            change_type: NcPropertyChangeType::ValueChanged,
            value: value.into(),
            sequence_item_index: None,
            extensions: Extensions::new(),
        }
    }
}
