//! Bounded dynamic calls and fields, executed through ordinary interpreter frames.
use crate::reflection_properties::{supported_value, value_matches};
use crate::{
    Fault, Module, Value,
    metadata::{Function, FunctionRef, Instruction as Op, Representation, Type, Visibility},
};

#[derive(Clone, Copy, Debug)]
#[repr(i32)]
enum Error {
    Unbound = 1,
    Unsupported = 2,
    Access = 3,
    Missing = 4,
    Receiver = 6,
    Value = 7,
    Arguments = 8,
    Ambiguous = 9,
}
struct Plan {
    body: Vec<Op>,
}
impl Plan {
    fn checked(mut guards: Vec<Op>) -> Self {
        guards.extend([Op::Int(0), Op::Return]);
        Self { body: guards }
    }
}
fn object() -> Type {
    Type::from_name("System.Object")
}
/// Field reflection transports supported scalars, references and structural unions as exact Values.
pub fn supported_field_value(module: &Module, ty: &Type, exact: bool) -> bool {
    (exact || has_boxed_view(module, ty))
        && (supported_value(module, ty) || matches!(ty, Type::Union(_)))
}

/// Runtime and retained field adapters share the same intrinsic signatures.
pub fn field_signature(setter: bool, check: bool, exact: bool) -> (Vec<Type>, Type) {
    let mut parameters = vec![
        Type::RuntimeTypeHandle,
        Type::Int32,
        Type::from_name("System.Object"),
    ];
    let payload = if exact { Type::Value } else { object() };
    if setter {
        parameters.push(payload.clone());
    }
    (
        parameters,
        if check || setter {
            Type::Int32
        } else {
            payload
        },
    )
}

fn values(value: &Value, element_type: &Type) -> Result<Vec<Value>, Error> {
    let Value::ObjectReference(array) = value else {
        return Err(Error::Arguments);
    };
    let Value::Array { element, elements } =
        array.reference.read().map_err(|_| Error::Arguments)?
    else {
        return Err(Error::Arguments);
    };
    if element != *element_type {
        return Err(Error::Arguments);
    }
    Ok(elements)
}
/// A validator is ordinary managed code with the slot's storage type as its only argument.
pub fn parameter_validator(
    module: &Module,
    executable: &Module,
    f: &Function,
    index: usize,
) -> Option<Op> {
    let token = *f.origin.as_ref()?.parameter_tokens.get(index)?;
    slot_validator(
        module,
        executable,
        &f.custom_attributes,
        token,
        f.parameters.get(index)?,
    )
}

pub fn field_validator(
    module: &Module,
    executable: &Module,
    owner: &crate::metadata::TypeDef,
    ordinal: usize,
    ty: &Type,
) -> Option<Op> {
    let token = *owner.origin.as_ref()?.field_tokens.get(ordinal)?;
    slot_validator(module, executable, &owner.custom_attributes, token, ty)
}

fn slot_validator(
    module: &Module,
    executable: &Module,
    attributes: &[crate::metadata::CustomAttribute],
    token: u32,
    ty: &Type,
) -> Option<Op> {
    let attribute = attributes.iter().find(|a| {
        a.target_token == Some(token)
            && a.constructor
                .owner
                .as_ref()
                .and_then(|owner| module.type_definition(owner))
                .and_then(|owner| owner.origin.as_ref())
                .is_some_and(|o| {
                    o.module == "RangeMetadata.dll"
                        && o.name == "Raven.Experimental.RefinementValidatorAttribute"
                })
    })?;
    let invalid = || Op::Fault("Invalid refinement validator".into());
    let Some(crate::metadata::AttributeArgument::Type(owner)) = attribute.arguments.first() else {
        return Some(invalid());
    };
    let mut candidates = module.functions.iter().enumerate().filter(|(_, f)| {
        f.owner.as_ref() == Some(owner)
            && f.origin.as_ref().is_some_and(|o| o.name == "Validate")
            && !f.instance
            && f.generic_parameters.is_empty()
            && f.parameters.as_slice() == std::slice::from_ref(ty)
            && f.returns == Type::Boolean
    });
    let first = candidates.next();
    Some(match (first, candidates.next()) {
        (Some((index, _)), None) => Op::Call(target(&executable.functions[index])),
        _ => invalid(),
    })
}

