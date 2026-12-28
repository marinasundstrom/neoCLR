//! Checked private property execution over loaded metadata, using ordinary calls.
use crate::{
    Fault, Module, Value,
    metadata::{Function, FunctionRef, Instruction as Op, Representation, Type},
};

#[derive(Debug, Clone, Copy)]
#[repr(i32)]
enum Error {
    UnboundType = 1,
    UnsupportedShape = 2,
    AccessDenied = 3,
    InvalidProperty = 4,
    MissingAccessor = 5,
    InvalidReceiver = 6,
    InvalidValue = 7,
}

struct Accessor {
    validator: Option<Op>,
    owner: Type,
    value_type: Type,
    target: FunctionRef,
    no_result: bool,
    value_receiver: bool,
}

pub(crate) fn supported_value(module: &Module, ty: &Type) -> bool {
    module.is_object_reference_type(ty)
        || matches!(
            ty,
            Type::Boolean
                | Type::Char
                | Type::SByte
                | Type::Byte
                | Type::Int16
                | Type::UInt16
                | Type::Int32
                | Type::UInt32
                | Type::Int64
                | Type::UInt64
                | Type::IntPtr
                | Type::UIntPtr
                | Type::Single
                | Type::Double
        )
}

/// Payload shapes accepted by the interpreter and native property adapters.
pub fn supported_property_value(module: &Module, ty: &Type, exact: bool) -> bool {
    (exact || crate::reflection_members::has_boxed_view(module, ty))
        && (supported_value(module, ty)
            || module.is_boxable_record_property(ty)
            || exact && matches!(ty, Type::Union(_)))
}

pub(crate) fn value_matches(module: &Module, value: &Value, target: &Type) -> bool {
    match value {
        Value::NullObjectReference(_) => module.is_object_reference_type(target),
        Value::ObjectReference(object) => {
            let actual = object.concrete_type();
            actual == *target
                || (module.is_object_reference_type(target)
                    && (*target == Type::from_name("System.Object")
                        || module.reference_assignable(&actual, target)
                        || (crate::interfaces::interface_definition(module, target).is_ok()
                            && crate::interfaces::ensure_implementation(module, &actual, target)
                                .is_ok())))
        }
        _ => false,
    }
}

fn resolve(module: &Module, args: &[Value], setter: bool, exact: bool) -> Result<Accessor, Error> {
    if args.len() != if setter { 4 } else { 3 } {
        return Err(Error::InvalidProperty);
    }
    let owner = crate::reflection_execution::bound_type(module, &args[0])
        .map_err(|_| Error::UnboundType)?;
    let definition = module
        .type_definition(&owner)
        .ok_or(Error::UnsupportedShape)?;
    if (setter && !definition.is_reference_type)
        || definition.enum_info.is_some()
        || definition.representation != Representation::Record
        || !definition.generic_parameters.is_empty()
    {
        return Err(Error::UnsupportedShape);
    }
    let Value::Int32(index) = args[1] else {
        return Err(Error::InvalidProperty);
    };
    let property = usize::try_from(index)
        .ok()
        .and_then(|i| definition.properties.get(i))
        .ok_or(Error::InvalidProperty)?;
    if !property.instance
        || !property.parameters.is_empty()
        || !supported_property_value(module, &property.ty, exact)
    {
        return Err(Error::UnsupportedShape);
    }
    let mut target = if setter {
        &property.setter
    } else {
        &property.getter
    }
    .clone()
    .ok_or(Error::MissingAccessor)?;
    let method = crate::vm::resolve(module, &target).map_err(|_| Error::InvalidProperty)?;
    if method.receiver_byref == definition.is_reference_type
        || !method.instance
        || method.is_internal_call()
        || method.pinvoke.is_some()
    {
        return Err(Error::UnsupportedShape);
    }
    if !crate::metadata_origin::reflection_public(module, &owner, &method) {
        return Err(Error::AccessDenied);
    }
    crate::access::check_call(module, None, &method).map_err(|_| Error::AccessDenied)?;
    crate::access::check_signature(module, None, &method).map_err(|_| Error::AccessDenied)?;
    let Value::ObjectReference(receiver) = &args[2] else {
        return Err(Error::InvalidReceiver);
    };
    if receiver.concrete_type() != owner
        && !module.reference_assignable(&receiver.concrete_type(), &owner)
    {
        return Err(Error::InvalidReceiver);
    }
    if setter {
        let valid = if exact {
            matches!(&args[3], Value::Erased(v) if v.ty() == property.ty)
        } else {
            value_matches(module, &args[3], &property.ty)
        };
        if !valid {
            return Err(Error::InvalidValue);
        }
    }
    let validator = setter
        .then(|| crate::reflection_members::parameter_validator(module, module, &method, 0))
        .flatten();
    target.definition = method.definition;
    Ok(Accessor {
        validator,
        owner,
        value_type: property.ty.clone(),
        target,
        no_result: method.no_result,
        value_receiver: !definition.is_reference_type,
    })
}

pub(crate) fn adapter(
    module: &Module,
    service: &Function,
    args: &mut [Value],
    setter: bool,
    exact: bool,
    check: bool,
) -> Result<Function, Fault> {
    let mut adapter = service.clone();
    adapter.impl_flags = 0;
    let accessor = match resolve(module, args, setter, exact) {
        Ok(a) => a,
        Err(e) if check => {
            adapter.body = vec![Op::Int(e as i32), Op::Return];
            return Ok(adapter);
        }
        Err(e) => {
            return Err(Fault::new(format!(
                "reflection property access rejected: {e:?}"
            )));
        }
    };
    let reference_value = module.is_object_reference_type(&accessor.value_type);
    let mut body = Vec::new();
    if let Some(validator) = accessor.validator {
        body.extend([
            Op::Arg(3),
            if exact {
                Op::UnpackValue(accessor.value_type.clone())
            } else {
                Op::UnboxAny(accessor.value_type.clone())
            },
        ]);
        crate::reflection_members::guard_validator(
            &mut body,
            validator,
            Error::InvalidValue as i32,
            check,
        );
    }
    if check {
        body.extend([Op::Int(0), Op::Return]);
        adapter.body = body;
        return Ok(adapter);
    }
    body.push(Op::Arg(2));
    if accessor.value_receiver {
        let Value::ObjectReference(receiver) = &args[2] else {
            unreachable!()
        };
        args[2] = Value::SlotReference(receiver.reference.clone());
    } else {
        body.push(Op::CastClass(accessor.owner.clone()));
    }
    if setter {
        body.push(Op::Arg(3));
        body.push(if exact {
            Op::UnpackValue(accessor.value_type.clone())
        } else if reference_value {
            Op::CastClass(accessor.value_type.clone())
        } else {
            Op::UnboxAny(accessor.value_type.clone())
        });
    }
    body.push(if accessor.value_receiver {
        Op::Call(accessor.target)
    } else {
        Op::CallVirtual(accessor.target)
    });
    if setter {
        if accessor.no_result && !service.no_result {
            body.push(Op::Void);
        } else if !accessor.no_result && service.no_result {
            body.push(Op::Pop);
        }
    } else {
        body.push(if exact {
            Op::PackValue(accessor.value_type)
        } else if reference_value {
            Op::CastClass(Type::from_name("System.Object"))
        } else {
            Op::BoxValue(accessor.value_type)
        });
    }
    body.push(Op::Return);
    if accessor.value_receiver {
        adapter.parameters[2] = Type::ByRef(Box::new(accessor.owner));
    }
    adapter.impl_flags = 0;
    adapter.body = body;
    Ok(adapter)
}
