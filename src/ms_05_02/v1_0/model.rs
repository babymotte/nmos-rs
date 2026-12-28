//! Building blocks for the descriptors of standard classes and datatypes.

use super::{
    NcDatatypeDescriptor, NcDatatypeDetails, NcEnumItemDescriptor, NcEventDescriptor, NcEventId,
    NcFieldDescriptor, NcMethodDescriptor, NcMethodId, NcParameterDescriptor, NcPropertyDescriptor,
    NcPropertyId,
};
use crate::common::Extensions;

/// Attributes of properties, parameters and fields which are `false` unless specified.
#[derive(Clone, Copy, Default)]
pub(crate) struct Flags {
    read_only: bool,
    nullable: bool,
    sequence: bool,
}

impl Flags {
    pub(crate) fn read_only(self) -> Self {
        Self {
            read_only: true,
            ..self
        }
    }

    pub(crate) fn nullable(self) -> Self {
        Self {
            nullable: true,
            ..self
        }
    }

    pub(crate) fn sequence(self) -> Self {
        Self {
            sequence: true,
            ..self
        }
    }
}

/// `Any` represents the absence of a type.
fn optional_type(name: &str) -> Option<String> {
    (name != "Any").then(|| name.to_owned())
}

pub(crate) fn property(
    id: NcPropertyId,
    name: &str,
    type_name: &str,
    flags: Flags,
    description: &str,
) -> NcPropertyDescriptor {
    NcPropertyDescriptor {
        description: Some(description.to_owned()),
        id,
        name: name.to_owned(),
        type_name: optional_type(type_name),
        is_read_only: flags.read_only,
        is_nullable: flags.nullable,
        is_sequence: flags.sequence,
        is_deprecated: false,
        constraints: None,
        extensions: Extensions::new(),
    }
}

pub(crate) fn method(
    id: NcMethodId,
    name: &str,
    result_datatype: &str,
    parameters: Vec<NcParameterDescriptor>,
    description: &str,
) -> NcMethodDescriptor {
    NcMethodDescriptor {
        description: Some(description.to_owned()),
        id,
        name: name.to_owned(),
        result_datatype: result_datatype.to_owned(),
        parameters,
        is_deprecated: false,
        extensions: Extensions::new(),
    }
}

pub(crate) fn parameter(
    name: &str,
    type_name: &str,
    flags: Flags,
    description: &str,
) -> NcParameterDescriptor {
    NcParameterDescriptor {
        description: Some(description.to_owned()),
        name: name.to_owned(),
        type_name: optional_type(type_name),
        is_nullable: flags.nullable,
        is_sequence: flags.sequence,
        constraints: None,
        extensions: Extensions::new(),
    }
}

pub(crate) fn event(
    id: NcEventId,
    name: &str,
    event_datatype: &str,
    description: &str,
) -> NcEventDescriptor {
    NcEventDescriptor {
        description: Some(description.to_owned()),
        id,
        name: name.to_owned(),
        event_datatype: event_datatype.to_owned(),
        is_deprecated: false,
        extensions: Extensions::new(),
    }
}

pub(crate) fn datatype(
    name: &str,
    details: NcDatatypeDetails,
    description: &str,
) -> NcDatatypeDescriptor {
    NcDatatypeDescriptor {
        description: Some(description.to_owned()),
        name: name.to_owned(),
        constraints: None,
        details,
        extensions: Extensions::new(),
    }
}

pub(crate) fn field(
    name: &str,
    type_name: &str,
    flags: Flags,
    description: &str,
) -> NcFieldDescriptor {
    NcFieldDescriptor {
        description: Some(description.to_owned()),
        name: name.to_owned(),
        type_name: optional_type(type_name),
        is_nullable: flags.nullable,
        is_sequence: flags.sequence,
        constraints: None,
        extensions: Extensions::new(),
    }
}

pub(crate) fn item(name: &str, value: u16, description: &str) -> NcEnumItemDescriptor {
    NcEnumItemDescriptor {
        description: Some(description.to_owned()),
        name: name.to_owned(),
        value,
        extensions: Extensions::new(),
    }
}

/// Creates `Flags` from the names of those which are set.
macro_rules! flags {
    ($($flag:ident)*) => {
        $crate::ms_05_02::v1_0::model::Flags::default()$(.$flag())*
    };
}
pub(crate) use flags;

