use super::{NcPropertyId, NcRegex};
use crate::common::{Extensions, required_nullable};
use serde::{Deserialize, Deserializer, Serialize, de};
use serde_json::{Number, Value};

/// Defines a struct for each kind of constraints and an enum for all of them.
macro_rules! constraints {
    (
        $(#[$meta:meta])*
        $name:ident, $base:ident, $number:ident, $string:ident
        $(, $(#[$field_meta:meta])* $field:ident: $type:ty)?
    ) => {
        $(#[$meta])*
        ///
        /// The kind of constraints is determined by the attributes which are present.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize)]
        #[serde(untagged)]
        pub enum $name {
            /// Constraints of a number
            Number($number),
            /// Constraints of a string
            String($string),
            /// Constraints which only consist of a default value, or are vendor specific
            Base($base),
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let object = Extensions::deserialize(deserializer)?;
                let has_any = |names: &[&str]| names.iter().any(|name| object.contains_key(*name));
                if has_any(&["maximum", "minimum", "step"]) {
                    Deserialize::deserialize(Value::Object(object)).map(Self::Number)
                } else if has_any(&["maxCharacters", "pattern"]) {
                    Deserialize::deserialize(Value::Object(object)).map(Self::String)
                } else {
                    Deserialize::deserialize(Value::Object(object)).map(Self::Base)
                }
                .map_err(de::Error::custom)
            }
        }

        /// Constraints which only consist of a default value, or are vendor specific.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $base {
            $($(#[$field_meta])* pub $field: $type,)?
            /// Default value
            #[serde(deserialize_with = "required_nullable")]
            pub default_value: Option<Value>,
            /// Attributes not defined by the specification
            #[serde(flatten)]
            pub extensions: Extensions,
        }

        /// Constraints of a number.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $number {
            $($(#[$field_meta])* pub $field: $type,)?
            /// Default value
            #[serde(deserialize_with = "required_nullable")]
            pub default_value: Option<Value>,
            /// Maximum
            #[serde(deserialize_with = "required_nullable")]
            pub maximum: Option<Number>,
            /// Minimum
            #[serde(deserialize_with = "required_nullable")]
            pub minimum: Option<Number>,
            /// Step
            #[serde(deserialize_with = "required_nullable")]
            pub step: Option<Number>,
            /// Attributes not defined by the specification
            #[serde(flatten)]
            pub extensions: Extensions,
        }

        /// Constraints of a string.
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $string {
            $($(#[$field_meta])* pub $field: $type,)?
            /// Default value
            #[serde(deserialize_with = "required_nullable")]
            pub default_value: Option<Value>,
            /// Maximum number of characters
            #[serde(deserialize_with = "required_nullable")]
            pub max_characters: Option<u32>,
            /// Regular expression
            #[serde(deserialize_with = "required_nullable")]
            pub pattern: Option<NcRegex>,
            /// Attributes not defined by the specification
            #[serde(flatten)]
            pub extensions: Extensions,
        }
    };
}

constraints!(
    /// Constraints of a datatype, or of a property, method parameter or struct field.
    ///
    /// Constraints of a property override those of its datatype.
    NcParameterConstraints,
    NcParameterConstraintsBase,
    NcParameterConstraintsNumber,
    NcParameterConstraintsString
);

constraints!(
    /// Runtime constraints of a property.
    ///
    /// They override the constraints of the property's descriptor and datatype. See
    /// [`RUNTIME_PROPERTY_CONSTRAINTS`](super::classes::nc_object::properties::RUNTIME_PROPERTY_CONSTRAINTS).
    NcPropertyConstraints,
    NcPropertyConstraintsBase,
    NcPropertyConstraintsNumber,
    NcPropertyConstraintsString,
    /// The property being constrained
    property_id: NcPropertyId
);

impl NcPropertyConstraints {
    /// The property being constrained.
    pub fn property_id(&self) -> NcPropertyId {
        match self {
            Self::Number(constraints) => constraints.property_id,
            Self::String(constraints) => constraints.property_id,
            Self::Base(constraints) => constraints.property_id,
        }
    }
}
