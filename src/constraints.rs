//! Generic contracts are checked again after concrete substitution, including IL calls.
use crate::{
    Fault,
    metadata::{ConstraintKind, GenericConstraint, Type},
};

pub(crate) fn parse(text: &str, names: &[Option<String>]) -> Result<Vec<GenericConstraint>, Fault> {
    let mut words = text.split_whitespace();
    let parameter = words
        .next()
        .ok_or_else(|| Fault::new("constraint requires a parameter"))?;
    let parameter = names
        .iter()
        .position(|name| name.as_deref() == Some(parameter))
        .or_else(|| {
            parameter
                .parse::<usize>()
                .ok()
                .filter(|index| *index < names.len())
        })
        .ok_or_else(|| Fault::new("unknown constraint parameter"))? as u16;
    let constraints = words
        .map(|word| {
            let kind = match word {
                "notvoid" => ConstraintKind::NotVoid,
                "notreference" => ConstraintKind::NotReference,
                "reference" => ConstraintKind::ReferenceType,
                "value" => ConstraintKind::ValueType,
                "new" => ConstraintKind::DefaultConstructor,
                "func" => ConstraintKind::FunctionType,
                _ => ConstraintKind::TypeBound(crate::assembler::parse_type(word)?),
            };
            Ok(GenericConstraint { parameter, kind })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if constraints.is_empty() {
        return Err(Fault::new("constraint requires a restriction"));
    }
    Ok(constraints)
}

pub(crate) fn validate(constraints: &[GenericConstraint], arity: usize) -> Result<(), Fault> {
    for (index, constraint) in constraints.iter().enumerate() {
        if constraint.parameter as usize >= arity {
            return Err(Fault::new(
                "generic constraint parameter outside declaring context",
            ));
        }
        if constraints.iter().any(|other| {
            other.parameter == constraint.parameter
                && matches!(
                    (&constraint.kind, &other.kind),
                    (ConstraintKind::ReferenceType, ConstraintKind::ValueType)
                        | (ConstraintKind::ValueType, ConstraintKind::ReferenceType)
                )
        }) {
            return Err(Fault::new("conflicting reference/value constraints"));
        }
        if constraint.kind == ConstraintKind::FunctionType
            && constraints.iter().any(|other| {
                other.parameter == constraint.parameter
                    && other.kind != ConstraintKind::FunctionType
            })
        {
            return Err(Fault::new(
                "function-kind constraint cannot be combined with other constraints",
            ));
        }
        if constraints[..index].contains(constraint) {
            return Err(Fault::new("duplicate generic constraint"));
        }
    }
    Ok(())
}

pub(crate) fn map_types(
    constraints: &mut [GenericConstraint],
    mut map: impl FnMut(&Type) -> Result<Type, Fault>,
) -> Result<(), Fault> {
    for constraint in constraints {
        if let ConstraintKind::TypeBound(bound) = &mut constraint.kind {
            *bound = map(bound)?;
        }
    }
    Ok(())
}

pub(crate) fn bounds(constraints: &[GenericConstraint]) -> impl Iterator<Item = &Type> {
    constraints.iter().filter_map(|c| match &c.kind {
        ConstraintKind::TypeBound(bound) => Some(bound),
        _ => None,
    })
}

pub(crate) fn symbolic(ty: &Type) -> bool {
    match ty {
        Type::FunctionReturn(operand) => symbolic(operand),
        Type::Function(shape) => shape.parameters.iter().any(symbolic) || symbolic(&shape.returns),
        Type::TypeParameter(_) | Type::MethodTypeParameter(_) | Type::SelfType => true,
        Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } => {
            arguments.iter().any(symbolic)
        }
        Type::Tuple(parts) => parts.iter().any(symbolic),
        Type::Union(parts) | Type::Intersection(parts) => parts.iter().any(symbolic),
        Type::ByRef(t)
        | Type::ReadOnlyByRef(t)
        | Type::InterfaceRef(t)
        | Type::Array(t)
        | Type::ArrayRef(t)
        | Type::Ptr(t) => symbolic(t),
        _ => false,
    }
}

pub(crate) fn validate_bounds(
    module: &crate::Module,
    constraints: &[GenericConstraint],
) -> Result<(), Fault> {
    let mut bases = std::collections::HashSet::new();
    for constraint in constraints {
        if let ConstraintKind::TypeBound(bound) = &constraint.kind {
            if crate::compositions::is_compound(bound) {
                crate::compositions::validate(module, bound)?;
                continue;
            }
            let definition = module
                .type_definition(bound)
                .filter(|_| matches!(bound, Type::Named(_) | Type::Constructed { .. }))
                .ok_or_else(|| {
                    Fault::new("generic bound requires a nominal record or interface")
                })?;
            match definition.representation {
                crate::metadata::Representation::Interface => (),
                crate::metadata::Representation::Record => {
                    if !bases.insert(constraint.parameter) {
                        return Err(Fault::new(
                            "generic parameter permits at most one base bound",
                        ));
                    }
                }
                _ => {
                    return Err(Fault::new(
                        "generic bound requires a nominal record or interface",
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn value_type(module: &crate::Module, ty: &Type) -> bool {
    ty.is_primitive() && !matches!(ty, Type::Void | Type::String)
        || module.type_definition(ty).is_some_and(|definition| {
            !definition.is_reference_type
                && definition.representation == crate::metadata::Representation::Record
        })
}

pub(crate) fn check(
    module: &crate::Module,
    constraints: &[GenericConstraint],
    arguments: &[Type],
) -> Result<(), Fault> {
    for constraint in constraints {
        let argument = arguments
            .get(constraint.parameter as usize)
            .ok_or_else(|| Fault::new("generic constraint argument missing"))?;
        let violates = match &constraint.kind {
            ConstraintKind::FunctionType => {
                if matches!(
                    argument,
                    Type::TypeParameter(_) | Type::MethodTypeParameter(_)
                ) {
                    continue;
                }
                !matches!(argument, Type::Function(_))
            }
            ConstraintKind::NotVoid => matches!(argument, Type::Void),
            ConstraintKind::NotReference => {
                module.is_reference_type(argument)
                    || matches!(
                        argument,
                        Type::ByRef(_) | Type::ReadOnlyByRef(_) | Type::InterfaceRef(_)
                    )
            }
            ConstraintKind::ReferenceType
            | ConstraintKind::ValueType
            | ConstraintKind::DefaultConstructor => {
                if symbolic(argument) {
                    continue;
                }
                if matches!(
                    argument,
                    Type::Named(_) | Type::Constructed { .. } | Type::Scoped { .. }
                ) && module.type_definition(argument).is_none()
                {
                    continue;
                }
                match constraint.kind {
                    ConstraintKind::ReferenceType => !module.is_object_reference_type(argument),
                    ConstraintKind::ValueType => !value_type(module, argument),
                    _ => {
                        !value_type(module, argument)
                            && !module.type_definition(argument).is_some_and(|definition| {
                                definition.is_reference_type
                                    && !definition.is_abstract
                                    && definition.representation
                                        == crate::metadata::Representation::Record
                                    && module.functions.iter().any(|function| {
                                        function.owner.as_ref() == Some(&definition.open_type())
                                            && function.name.ends_with("..ctor")
                                            && function.instance
                                            && function.no_result
                                            && function.parameters.is_empty()
                                            && function.generic_parameters.is_empty()
                                            && function.visibility
                                                == crate::metadata::Visibility::Public
                                    })
                            })
                    }
                }
            }
            ConstraintKind::TypeBound(bound) => {
                // Independent of addressing mode. A bound never performs a conversion.
                let concrete = match argument {
                    Type::ByRef(t) | Type::ReadOnlyByRef(t) | Type::InterfaceRef(t) => t.as_ref(),
                    _ => argument,
                };
                if symbolic(concrete) || symbolic(bound) {
                    continue;
                }
                if crate::compositions::is_compound(bound)
                    || crate::compositions::is_compound(concrete)
                {
                    if !satisfies_composition_bound(module, concrete, bound) {
                        return Err(Fault::new(format!(
                            "generic argument {argument:?} violates {bound:?} constraint on parameter {}",
                            constraint.parameter
                        )));
                    }
                    continue;
                }
                // Partial frontend probes cannot decide application-type conformance.
                // Complete linking validates all referenced types and repeats these checks.
                let Some(definition) = module.type_definition(bound) else {
                    continue;
                };
                if module.type_definition(concrete).is_none()
                    && matches!(
                        concrete,
                        Type::Named(_) | Type::Constructed { .. } | Type::Scoped { .. }
                    )
                {
                    continue;
                }
                if definition.representation == crate::metadata::Representation::Interface {
                    !crate::interfaces::closure(module, concrete)
                        .is_ok_and(|types| types.contains(bound))
                        || !crate::interfaces::satisfies_self_bound(module, concrete, bound)
                            .unwrap_or(false)
                } else {
                    crate::inheritance::require_base(module, concrete, bound).is_err()
                }
            }
        };
        if violates {
            return Err(Fault::new(format!(
                "generic argument {argument:?} violates {:?} constraint on parameter {}",
                constraint.kind, constraint.parameter
            )));
        }
    }
    Ok(())
}

// Constraint membership never performs a value conversion. Preserve each union
// alternative and each intersection requirement, including nominal Self contracts.
fn satisfies_composition_bound(module: &crate::Module, argument: &Type, bound: &Type) -> bool {
    if argument == bound && argument.is_primitive() {
        return true;
    }
    match (argument, bound) {
        (Type::Union(parts), _) => parts
            .iter()
            .all(|part| satisfies_composition_bound(module, part, bound)),
        (_, Type::Intersection(parts)) => parts
            .iter()
            .all(|part| satisfies_composition_bound(module, argument, part)),
        (_, Type::Union(parts)) => parts
            .iter()
            .any(|part| satisfies_composition_bound(module, argument, part)),
        (Type::Intersection(parts), _) => parts
            .iter()
            .any(|part| satisfies_composition_bound(module, part, bound)),
        _ => module.type_definition(bound).is_some_and(|definition| {
            if definition.representation == crate::metadata::Representation::Interface {
                crate::interfaces::closure(module, argument)
                    .is_ok_and(|types| types.contains(bound))
                    && crate::interfaces::satisfies_self_bound(module, argument, bound)
                        .unwrap_or(false)
            } else {
                crate::inheritance::require_base(module, argument, bound).is_ok()
            }
        }),
    }
}

pub(crate) fn check_type_arguments(
    module: &crate::Module,
    constraints: &[GenericConstraint],
    arguments: &[Type],
) -> Result<(), Fault> {
    let mut constraints = constraints.to_vec();
    map_types(&mut constraints, |ty| {
        ty.substitute_type_parameters(arguments)
    })?;
    check(module, &constraints, arguments)
}

pub(crate) fn emit(constraints: &[GenericConstraint], names: &[String]) -> Result<String, Fault> {
    constraints
        .iter()
        .map(|constraint| {
            Ok(format!(
                ".constraint {} {}\n",
                names[constraint.parameter as usize],
                match &constraint.kind {
                    ConstraintKind::NotVoid => "notvoid".to_string(),
                    ConstraintKind::NotReference => "notreference".to_string(),
                    ConstraintKind::ReferenceType => "reference".to_string(),
                    ConstraintKind::ValueType => "value".to_string(),
                    ConstraintKind::DefaultConstructor => "new".to_string(),
                    ConstraintKind::FunctionType => "func".to_string(),
                    ConstraintKind::TypeBound(bound) =>
                        crate::type_identity::signature_name(bound)?,
                }
            ))
        })
        .collect()
}

// Frontend library probes and field introspection may use partial module contexts.
// Check available contracts here; linking/verification checks complete type existence.
pub(crate) fn check_known_type(
    module: &crate::Module,
    ty: &Type,
    depth: usize,
) -> Result<(), Fault> {
    check_known_type_seen(module, ty, depth, &mut std::collections::HashSet::new())
}

fn check_known_type_seen(
    module: &crate::Module,
    ty: &Type,
    depth: usize,
    seen: &mut std::collections::HashSet<Type>,
) -> Result<(), Fault> {
    if !seen.insert(ty.clone()) {
        return Ok(());
    }
    if depth > 32 {
        return Err(Fault::new("type nesting exceeds 32"));
    }
    match ty {
        Type::Tuple(parts) => {
            for part in parts {
                check_known_type_seen(module, part, depth + 1, seen)?;
            }
        }
        Type::Function(shape) => {
            for part in shape
                .parameters
                .iter()
                .chain(std::iter::once(&shape.returns))
            {
                check_known_type_seen(module, part, depth + 1, seen)?;
            }
        }
        Type::Constructed { arguments, .. } => {
            if let Some(definition) = module.type_definition(ty) {
                check_type_arguments(module, &definition.generic_constraints, arguments)?;
                for inherited in definition.base.iter().chain(&definition.implements) {
                    check_known_type_seen(
                        module,
                        &inherited.substitute_type_parameters(arguments)?,
                        depth + 1,
                        seen,
                    )?;
                }
            }
            for argument in arguments {
                check_known_type_seen(module, argument, depth + 1, seen)?;
            }
        }
        Type::FunctionReturn(ty)
        | Type::ByRef(ty)
        | Type::ReadOnlyByRef(ty)
        | Type::InterfaceRef(ty)
        | Type::Array(ty)
        | Type::ArrayRef(ty)
        | Type::Ptr(ty) => check_known_type_seen(module, ty, depth + 1, seen)?,
        _ => (),
    }
    Ok(())
}

// The verifier may use a declared bound to authorize a view of an open parameter.
// Execution still substitutes T and checks the concrete receiver at the view opcode.
pub(crate) fn permits_view(
    module: &crate::Module,
    function: &crate::metadata::Function,
    source: &Type,
    target: &Type,
    interface: bool,
) -> bool {
    let (index, constraints) = match source {
        Type::MethodTypeParameter(index) => (*index, &function.generic_constraints),
        Type::TypeParameter(index) => {
            let Some(owner) = function
                .owner
                .as_ref()
                .and_then(|ty| module.type_definition(ty))
            else {
                return false;
            };
            (*index, &owner.generic_constraints)
        }
        _ => return false,
    };
    constraints.iter().any(|constraint| {
        if constraint.parameter != index {
            return false;
        }
        let ConstraintKind::TypeBound(bound) = &constraint.kind else {
            return false;
        };
        fn guarantees(
            module: &crate::Module,
            bound: &Type,
            source: &Type,
            target: &Type,
            interface: bool,
        ) -> bool {
            match bound {
                Type::Union(parts) => {
                    !parts.is_empty()
                        && parts
                            .iter()
                            .all(|part| guarantees(module, part, source, target, interface))
                }
                Type::Intersection(parts) => parts
                    .iter()
                    .any(|part| guarantees(module, part, source, target, interface)),
                _ if interface => crate::interfaces::closure(module, bound).is_ok_and(|types| {
                    types
                        .iter()
                        .any(|ty| ty.substitute_self(source).is_ok_and(|ty| &ty == target))
                }),
                _ => crate::inheritance::require_base(module, bound, target).is_ok(),
            }
        }
        guarantees(module, bound, source, target, interface)
    })
}

/// Validate result-projection operands against their declaration's generic proof.
pub(crate) fn validate_function_returns(
    ty: &Type,
    types: &[GenericConstraint],
    methods: &[GenericConstraint],
) -> Result<(), Fault> {
    validate_function_returns_at_depth(ty, types, methods, 0)
}

fn validate_function_returns_at_depth(
    ty: &Type,
    types: &[GenericConstraint],
    methods: &[GenericConstraint],
    depth: usize,
) -> Result<(), Fault> {
    if depth > 32 {
        return Err(Fault::new("return-type projection nesting exceeds limit"));
    }
    let nested = |ty| validate_function_returns_at_depth(ty, types, methods, depth + 1);
    match ty {
        Type::FunctionReturn(operand) => {
            let proof = match operand.as_ref() {
                Type::Function(_) => true,
                Type::TypeParameter(index) => types
                    .iter()
                    .any(|c| c.parameter == *index && c.kind == ConstraintKind::FunctionType),
                Type::MethodTypeParameter(index) => methods
                    .iter()
                    .any(|c| c.parameter == *index && c.kind == ConstraintKind::FunctionType),
                _ => false,
            };
            if !proof {
                return Err(Fault::new(
                    "return-type projection requires a function-constrained operand",
                ));
            }
            nested(operand)?;
        }
        Type::Function(shape) => {
            for part in shape.parameters.iter().chain([&shape.returns]) {
                nested(part)?;
            }
        }
        Type::Constructed { arguments, .. }
        | Type::Scoped { arguments, .. }
        | Type::Union(arguments)
        | Type::Intersection(arguments) => {
            for argument in arguments {
                nested(argument)?;
            }
        }
        Type::Tuple(parts) => {
            for part in parts {
                nested(part)?;
            }
        }
        Type::ByRef(t)
        | Type::ReadOnlyByRef(t)
        | Type::Array(t)
        | Type::ArrayRef(t)
        | Type::Ptr(t)
        | Type::InterfaceRef(t) => nested(t)?,
        _ => {}
    }
    Ok(())
}
