use super::{
    NcClassId, NcEventId, NcMethodId, NcName, NcOid, NcParameterConstraints, NcPropertyId,
};
use crate::common::{Extensions, open_int_enum, required_nullable, take};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser::SerializeMap};

/// Describes a member of a block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcBlockMemberDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// Role of the member in its containing block. In contrast to the `oid`, it never changes
    pub role: String,
    /// Object ID of the member
    pub oid: NcOid,
    /// Whether the object ID remains the same across restarts of the device
    pub constant_oid: bool,
    /// Class of the member
    pub class_id: NcClassId,
    /// User defined label
    #[serde(deserialize_with = "required_nullable")]
    pub user_label: Option<String>,
    /// Object ID of the containing block
    pub owner: NcOid,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Describes a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcClassDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// ID of the class
    pub class_id: NcClassId,
    /// Name of the class
    pub name: NcName,
    /// Role of all instances. Only managers have a fixed role
    #[serde(deserialize_with = "required_nullable")]
    pub fixed_role: Option<String>,
    /// Properties
    pub properties: Vec<NcPropertyDescriptor>,
    /// Methods
    pub methods: Vec<NcMethodDescriptor>,
    /// Events
    pub events: Vec<NcEventDescriptor>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

impl NcClassDescriptor {
    /// Adds the elements inherited from all ancestors, as requested by the argument
    /// `include_inherited` of [`GetControlClass`](super::classes::nc_class_manager::GetControlClass).
    ///
    /// Neither this descriptor nor `classes` may contain inherited elements yet. The own elements
    /// come first, followed by those of the parent class and so on.
    ///
    /// Returns `None` if `classes` don't include all ancestors.
    ///
    /// ```
    /// use nmos_rs::ms_05_02::v1_0::{class_descriptors, classes::nc_worker};
    ///
    /// let worker = nc_worker::descriptor();
    /// assert_eq!(worker.properties.len(), 1);
    ///
    /// let worker = worker.with_inherited(&class_descriptors()).unwrap();
    /// assert_eq!(worker.properties.len(), 9);
    /// assert_eq!(worker.properties[0].name, "enabled");
    /// assert_eq!(worker.properties[1].name, "classId");
    /// ```
    pub fn with_inherited(&self, classes: &[NcClassDescriptor]) -> Option<Self> {
        let mut class = self.clone();
        let mut parent_id = self.class_id.parent();
        while let Some(id) = parent_id {
            let parent = classes.iter().find(|class| class.class_id == id)?;
            class.properties.extend_from_slice(&parent.properties);
            class.methods.extend_from_slice(&parent.methods);
            class.events.extend_from_slice(&parent.events);
            parent_id = id.parent();
        }
        Some(class)
    }
}

/// Describes a property of a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcPropertyDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// ID of the property
    pub id: NcPropertyId,
    /// Name of the property
    pub name: NcName,
    /// Name of the property's datatype, `None` if it may be of any type
    #[serde(deserialize_with = "required_nullable")]
    pub type_name: Option<NcName>,
    /// Whether the property is read-only
    pub is_read_only: bool,
    /// Whether the property is nullable
    pub is_nullable: bool,
    /// Whether the property is a sequence
    pub is_sequence: bool,
    /// Whether the property is deprecated
    #[serde(default)]
    pub is_deprecated: bool,
    /// Constraints on top of those of the datatype
    #[serde(deserialize_with = "required_nullable")]
    pub constraints: Option<NcParameterConstraints>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Describes a method of a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcMethodDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// ID of the method
    pub id: NcMethodId,
    /// Name of the method
    pub name: NcName,
    /// Name of the result's datatype
    pub result_datatype: NcName,
    /// Parameters
    pub parameters: Vec<NcParameterDescriptor>,
    /// Whether the method is deprecated
    #[serde(default)]
    pub is_deprecated: bool,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Describes a parameter of a method.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcParameterDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// Name of the parameter
    pub name: NcName,
    /// Name of the parameter's datatype, `None` if it may be of any type
    #[serde(deserialize_with = "required_nullable")]
    pub type_name: Option<NcName>,
    /// Whether the parameter is nullable
    pub is_nullable: bool,
    /// Whether the parameter is a sequence
    pub is_sequence: bool,
    /// Constraints on top of those of the datatype
    #[serde(deserialize_with = "required_nullable")]
    pub constraints: Option<NcParameterConstraints>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Describes an event of a class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcEventDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// ID of the event
    pub id: NcEventId,
    /// Name of the event
    pub name: NcName,
    /// Name of the event data's datatype
    pub event_datatype: NcName,
    /// Whether the event is deprecated
    #[serde(default)]
    pub is_deprecated: bool,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Describes a field of a struct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NcFieldDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// Name of the field
    pub name: NcName,
    /// Name of the field's datatype, `None` if it may be of any type
    #[serde(deserialize_with = "required_nullable")]
    pub type_name: Option<NcName>,
    /// Whether the field is nullable
    pub is_nullable: bool,
    /// Whether the field is a sequence
    pub is_sequence: bool,
    /// Constraints on top of those of the datatype
    #[serde(deserialize_with = "required_nullable")]
    pub constraints: Option<NcParameterConstraints>,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

/// Describes an item of an enum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NcEnumItemDescriptor {
    /// User facing description
    #[serde(deserialize_with = "required_nullable")]
    pub description: Option<String>,
    /// Name of the item
    pub name: NcName,
    /// Numerical value of the item
    pub value: u16,
    /// Attributes not defined by the specification
    #[serde(flatten)]
    pub extensions: Extensions,
}

