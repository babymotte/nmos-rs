use super::{
    NcDatatypeDescriptor, NcDatatypeDetails, NcParameterConstraints, NcParameterDescriptor,
    NcPropertyConstraints, NcPropertyDescriptor,
};
use crate::common::compare;
use regex::Regex;
use serde_json::{Number, Value};
use std::cmp::Ordering;

/// A value is not permitted for a property or parameter.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("value{path} {violation}")]
#[non_exhaustive]
pub struct ConstraintError {
    /// Location of the problem within the value, e.g. `[2].name`. Empty if it is the value itself
    pub path: String,
    /// The reason why the value is not permitted
    pub violation: Violation,
}

/// The reason why a value is not permitted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Violation {
    /// The value is less than the minimum
    #[error("is {value}, but the minimum is {minimum}")]
    BelowMinimum {
        /// The offending value
        value: Number,
        /// The minimum
        minimum: Number,
    },
    /// The value is greater than the maximum
    #[error("is {value}, but the maximum is {maximum}")]
    AboveMaximum {
        /// The offending value
        value: Number,
        /// The maximum
        maximum: Number,
    },
    /// The distance between the value and the origin is not a multiple of the step
    #[error("is {value}, but has to be a multiple of {step}, starting at {origin}")]
    StepMismatch {
        /// The offending value
        value: Number,
        /// The step
        step: Number,
        /// The minimum, or the maximum if there is no minimum, or 0 if there is neither
        origin: Number,
    },
    /// The string has too many characters
    #[error("has {length} characters, but the maximum is {max_characters}")]
    TooLong {
        /// Number of characters
        length: usize,
        /// The maximum
        max_characters: u32,
    },
    /// The string doesn't match the pattern
    #[error("is {value:?}, but has to match the pattern {pattern:?}")]
    PatternMismatch {
        /// The offending value
        value: String,
        /// The pattern
        pattern: String,
    },
    /// The pattern of the constraint is invalid or uses features which are not supported by the
    /// `regex` crate, e.g. look-around. The value may or may not be permitted
    #[error("can't be checked, because the pattern {pattern:?} is not supported")]
    UnsupportedPattern {
        /// The pattern
        pattern: String,
    },
    /// The value is `null`
    #[error("must not be null")]
    NotNullable,
    /// The value has the wrong type
    #[error("is {value}, but has to be of type {expected}")]
    WrongType {
        /// The offending value
        value: Value,
        /// Name of the expected datatype, or a description of it
        expected: String,
    },
    /// The value is not one of the items of an enum
    #[error("is {value}, which is not an item of {datatype}")]
    UnknownItem {
        /// The offending value
        value: Value,
        /// Name of the enum
        datatype: String,
    },
    /// A field of a struct is missing
    #[error("has no field `{field}`")]
    MissingField {
        /// Name of the field
        field: String,
    },
    /// There is no descriptor of the datatype. The value may or may not be permitted
    #[error("can't be checked, because the datatype {name} is unknown")]
    UnknownDatatype {
        /// Name of the datatype
        name: String,
    },
    /// The datatype is derived from itself. The value may or may not be permitted
    #[error("can't be checked, because the datatype {name} is derived from itself")]
    CyclicDatatype {
        /// Name of the datatype
        name: String,
    },
}

impl NcParameterConstraints {
    /// Checks whether a value satisfies these constraints.
    ///
    /// * The value has to be a number or string, depending on the kind of constraints. `null` is
    ///   not permitted. [`Base`](Self::Base) constraints permit any value.
    /// * `step` is relative to the minimum, or to the maximum if there is no minimum, or to 0 if
    ///   there is neither. Rounding errors of floating point numbers are tolerated. It is ignored
    ///   unless it is positive.
    /// * `pattern` has to match the whole string.
    ///
    /// See [`NcPropertyDescriptor::check_value`] for checking the value of a property.
    pub fn check(&self, value: &Value) -> Result<(), Violation> {
        Bounds::from(self).check(value)
    }
}

