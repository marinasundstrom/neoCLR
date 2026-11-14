//! Bounded Object value dispatch for intrinsic strings and boxed values.
use crate::{
    Fault, Module, Value,
    metadata::{Function, Type},
    value::ObjectReference,
};

/// Strings and supported boxed primitives have intrinsic content/value contracts.
/// Other types still require their own validated equality/hash implementation.
pub(crate) fn dispatch(
    module: &Module,
    object: &ObjectReference,
    contract: &Function,
    arguments: &[Value],
) -> Result<Option<Value>, Fault> {
    if !matches!(
        object.concrete_type(),
        Type::Int32
            | Type::SByte
            | Type::Byte
            | Type::Int16
            | Type::UInt16
            | Type::UInt32
            | Type::UInt64
            | Type::IntPtr
            | Type::UIntPtr
            | Type::Int64
            | Type::Boolean
            | Type::Single
            | Type::Double
            | Type::Char
            | Type::String
    ) && module
        .type_definition(&object.concrete_type())
        .is_none_or(|definition| {
            definition.enum_info.is_none()
                && definition.memory_view.is_none_or(|kind| kind.is_borrowed())
        })
        || contract.owner.as_ref() != Some(&Type::from_name("System.Object"))
        || !crate::object_root::owns_slot(module, contract)
        || !contract.instance
        || !contract.is_virtual
        || contract.is_abstract
        || contract.receiver_byref
        || contract.no_result
        || !contract.generic_parameters.is_empty()
        || !contract.generic_arguments.is_empty()
    {
        return Ok(None);
    }
    let equality = contract.name == "System.Object.Equals"
        && contract.parameters == [Type::from_name("System.Object")]
        && contract.returns == Type::Boolean;
    let hashing = contract.name == "System.Object.GetHashCode"
        && contract.parameters.is_empty()
        && contract.returns == Type::Int32;
    let display = contract.name == "System.Object.ToString"
        && contract.parameters.is_empty()
        && contract.returns == Type::String;
    if !equality && !hashing && !display {
        return Ok(None);
    }
    if module
        .type_definition(&object.concrete_type())
        .is_some_and(|definition| {
            definition
                .memory_view
                .is_some_and(|kind| !kind.is_borrowed())
        })
    {
        if display {
            return Ok(None); // Ordinary diagnostic type display, not byte decoding.
        }
        let Value::MemoryView(view) = object.reference.read()? else {
            return Err(Fault::new("invalid boxed memory storage"));
        };
        if hashing {
            return Ok(Some(Value::Int32(view.region_hash()?)));
        }
        let [other] = arguments else {
            return Err(Fault::new("memory equality requires one Object argument"));
        };
        let equal = if let Value::ObjectReference(other) = other {
            match other.reference.read()? {
                Value::MemoryView(other) => view.region_equals(&other)?,
                _ => false,
            }
        } else {
            false
        };
        return Ok(Some(Value::Boolean(equal)));
    }
    // Authored text overrides use the same body for typed and boxed calls.
    // Retain intrinsic defaults for libraries without those declarations.
    if matches!(object.concrete_type(), Type::String | Type::Char) {
        if let Ok(target) = crate::inheritance::dispatch(module, &object.concrete_type(), contract)
        {
            if target.owner == Some(object.concrete_type()) && target.is_override {
                return Ok(None);
            }
        }
    }
    let value = intrinsic_value(module, object)?;
    if display {
        if let Some(info) = module
            .type_definition(&object.concrete_type())
            .and_then(|definition| definition.enum_info.as_ref())
        {
            if let IntrinsicValue::Int32(bits) = value {
                return Ok(Some(Value::String(crate::enums::format(info, bits).into())));
            }
        }
        return Ok(value.display().map(Value::String));
    }
    if hashing {
        return Ok(Some(Value::Int32(value.hash())));
    }
    let [other] = arguments else {
        return Err(Fault::new(
            "intrinsic Object equality requires one Object argument",
        ));
    };
    let equal = match other {
        Value::NullObjectReference(_) | Value::Function(_) => false,
        Value::ObjectReference(other) => {
            other.reference.assigned()?;
            if other.concrete_type() == object.concrete_type() {
                value.equals(&intrinsic_value(module, other)?)
            } else {
                false
            }
        }
        _ => {
            return Err(Fault::new(
                "intrinsic Object equality requires an Object argument",
            ));
        }
    };
    Ok(Some(Value::Boolean(equal)))
}