open_int_enum! {
    /// The type of a datatype.
    NcDatatypeType {
        /// Primitive datatype
        Primitive = 0,
        /// Alias of another datatype
        Typedef = 1,
        /// Data structure
        Struct = 2,
        /// Enum
        Enum = 3,
    }
}

/// Describes a datatype.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NcDatatypeDescriptor {
    /// User facing description
    pub description: Option<String>,
    /// Name of the datatype
    pub name: NcName,
    /// Constraints on top of those of the underlying datatype
    pub constraints: Option<NcParameterConstraints>,
    /// Attributes which depend on the type
    pub details: NcDatatypeDetails,
    /// Attributes not defined by the specification
    pub extensions: Extensions,
}

impl NcDatatypeDescriptor {
    /// Adds the fields inherited from all ancestors if this is a struct, as requested by the
    /// argument `include_inherited` of
    /// [`GetDatatype`](super::classes::nc_class_manager::GetDatatype). Other datatypes don't inherit
    /// anything and are returned as they are.
    ///
    /// Neither this descriptor nor `datatypes` may contain inherited fields yet. The own fields
    /// come first, followed by those of the parent datatype and so on. The name of the parent
    /// datatype is retained.
    ///
    /// Returns `None` if `datatypes` don't include all ancestors, if one of the ancestors isn't a
    /// struct, or if the datatype is derived from itself.
    pub fn with_inherited(&self, datatypes: &[NcDatatypeDescriptor]) -> Option<Self> {
        let mut datatype = self.clone();
        if let NcDatatypeDetails::Struct {
            fields,
            parent_type,
        } = &mut datatype.details
        {
            let mut ancestors = vec![self.name.as_str()];
            let mut next = parent_type.as_deref();
            while let Some(name) = next {
                if ancestors.contains(&name) {
                    return None;
                }
                ancestors.push(name);
                let parent = datatypes.iter().find(|datatype| datatype.name == name)?;
                let NcDatatypeDetails::Struct {
                    fields: inherited,
                    parent_type,
                } = &parent.details
                else {
                    return None;
                };
                fields.extend_from_slice(inherited);
                next = parent_type.as_deref();
            }
        }
        Some(datatype)
    }
}

/// The attributes of an [`NcDatatypeDescriptor`] which depend on its type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NcDatatypeDetails {
    /// `NcDatatypeDescriptorPrimitive`
    Primitive,
    /// `NcDatatypeDescriptorTypeDef`
    Typedef {
        /// Name of the original datatype
        parent_type: NcName,
        /// Whether this is a sequence of the original datatype
        is_sequence: bool,
    },
    /// `NcDatatypeDescriptorStruct`
    Struct {
        /// Fields
        fields: Vec<NcFieldDescriptor>,
        /// Name of the parent datatype, if any
        parent_type: Option<NcName>,
    },
    /// `NcDatatypeDescriptorEnum`
    Enum {
        /// Items
        items: Vec<NcEnumItemDescriptor>,
    },
}

impl NcDatatypeDetails {
    /// The type of the datatype.
    pub fn datatype_type(&self) -> NcDatatypeType {
        match self {
            Self::Primitive => NcDatatypeType::Primitive,
            Self::Typedef { .. } => NcDatatypeType::Typedef,
            Self::Struct { .. } => NcDatatypeType::Struct,
            Self::Enum { .. } => NcDatatypeType::Enum,
        }
    }
}

impl Serialize for NcDatatypeDescriptor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("type", &self.details.datatype_type())?;
        map.serialize_entry("constraints", &self.constraints)?;
        match &self.details {
            NcDatatypeDetails::Primitive => {}
            NcDatatypeDetails::Typedef {
                parent_type,
                is_sequence,
            } => {
                map.serialize_entry("parentType", parent_type)?;
                map.serialize_entry("isSequence", is_sequence)?;
            }
            NcDatatypeDetails::Struct {
                fields,
                parent_type,
            } => {
                map.serialize_entry("fields", fields)?;
                map.serialize_entry("parentType", parent_type)?;
            }
            NcDatatypeDetails::Enum { items } => map.serialize_entry("items", items)?,
        }
        for (name, value) in &self.extensions {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for NcDatatypeDescriptor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut object = Extensions::deserialize(deserializer)?;
        let details = match take(&mut object, "type")? {
            NcDatatypeType::Primitive => NcDatatypeDetails::Primitive,
            NcDatatypeType::Typedef => NcDatatypeDetails::Typedef {
                parent_type: take(&mut object, "parentType")?,
                is_sequence: take(&mut object, "isSequence")?,
            },
            NcDatatypeType::Struct => NcDatatypeDetails::Struct {
                fields: take(&mut object, "fields")?,
                parent_type: take(&mut object, "parentType")?,
            },
            NcDatatypeType::Enum => NcDatatypeDetails::Enum {
                items: take(&mut object, "items")?,
            },
            NcDatatypeType::Other(value) => {
                return Err(de::Error::custom(format_args!(
                    "unknown type of datatype: {value}"
                )));
            }
        };
        Ok(Self {
            description: take(&mut object, "description")?,
            name: take(&mut object, "name")?,
            constraints: take(&mut object, "constraints")?,
            details,
            extensions: object,
        })
    }
}