impl NcPropertyConstraints {
    /// Checks whether a value satisfies these constraints, see [`NcParameterConstraints::check`].
    pub fn check(&self, value: &Value) -> Result<(), Violation> {
        Bounds::from(self).check(value)
    }
}

impl NcPropertyDescriptor {
    /// Checks whether a value is permitted for this property. Returns the first problem found.
    ///
    /// `runtime_constraints` are those of the object, see
    /// [`RUNTIME_PROPERTY_CONSTRAINTS`](super::classes::nc_object::properties::RUNTIME_PROPERTY_CONSTRAINTS).
    /// Constraints of other properties are ignored. `datatypes` have to include the property's
    /// datatype and all datatypes it refers to, with the exception of primitive ones. Devices
    /// provide them by means of
    /// [`DATATYPES`](super::classes::nc_class_manager::properties::DATATYPES).
    ///
    /// The value has to be of the right type and to satisfy the constraints. If there are several
    /// levels of constraints, runtime constraints take precedence over those of the property, which
    /// in turn take precedence over those of the datatype. Constraints of sequences apply to each
    /// of the items. `null` is accepted if the property is nullable, regardless of constraints.
    ///
    /// This does not check whether the property is [read-only](Self::is_read_only).
    ///
    /// ```
    /// use nmos_rs::ms_05_02::v1_0::{NcDatatypeDescriptor, NcPropertyDescriptor};
    /// use serde_json::json;
    ///
    /// let property: NcPropertyDescriptor = serde_json::from_value(json!({
    ///     "description": "Gain in dB",
    ///     "id": { "level": 3, "index": 1 },
    ///     "name": "gain",
    ///     "typeName": "NcFloat32",
    ///     "isReadOnly": false,
    ///     "isNullable": false,
    ///     "isSequence": false,
    ///     "isDeprecated": false,
    ///     "constraints": { "defaultValue": 0, "minimum": -80, "maximum": 20, "step": 0.1 }
    /// }))?;
    /// let runtime_constraints = [];
    /// let datatypes = [];
    ///
    /// property.check_value(&json!(-3.3), &runtime_constraints, &datatypes).unwrap();
    /// let error = property.check_value(&json!(25), &runtime_constraints, &datatypes).unwrap_err();
    /// assert_eq!(error.to_string(), "value is 25, but the maximum is 20");
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    pub fn check_value(
        &self,
        value: &Value,
        runtime_constraints: &[NcPropertyConstraints],
        datatypes: &[NcDatatypeDescriptor],
    ) -> Result<(), ConstraintError> {
        let bounds = runtime_constraints
            .iter()
            .find(|constraints| constraints.property_id() == self.id)
            .map(Bounds::from)
            .or_else(|| self.constraints.as_ref().map(Bounds::from));
        Checker { datatypes }.check(
            value,
            &Type {
                name: self.type_name.as_deref(),
                is_nullable: self.is_nullable,
                is_sequence: self.is_sequence,
                bounds,
            },
        )
    }

    /// Checks whether a value is permitted for an item of this property, which has to be a
    /// sequence. To be used when a single item is set or added.
    ///
    /// This works like [`check_value`](Self::check_value), except that the
    /// [`path`](ConstraintError::path) of errors starts at the item. The number of items is not
    /// subject to constraints.
    pub fn check_item(
        &self,
        item: &Value,
        runtime_constraints: &[NcPropertyConstraints],
        datatypes: &[NcDatatypeDescriptor],
    ) -> Result<(), ConstraintError> {
        let sequence = Value::from(vec![item.clone()]);
        self.check_value(&sequence, runtime_constraints, datatypes)
            .map_err(|mut error| {
                if let Some(path) = error.path.strip_prefix("[0]") {
                    error.path = path.to_owned();
                }
                error
            })
    }
}