/// Defines the function `descriptor` for a class. To be used in the module of the class, which
/// provides the IDs. The role in parentheses is only present if it is fixed.
macro_rules! descriptor {
    (
        $class:ident $(($role:ident))? $description:literal
        properties {$(
            $property:ident = $property_id:ident: $property_type:ident $([$($property_flag:ident)+])?
                $property_description:literal,
        )*}
        methods {$(
            $method:ident -> $result:ident $method_description:literal {$(
                $param:ident: $param_type:ident $([$($param_flag:ident)+])?
                    $param_description:literal,
            )*}
        )*}
        events {$(
            $event:ident = $event_id:ident: $event_type:ident $event_description:literal,
        )*}
    ) => {
        #[doc = concat!("The standard descriptor of `", stringify!($class), "`.")]
        ///
        /// It doesn't contain inherited elements, see
        /// [`with_inherited`](crate::ms_05_02::v1_0::NcClassDescriptor::with_inherited).
        pub fn descriptor() -> $crate::ms_05_02::v1_0::NcClassDescriptor {
            $crate::ms_05_02::v1_0::NcClassDescriptor {
                description: Some($description.to_owned()),
                class_id: CLASS_ID,
                name: stringify!($class).to_owned(),
                fixed_role: [$($role.to_owned())?].into_iter().next(),
                properties: vec![$($crate::ms_05_02::v1_0::model::property(
                    properties::$property_id,
                    stringify!($property),
                    stringify!($property_type),
                    $crate::ms_05_02::v1_0::model::flags!($($($property_flag)+)?),
                    $property_description,
                ),)*],
                methods: vec![$($crate::ms_05_02::v1_0::model::method(
                    <$method as $crate::ms_05_02::v1_0::Method>::ID,
                    stringify!($method),
                    stringify!($result),
                    vec![$($crate::ms_05_02::v1_0::model::parameter(
                        stringify!($param),
                        stringify!($param_type),
                        $crate::ms_05_02::v1_0::model::flags!($($($param_flag)+)?),
                        $param_description,
                    ),)*],
                    $method_description,
                ),)*],
                events: vec![$($crate::ms_05_02::v1_0::model::event(
                    events::$event_id,
                    stringify!($event),
                    stringify!($event_type),
                    $event_description,
                ),)*],
                extensions: $crate::common::Extensions::new(),
            }
        }
    };
}
pub(crate) use descriptor;

/// Creates the descriptor of a primitive datatype.
macro_rules! primitive_type {
    ($name:ident $description:literal) => {
        $crate::ms_05_02::v1_0::model::datatype(
            stringify!($name),
            $crate::ms_05_02::v1_0::NcDatatypeDetails::Primitive,
            $description,
        )
    };
}
pub(crate) use primitive_type;

/// Creates the descriptor of an alias.
macro_rules! typedef_type {
    ($name:ident = $parent:ident $([$flag:ident])? $description:literal) => {
        $crate::ms_05_02::v1_0::model::datatype(
            stringify!($name),
            $crate::ms_05_02::v1_0::NcDatatypeDetails::Typedef {
                parent_type: stringify!($parent).to_owned(),
                is_sequence: [$(stringify!($flag))?].contains(&"sequence"),
            },
            $description,
        )
    };
}
pub(crate) use typedef_type;

/// Creates the descriptor of a struct.
macro_rules! struct_type {
    ($name:ident $(: $parent:ident)? $description:literal {$(
        $field:ident: $type:ident $([$($flag:ident)+])? $field_description:literal,
    )*}) => {
        $crate::ms_05_02::v1_0::model::datatype(
            stringify!($name),
            $crate::ms_05_02::v1_0::NcDatatypeDetails::Struct {
                fields: vec![$($crate::ms_05_02::v1_0::model::field(
                    stringify!($field),
                    stringify!($type),
                    $crate::ms_05_02::v1_0::model::flags!($($($flag)+)?),
                    $field_description,
                ),)*],
                parent_type: [$(stringify!($parent).to_owned())?].into_iter().next(),
            },
            $description,
        )
    };
}
pub(crate) use struct_type;

/// Creates the descriptor of an enum.
macro_rules! enum_type {
    ($name:ident $description:literal {$(
        $item:ident = $value:literal $item_description:literal,
    )+}) => {
        $crate::ms_05_02::v1_0::model::datatype(
            stringify!($name),
            $crate::ms_05_02::v1_0::NcDatatypeDetails::Enum {
                items: vec![$($crate::ms_05_02::v1_0::model::item(
                    stringify!($item),
                    $value,
                    $item_description,
                ),)+],
            },
            $description,
        )
    };
}
pub(crate) use enum_type;