// Keep full payloads for equality; a hash can collide and must never be the
// compared value. Floating Object equality intentionally treats NaNs as equal.
enum IntrinsicValue {
    Int32(i32),
    Int64(i64),
    UInt32(u32),
    UInt64(u64),
    Boolean(u8),
    Single(f32),
    Double(f64),
    Char(String),
    String(crate::StringValue),
}

impl IntrinsicValue {
    fn equals(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Int32(a), Self::Int32(b)) => a == b,
            (Self::Int64(a), Self::Int64(b)) => a == b,
            (Self::UInt32(a), Self::UInt32(b)) => a == b,
            (Self::UInt64(a), Self::UInt64(b)) => a == b,
            (Self::Boolean(a), Self::Boolean(b)) => a == b,
            (Self::Char(a), Self::Char(b)) => crate::string_normalization::compare(a, b).is_eq(),
            (Self::String(a), Self::String(b)) => {
                crate::string_normalization::compare(a, b).is_eq()
            }
            (Self::Single(a), Self::Single(b)) => a == b || (a.is_nan() && b.is_nan()),
            (Self::Double(a), Self::Double(b)) => a == b || (a.is_nan() && b.is_nan()),
            _ => false,
        }
    }

    fn display(&self) -> Option<crate::StringValue> {
        Some(match *self {
            Self::Int32(value) => value.to_string().into(),
            Self::Int64(value) => value.to_string().into(),
            Self::UInt32(value) => value.to_string().into(),
            Self::UInt64(value) => value.to_string().into(),
            Self::Boolean(value) => if value != 0 { "True" } else { "False" }.into(),
            Self::Char(ref value) => value.clone().into(),
            Self::String(ref value) => value.clone(),
            Self::Single(_) | Self::Double(_) => {
                let (value, single) = match *self {
                    Self::Single(v) => (v as f64, true),
                    Self::Double(v) => (v, false),
                    _ => unreachable!(),
                };
                let buffer =
                    crate::numeric_format_core::format(value, single, b'G', -1, false).ok()?;
                std::str::from_utf8(&buffer.bytes[..buffer.len])
                    .ok()?
                    .to_owned()
                    .into()
            }
        })
    }

    fn hash(&self) -> i32 {
        match *self {
            Self::Int32(value) => value,
            Self::Int64(value) => (value as i32) ^ ((value >> 32) as i32),
            Self::UInt32(value) => value as i32,
            Self::UInt64(value) => (value as i32) ^ ((value >> 32) as i32),
            Self::Boolean(value) => i32::from(value != 0),
            Self::Char(ref value) => crate::string_normalization::hash(value),
            Self::String(ref value) => crate::string_normalization::hash(value),
            Self::Single(value) => {
                let bits = if value == 0.0 {
                    0
                } else if value.is_nan() {
                    0x7f80_0000
                } else {
                    value.to_bits()
                };
                bits as i32
            }
            Self::Double(value) => {
                let bits = if value == 0.0 {
                    0
                } else if value.is_nan() {
                    0x7ff0_0000_0000_0000
                } else {
                    value.to_bits()
                };
                (bits as i32) ^ ((bits >> 32) as i32)
            }
        }
    }
}