pub(crate) fn guard_validator(body: &mut Vec<Op>, validator: Op, status: i32, check: bool) {
    body.push(validator);
    if check {
        body.extend([Op::BranchTrue(body.len() + 3), Op::Int(status), Op::Return]);
    } else {
        body.extend([
            Op::BranchTrue(body.len() + 2),
            Op::Fault("Invalid reflected value".into()),
        ]);
    }
}

fn convert(module: &Module, ty: &Type) -> Op {
    if module.is_object_reference_type(ty) {
        Op::CastClass(ty.clone())
    } else {
        Op::UnboxAny(ty.clone())
    }
}
fn target(f: &Function) -> FunctionRef {
    FunctionRef {
        import: None,
        definition: f.definition.clone(),
        name: f.name.clone(),
        owner: f.owner.clone(),
        instance: f.instance,
        generic_arguments: vec![],
        parameters: f.parameters.clone(),
    }
}
/// Object-based invocation can only supply a union through its reference view.
pub fn has_boxed_view(module: &Module, ty: &Type) -> bool {
    !matches!(ty, Type::Union(parts) if parts.iter().any(|part| !module.is_object_reference_type(part)))
}

pub fn supports_boxed_method(module: &Module, method: &Function) -> bool {
    let supported = |ty: &Type| supported_value(module, ty) && has_boxed_view(module, ty);
    method.parameters.iter().all(supported)
        && (method.returns == Type::Void || supported(&method.returns))
}

fn shape(module: &Module, f: &Function, constructor: bool, exact: bool) -> bool {
    f.generic_parameters.is_empty()
        && (!f.receiver_byref || exact && constructor)
        && !f.is_internal_call()
        && f.pinvoke.is_none()
        && !crate::interfaces::is_bodyless(module, f)
        && f.parameters.iter().all(|t| {
            if !constructor || exact {
                crate::reflection_properties::supported_property_value(module, t, true)
            } else {
                has_boxed_view(module, t) && supported_value(module, t)
            }
        })
        && (constructor
            || f.no_result
            || f.returns == Type::Void
            || crate::reflection_properties::supported_property_value(module, &f.returns, true))
}
pub(crate) fn search_candidate(module: &Module, owner: &Type, f: &Function) -> bool {
    f.owner.as_ref() == Some(owner)
        && f.instance
        && f.name.ends_with("..ctor")
        && shape(module, f, true, false)
        && crate::metadata_origin::reflection_public(module, owner, f)
        && crate::access::check_call(module, None, f).is_ok()
}

fn validate_target(
    module: &Module,
    owner: &Type,
    f: &Function,
    constructor: bool,
    exact: bool,
) -> Result<(), Error> {
    if !shape(module, f, constructor, exact) {
        return Err(Error::Unsupported);
    }
    if !crate::metadata_origin::reflection_public(module, owner, f) {
        return Err(Error::Access);
    }
    crate::access::check_call(module, None, f).map_err(|_| Error::Access)?;
    crate::access::check_signature(module, None, f).map_err(|_| Error::Access)
}