impl NcParameterDescriptor {
    /// Checks whether a value is permitted for this method parameter. Returns the first problem
    /// found.
    ///
    /// This works like [`NcPropertyDescriptor::check_value`], but there are no runtime constraints.
    /// It can't check the values passed to generic methods like
    /// [`Set`](super::classes::nc_object::Set), since they may be of any type as far as the method
    /// is concerned.
    pub fn check_value(
        &self,
        value: &Value,
        datatypes: &[NcDatatypeDescriptor],
    ) -> Result<(), ConstraintError> {
        Checker { datatypes }.check(
            value,
            &Type {
                name: self.type_name.as_deref(),
                is_nullable: self.is_nullable,
                is_sequence: self.is_sequence,
                bounds: self.constraints.as_ref().map(Bounds::from),
            },
        )
    }
}

/// The common parts of parameter and property constraints.
#[derive(Clone, Copy)]
enum Bounds<'a> {
    Number {
        maximum: Option<&'a Number>,
        minimum: Option<&'a Number>,
        step: Option<&'a Number>,
    },
    String {
        max_characters: Option<u32>,
        pattern: Option<&'a str>,
    },
    None,
}

macro_rules! bounds_from {
    ($name:ident) => {
        impl<'a> From<&'a $name> for Bounds<'a> {
            fn from(constraints: &'a $name) -> Self {
                match constraints {
                    $name::Number(constraints) => Self::Number {
                        maximum: constraints.maximum.as_ref(),
                        minimum: constraints.minimum.as_ref(),
                        step: constraints.step.as_ref(),
                    },
                    $name::String(constraints) => Self::String {
                        max_characters: constraints.max_characters,
                        pattern: constraints.pattern.as_deref(),
                    },
                    $name::Base(_) => Self::None,
                }
            }
        }
    };
}

bounds_from!(NcParameterConstraints);
bounds_from!(NcPropertyConstraints);

impl Bounds<'_> {
    fn check(self, value: &Value) -> Result<(), Violation> {
        match self {
            Self::Number {
                maximum,
                minimum,
                step,
            } => {
                let Value::Number(value) = value else {
                    return Err(wrong_type(value, "number"));
                };
                check_number(value, maximum, minimum, step)
            }
            Self::String {
                max_characters,
                pattern,
            } => {
                let Value::String(value) = value else {
                    return Err(wrong_type(value, "string"));
                };
                check_string(value, max_characters, pattern)
            }
            Self::None => Ok(()),
        }
    }
}

fn wrong_type(value: &Value, expected: impl Into<String>) -> Violation {
    if value.is_null() {
        Violation::NotNullable
    } else {
        Violation::WrongType {
            value: value.clone(),
            expected: expected.into(),
        }
    }
}

fn check_number(
    value: &Number,
    maximum: Option<&Number>,
    minimum: Option<&Number>,
    step: Option<&Number>,
) -> Result<(), Violation> {
    if let Some(minimum) = minimum
        && compare(value, minimum) == Some(Ordering::Less)
    {
        return Err(Violation::BelowMinimum {
            value: value.clone(),
            minimum: minimum.clone(),
        });
    }
    if let Some(maximum) = maximum
        && compare(value, maximum) == Some(Ordering::Greater)
    {
        return Err(Violation::AboveMaximum {
            value: value.clone(),
            maximum: maximum.clone(),
        });
    }
    if let Some(step) = step {
        let zero = Number::from(0);
        let origin = minimum.or(maximum).unwrap_or(&zero);
        if !is_multiple(value, origin, step) {
            return Err(Violation::StepMismatch {
                value: value.clone(),
                step: step.clone(),
                origin: origin.clone(),
            });
        }
    }
    Ok(())
}

/// Whether the distance between value and origin is a multiple of the step.
fn is_multiple(value: &Number, origin: &Number, step: &Number) -> bool {
    if let (Some(value), Some(origin), Some(step)) =
        (value.as_i128(), origin.as_i128(), step.as_i128())
    {
        return step <= 0 || (value - origin) % step == 0;
    }

    let (Some(value), Some(origin), Some(step)) = (value.as_f64(), origin.as_f64(), step.as_f64())
    else {
        return true;
    };
    if step <= 0.0 {
        return true;
    }
    let nearest = origin + ((value - origin) / step).round() * step;
    let tolerance = 16.0 * f64::EPSILON * (value.abs() + origin.abs());
    // values of type `NcFloat32` may have been converted from single to double precision
    let is_single_precision = f64::from(value as f32) == value;
    (value - nearest).abs() <= tolerance || (is_single_precision && nearest as f32 == value as f32)
}