fn intrinsic_value(module: &Module, object: &ObjectReference) -> Result<IntrinsicValue, Fault> {
    if module
        .type_definition(&object.concrete_type())
        .is_some_and(|definition| definition.enum_info.is_some())
    {
        if let Value::Object { fields, .. } = object.reference.read()? {
            if let [Value::Int32(bits)] = fields.as_slice() {
                return Ok(IntrinsicValue::Int32(*bits));
            }
        }
        return Err(Fault::new("invalid boxed enum storage"));
    }
    match (object.concrete_type(), object.reference.read()?) {
        (Type::Int32, Value::Int32(value)) => Ok(IntrinsicValue::Int32(value)),
        (Type::SByte, Value::SByte(value)) => Ok(IntrinsicValue::Int32(value as i32)),
        (Type::Byte, Value::Byte(value)) => Ok(IntrinsicValue::Int32(value as i32)),
        (Type::Int16, Value::Int16(value)) => Ok(IntrinsicValue::Int32(value as i32)),
        (Type::UInt16, Value::UInt16(value)) => Ok(IntrinsicValue::Int32(value as i32)),
        (Type::UInt32, Value::UInt32(value)) => Ok(IntrinsicValue::UInt32(value)),
        (Type::UInt64, Value::UInt64(value)) => Ok(IntrinsicValue::UInt64(value)),
        (Type::IntPtr, Value::IntPtr(value)) => Ok(IntrinsicValue::Int64(value as i64)),
        (Type::UIntPtr, Value::UIntPtr(value)) => Ok(IntrinsicValue::UInt64(value as u64)),
        (Type::Int64, Value::Int64(value)) => Ok(IntrinsicValue::Int64(value)),
        (Type::Boolean, Value::Boolean(value)) => Ok(IntrinsicValue::Boolean(u8::from(value))),
        (Type::Boolean, Value::BooleanBits(value)) => Ok(IntrinsicValue::Boolean(value)),
        (Type::Single, Value::Single(value)) => Ok(IntrinsicValue::Single(value)),
        (Type::Double, Value::Double(value)) => Ok(IntrinsicValue::Double(value)),
        (Type::Char, Value::Char(value)) => Ok(IntrinsicValue::Char(value)),
        (Type::String, Value::String(value)) => Ok(IntrinsicValue::String(value)),
        _ => Err(Fault::new("intrinsic Object has an invalid payload")),
    }
}

#[cfg(test)]
mod tests {
    use super::IntrinsicValue;

    #[test]
    fn string_object_display_retains_text_owner() {
        let text = crate::StringValue::from("display 👩‍💻");
        let value = IntrinsicValue::String(text.clone());
        let display = value.display().unwrap();
        assert_eq!(display, text);
        assert_eq!(display.as_ptr(), text.as_ptr());
    }

    #[test]
    fn floating_object_nan_payloads_and_zero_hashes_are_canonical() {
        for bits in [0x7f80_0001, 0x7fc0_0000, 0xffc0_1234] {
            let value = IntrinsicValue::Single(f32::from_bits(bits));
            assert!(value.equals(&IntrinsicValue::Single(f32::NAN)));
            assert_eq!(value.hash(), 0x7f80_0000);
        }
        for bits in [
            0x7ff0_0000_0000_0001,
            0x7ff8_0000_0000_0000,
            0xfff8_0000_0000_1234,
        ] {
            let value = IntrinsicValue::Double(f64::from_bits(bits));
            assert!(value.equals(&IntrinsicValue::Double(f64::NAN)));
            assert_eq!(value.hash(), 0x7ff0_0000);
        }
        for (positive, negative) in [
            (IntrinsicValue::Single(0.0), IntrinsicValue::Single(-0.0)),
            (IntrinsicValue::Double(0.0), IntrinsicValue::Double(-0.0)),
        ] {
            assert!(positive.equals(&negative));
            assert_eq!(positive.hash(), 0);
            assert_eq!(negative.hash(), 0);
        }
        for (value, expected) in [
            (IntrinsicValue::Single(1.5), 0x3fc0_0000),
            (IntrinsicValue::Double(1.5), 0x3ff8_0000),
            (IntrinsicValue::Single(f32::from_bits(1)), 1),
            (IntrinsicValue::Double(f64::from_bits(1)), 1),
            (
                IntrinsicValue::Single(f32::NEG_INFINITY),
                0xff80_0000u32 as i32,
            ),
            (
                IntrinsicValue::Double(f64::NEG_INFINITY),
                0xfff0_0000u32 as i32,
            ),
        ] {
            assert_eq!(value.hash(), expected);
        }
        assert!(!IntrinsicValue::Single(f32::NAN).equals(&IntrinsicValue::Double(f64::NAN)));
        assert_eq!(IntrinsicValue::Single(1.0).display().unwrap().as_str(), "1");
        assert_eq!(IntrinsicValue::Double(1.0).display().unwrap().as_str(), "1");
    }
}