pub(crate) fn candidate_status(
    module: &Module,
    owner: &Type,
    f: &Function,
    constructor: bool,
) -> i32 {
    validate_target(module, owner, f, constructor, false).map_or_else(|e| e as i32, |_| 0)
}
fn matches(module: &Module, f: &Function, args: &[Value]) -> bool {
    f.parameters.len() == args.len()
        && f.parameters
            .iter()
            .zip(args)
            .all(|(t, v)| value_matches(module, v, t))
}
// kind: 0 selects a class constructor, 1 invokes a method, 2/3 access fields,
// 4/5 invoke a retained constructor with Value/boxed arguments; 6 invokes a boxed method.
fn plan(module: &Module, args: &[Value], kind: u8, check: bool) -> Result<Plan, Error> {
    let owner =
        crate::reflection_execution::bound_type(module, &args[0]).map_err(|_| Error::Unbound)?;
    let d = module.type_definition(&owner).ok_or(Error::Unsupported)?;
    let exact_constructor = matches!(kind, 4 | 5);
    if (!d.is_reference_type && !exact_constructor && !matches!(kind, 2 | 3 | 7 | 8))
        || d.representation != Representation::Record
        || (!d.generic_parameters.is_empty() && !exact_constructor)
    {
        return Err(Error::Unsupported);
    }
    if d.origin
        .as_ref()
        .is_some_and(|o| o.publicly_visible != Some(true))
    {
        return Err(Error::Access);
    }
    let Value::Int32(index) = args[1] else {
        return Err(Error::Missing);
    };
    let mut body = Vec::new();
    if matches!(kind, 2 | 3 | 7 | 8) {
        let setter = matches!(kind, 3 | 8);
        let exact = kind < 7;
        let index = usize::try_from(index).map_err(|_| Error::Missing)?;
        let matches_payload = |value: &Value, ty: &Type| {
            if exact {
                matches!(value, Value::Erased(v) if v.ty() == *ty)
            } else {
                value_matches(module, value, ty)
            }
        };
        let unpack = |ty: &Type| {
            if exact {
                Op::UnpackValue(ty.clone())
            } else {
                convert(module, ty)
            }
        };
        let validate = |body: &mut Vec<Op>, ty: &Type| {
            if let Some(validator) = field_validator(module, module, d, index, ty) {
                body.extend([Op::Arg(3), unpack(ty)]);
                guard_validator(body, validator, Error::Value as i32, check);
            }
        };
        let pack = |ty: Type| {
            if exact {
                Op::PackValue(ty)
            } else if module.is_object_reference_type(&ty) {
                Op::CastClass(object())
            } else {
                Op::BoxValue(ty)
            }
        };
        if index >= d.fields.len() {
            if d.visibility != Visibility::Public {
                return Err(Error::Access);
            }
            let slot = index - d.fields.len();
            if let Some(field) = d.static_fields.get(slot) {
                if field.visibility != Visibility::Public || setter && field.readonly {
                    return Err(Error::Access);
                }
                if !supported_field_value(module, &field.ty, exact) {
                    return Err(Error::Unsupported);
                }
                if setter {
                    if !matches_payload(&args[3], &field.ty) {
                        return Err(Error::Value);
                    }
                    validate(&mut body, &field.ty);
                    if check {
                        return Ok(Plan::checked(body));
                    }
                    body.extend([
                        Op::Arg(3),
                        unpack(&field.ty),
                        Op::SetStaticField { owner, index: slot },
                        Op::Int(0),
                    ]);
                } else {
                    body.push(Op::StaticField { owner, index: slot });
                    body.push(pack(field.ty.clone()));
                }
            } else {
                let literal = d
                    .literal_fields
                    .get(slot - d.static_fields.len())
                    .ok_or(Error::Missing)?;
                if literal.visibility != Visibility::Public || setter {
                    return Err(Error::Access);
                }
                body.extend([
                    literal
                        .value
                        .instruction()
                        .map_err(|_| Error::Unsupported)?,
                    pack(literal.value.ty()),
                ]);
            }
            if check {
                return Ok(Plan::checked(Vec::new()));
            }
            body.push(Op::Return);
            return Ok(Plan { body });
        }
        if !d.is_reference_type {
            return Err(Error::Unsupported);
        }
        let field = d.fields.get(index).ok_or(Error::Missing)?;
        if !supported_field_value(module, &field.ty, exact) {
            return Err(Error::Unsupported);
        }
        if field.visibility != Visibility::Public
            || d.origin.as_ref().is_some_and(|o| {
                o.field_access.get(index) != Some(&crate::metadata_origin::SourceAccess::Public)
            })
        {
            return Err(Error::Access);
        }
        if setter
            && (d
                .origin
                .as_ref()
                .is_some_and(|o| o.field_readonly.get(index) != Some(&false)))
        {
            return Err(Error::Access);
        }
        let Value::ObjectReference(receiver) = &args[2] else {
            return Err(Error::Receiver);
        };
        if !module.reference_assignable(&receiver.concrete_type(), &owner) {
            return Err(Error::Receiver);
        }
        if setter && !matches_payload(&args[3], &field.ty) {
            return Err(Error::Value);
        }
        let offset = crate::inheritance::fields(module, &owner)
            .map_err(|_| Error::Unsupported)?
            .len()
            - d.fields.len()
            + index;
        if d.visibility != Visibility::Public {
            return Err(Error::Access);
        }
        if setter {
            validate(&mut body, &field.ty);
        }
        if check {
            return Ok(Plan::checked(body));
        }
        body.extend([Op::Arg(2), Op::CastClass(owner)]);
        if setter {
            body.extend([
                Op::Arg(3),
                unpack(&field.ty),
                Op::SetField(offset),
                Op::Int(0),
            ]);
        } else {
            body.push(Op::Field(offset));
            body.push(pack(field.ty.clone()));
        }
    } else {
        let constructor = kind == 0 || exact_constructor;
        let boxed_arguments = matches!(kind, 0 | 5 | 6);
        let element_type = if boxed_arguments {
            object()
        } else {
            Type::Value
        };
        let arguments = values(&args[3], &element_type)?;
        if constructor && d.is_abstract {
            return Err(Error::Unsupported);
        }
        let f = if exact_constructor {
            // Definition rows are local to the defining module, including after
            // linking. Resolve the exact owner/row identity, never an overload.
            module
                .functions
                .iter()
                .find(|f| {
                    f.owner.as_ref().and_then(Type::definition_name) == owner.definition_name()
                        && f.definition
                            .as_ref()
                            .is_some_and(|id| id.index == index as u32)
                        && index >= 0
                        && f.instance
                        && f.name.ends_with("..ctor")
                })
                .ok_or(Error::Missing)?
        } else if constructor {
            if d.is_abstract || !module.reference_assignable(&owner, &object()) {
                return Err(Error::Unsupported);
            }
            let candidates: Vec<_> = module
                .functions
                .iter()
                .filter(|f| search_candidate(module, &owner, f) && matches(module, f, &arguments))
                .collect();
            if candidates.len() > 1 {
                return Err(Error::Ambiguous);
            }
            *candidates.first().ok_or(Error::Missing)?
        } else {
            module
                .functions
                .iter()
                .find(|f| {
                    f.owner.as_ref() == Some(&owner)
                        && f.definition
                            .as_ref()
                            .is_some_and(|id| id.index == index as u32)
                        && !f.name.ends_with("..ctor")
                })
                .ok_or(Error::Missing)?
        };
        let closed;
        let f = if exact_constructor && !d.generic_parameters.is_empty() {
            let Type::Constructed {
                arguments: type_arguments,
                ..
            } = &owner
            else {
                return Err(Error::Unbound);
            };
            let mut reference = target(f);
            reference.owner = Some(owner.clone());
            reference.parameters = f
                .parameters
                .iter()
                .map(|t| {
                    t.substitute_type_parameters(type_arguments)
                        .map_err(|_| Error::Unsupported)
                })
                .collect::<Result<_, _>>()?;
            closed = crate::vm::resolve_constructor(module, &reference)
                .map_err(|_| Error::Unsupported)?;
            &closed
        } else {
            f
        };
        validate_target(module, &owner, f, constructor, exact_constructor)?;
        if kind == 6 && !supports_boxed_method(module, f) {
            return Err(Error::Unsupported);
        }
        if kind == 5 && f.parameters.iter().any(|t| !has_boxed_view(module, t)) {
            return Err(Error::Unsupported);
        }
        let valid_arguments = if boxed_arguments {
            matches(module, f, &arguments)
        } else {
            arguments.len() == f.parameters.len()
                && arguments
                    .iter()
                    .zip(&f.parameters)
                    .all(|(value, ty)| matches!(value, Value::Erased(v) if v.ty() == *ty))
        };
        if !valid_arguments {
            return Err(Error::Arguments);
        }
        for (index, ty) in f.parameters.iter().enumerate() {
            if let Some(validator) = parameter_validator(module, module, f, index) {
                body.extend([
                    Op::Arg(3),
                    Op::Int(index as i32),
                    Op::ArrayElement(element_type.clone()),
                    if boxed_arguments {
                        convert(module, ty)
                    } else {
                        Op::UnpackValue(ty.clone())
                    },
                ]);
                guard_validator(&mut body, validator, Error::Arguments as i32, check);
            }
        }
        if !constructor && f.instance {
            let Value::ObjectReference(receiver) = &args[2] else {
                return Err(Error::Receiver);
            };
            if !module.reference_assignable(&receiver.concrete_type(), &owner) {
                return Err(Error::Receiver);
            }
        } else if !matches!(args[2], Value::NullObjectReference(_)) {
            return Err(Error::Receiver);
        }
        if check {
            return Ok(Plan::checked(body));
        }
        if !constructor && f.instance {
            body.extend([Op::Arg(2), Op::CastClass(owner.clone())]);
        }
        for (i, ty) in f.parameters.iter().enumerate() {
            body.extend([
                Op::Arg(3),
                Op::Int(i as i32),
                Op::ArrayElement(element_type.clone()),
                if boxed_arguments {
                    convert(module, ty)
                } else {
                    Op::UnpackValue(ty.clone())
                },
            ]);
        }
        body.push(if constructor {
            Op::Construct(target(f))
        } else if f.instance {
            Op::CallVirtual(target(f))
        } else {
            Op::Call(target(f))
        });
        if constructor {
            body.push(if d.is_reference_type {
                Op::CastClass(object())
            } else {
                Op::BoxValue(owner.clone())
            });
        } else if boxed_arguments {
            if f.returns == Type::Void {
                if !f.no_result {
                    body.push(Op::Pop);
                }
                body.extend([
                    Op::LocalAddress(0),
                    Op::InitializeObject(object()),
                    Op::Load(0),
                ]);
            } else if module.is_object_reference_type(&f.returns) {
                body.push(Op::CastClass(object()));
            } else {
                body.push(Op::BoxValue(f.returns.clone()));
            }
        } else {
            if f.no_result {
                body.push(Op::Void);
            }
            body.push(Op::PackValue(f.returns.clone()));
        }
    }
    body.push(Op::Return);
    Ok(Plan { body })
}
pub(crate) fn adapter(
    module: &Module,
    service: &Function,
    args: &[Value],
    kind: u8,
    check: bool,
) -> Result<Function, Fault> {
    let plan = match plan(module, args, kind, check) {
        Ok(plan) => plan,
        Err(e) if check => Plan {
            body: vec![Op::Int(e as i32), Op::Return],
        },
        Err(e) => {
            return Err(Fault::new(format!(
                "reflection member execution rejected: {e:?}"
            )));
        }
    };
    let mut f = service.clone();
    f.impl_flags = 0;
    f.locals = if kind == 6 { vec![object()] } else { vec![] };
    f.body = plan.body;
    Ok(f)
}
pub(crate) fn assignable(module: &Module, args: &[Value]) -> bool {
    let Ok(source) = crate::reflection_execution::bound_type(module, &args[0]) else {
        return false;
    };
    let Ok(target) = crate::reflection_execution::bound_type(module, &args[1]) else {
        return false;
    };
    crate::type_relationships::assignable(module, &source, &target).unwrap_or(false)
}