fn check_string(
    value: &str,
    max_characters: Option<u32>,
    pattern: Option<&str>,
) -> Result<(), Violation> {
    if let Some(max_characters) = max_characters {
        let length = value.chars().count();
        if length > max_characters as usize {
            return Err(Violation::TooLong {
                length,
                max_characters,
            });
        }
    }
    if let Some(pattern) = pattern {
        // the pattern has to be valid on its own, or else the group could be closed prematurely
        let regex = Regex::new(pattern)
            .and_then(|_| Regex::new(&format!(r"\A(?:{pattern})\z")))
            .map_err(|_| Violation::UnsupportedPattern {
                pattern: pattern.to_owned(),
            })?;
        if !regex.is_match(value) {
            return Err(Violation::PatternMismatch {
                value: value.to_owned(),
                pattern: pattern.to_owned(),
            });
        }
    }
    Ok(())
}

/// Describes a property, parameter or field.
struct Type<'a> {
    name: Option<&'a str>,
    is_nullable: bool,
    is_sequence: bool,
    bounds: Option<Bounds<'a>>,
}

struct Checker<'a> {
    datatypes: &'a [NcDatatypeDescriptor],
}

impl<'a> Checker<'a> {
    fn check(&self, value: &Value, r#type: &Type) -> Result<(), ConstraintError> {
        if value.is_null() {
            return if r#type.is_nullable {
                Ok(())
            } else {
                Err(Violation::NotNullable.into())
            };
        }
        if r#type.is_sequence {
            check_items(value, r#type.name.unwrap_or("any"), |item| {
                self.check_named(item, r#type.name, r#type.bounds)
            })
        } else {
            self.check_named(value, r#type.name, r#type.bounds)
        }
    }

    /// Checks a value against a datatype, or only against the bounds if it may be of any type.
    fn check_named(
        &self,
        value: &Value,
        name: Option<&str>,
        bounds: Option<Bounds>,
    ) -> Result<(), ConstraintError> {
        match name {
            Some(name) => self.check_datatype(value, name, bounds),
            None => check_bounds(value, bounds),
        }
    }

    fn check_datatype(
        &self,
        value: &Value,
        name: &str,
        bounds: Option<Bounds>,
    ) -> Result<(), ConstraintError> {
        let mut name = name;
        let mut bounds = bounds;

        // follow aliases, of which there can't be more than datatypes unless there is a cycle
        for _ in 0..=self.datatypes.len() {
            let Some(datatype) = self.find(name) else {
                return match is_primitive(value, name) {
                    Some(true) => check_bounds(value, bounds),
                    Some(false) => Err(wrong_type(value, name).into()),
                    None => Err(Violation::UnknownDatatype {
                        name: name.to_owned(),
                    }
                    .into()),
                };
            };
            // constraints of previous levels are overridden rather than combined
            bounds = bounds.or_else(|| datatype.constraints.as_ref().map(Bounds::from));

            match &datatype.details {
                NcDatatypeDetails::Primitive => {
                    // types not defined by the specification can't be checked
                    return if is_primitive(value, name) == Some(false) {
                        Err(wrong_type(value, name).into())
                    } else {
                        check_bounds(value, bounds)
                    };
                }
                NcDatatypeDetails::Typedef {
                    parent_type,
                    is_sequence: true,
                } => {
                    return check_items(value, parent_type, |item| {
                        self.check_datatype(item, parent_type, bounds)
                    });
                }
                NcDatatypeDetails::Typedef { parent_type, .. } => name = parent_type,
                NcDatatypeDetails::Struct { .. } => return self.check_struct(value, datatype),
                NcDatatypeDetails::Enum { items } => {
                    if !value.is_u64() {
                        return Err(wrong_type(value, name).into());
                    }
                    if !items.iter().any(|item| *value == item.value) {
                        return Err(Violation::UnknownItem {
                            value: value.clone(),
                            datatype: name.to_owned(),
                        }
                        .into());
                    }
                    return check_bounds(value, bounds);
                }
            }
        }

        Err(cyclic(name))
    }

    /// Checks the fields of a struct, including inherited ones. Additional fields are accepted,
    /// since the value may be of a derived datatype. Constraints are those of the fields.
    fn check_struct(
        &self,
        value: &Value,
        datatype: &'a NcDatatypeDescriptor,
    ) -> Result<(), ConstraintError> {
        let Value::Object(object) = value else {
            return Err(wrong_type(value, &datatype.name).into());
        };

        let mut datatype = datatype;
        for _ in 0..self.datatypes.len() {
            let NcDatatypeDetails::Struct {
                fields,
                parent_type,
            } = &datatype.details
            else {
                // a struct can't be derived from anything else
                return Err(Violation::UnknownDatatype {
                    name: datatype.name.clone(),
                }
                .into());
            };
            for field in fields {
                let Some(value) = object.get(&field.name) else {
                    return Err(Violation::MissingField {
                        field: field.name.clone(),
                    }
                    .into());
                };
                let r#type = Type {
                    name: field.type_name.as_deref(),
                    is_nullable: field.is_nullable,
                    is_sequence: field.is_sequence,
                    bounds: field.constraints.as_ref().map(Bounds::from),
                };
                self.check(value, &r#type)
                    .map_err(|error| error.within(&format!(".{}", field.name)))?;
            }
            let Some(parent_type) = parent_type else {
                return Ok(());
            };
            datatype = self
                .find(parent_type)
                .ok_or_else(|| Violation::UnknownDatatype {
                    name: parent_type.clone(),
                })?;
        }

        Err(cyclic(&datatype.name))
    }

    fn find(&self, name: &str) -> Option<&'a NcDatatypeDescriptor> {
        self.datatypes.iter().find(|datatype| datatype.name == name)
    }
}

fn cyclic(name: &str) -> ConstraintError {
    Violation::CyclicDatatype {
        name: name.to_owned(),
    }
    .into()
}

fn check_bounds(value: &Value, bounds: Option<Bounds>) -> Result<(), ConstraintError> {
    Ok(bounds.map_or(Ok(()), |bounds| bounds.check(value))?)
}

fn check_items(
    value: &Value,
    item_type: &str,
    check: impl Fn(&Value) -> Result<(), ConstraintError>,
) -> Result<(), ConstraintError> {
    let Value::Array(items) = value else {
        return Err(wrong_type(value, format!("sequence<{item_type}>")).into());
    };
    items.iter().enumerate().try_for_each(|(index, item)| {
        check(item).map_err(|error| error.within(&format!("[{index}]")))
    })
}

/// Whether a value is of the given primitive datatype. `None` if there is no such datatype.
fn is_primitive(value: &Value, name: &str) -> Option<bool> {
    let is_integer = |min: i128, max: i128| matches!(value, Value::Number(n) if n.as_i128().is_some_and(|n| (min..=max).contains(&n)));
    Some(match name {
        "NcBoolean" => value.is_boolean(),
        "NcInt16" => is_integer(i16::MIN.into(), i16::MAX.into()),
        "NcInt32" => is_integer(i32::MIN.into(), i32::MAX.into()),
        "NcInt64" => is_integer(i64::MIN.into(), i64::MAX.into()),
        "NcUint16" => is_integer(0, u16::MAX.into()),
        "NcUint32" => is_integer(0, u32::MAX.into()),
        "NcUint64" => is_integer(0, u64::MAX.into()),
        // many JSON libraries omit the decimal point of integral values
        "NcFloat32" => value.as_f64().is_some_and(|n| (n as f32).is_finite()),
        "NcFloat64" => value.is_number(),
        "NcString" => value.is_string(),
        _ => return None,
    })
}

impl From<Violation> for ConstraintError {
    fn from(violation: Violation) -> Self {
        Self {
            path: String::new(),
            violation,
        }
    }
}

impl ConstraintError {
    /// Prepends the location of the value which was checked.
    fn within(mut self, parent: &str) -> Self {
        self.path.insert_str(0, parent);
        self
    }
}
