//! Structural compositions. Value union alternatives use explicit boxing in the interpreter.
//! Intersections remain nominal reference views; direct managed parameter slots are supported.
use crate::{
    Fault, Module,
    metadata::{Representation, Type},
};

fn scalar_union_alternative(ty: &Type) -> bool {
    ty.is_primitive()
        && !matches!(
            ty,
            Type::Void | Type::Value | Type::RuntimeTypeHandle | Type::String
        )
}

pub(crate) fn is_compound(ty: &Type) -> bool {
    matches!(ty, Type::Union(_) | Type::Intersection(_))
}

pub(crate) fn contains(ty: &Type) -> bool {
    match ty {
        Type::Union(_) | Type::Intersection(_) => true,
        Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } => {
            arguments.iter().any(contains)
        }
        Type::Function(f) => f.parameters.iter().any(contains) || contains(&f.returns),
        Type::ByRef(t)
        | Type::ReadOnlyByRef(t)
        | Type::Ptr(t)
        | Type::Array(t)
        | Type::ArrayRef(t)
        | Type::InterfaceRef(t) => contains(t),
        _ => false,
    }
}

// Called before flattening so malformed/oversized source cannot normalize away.
pub(crate) fn check_shape(ty: &Type) -> Result<(), Fault> {
    // Generic argument syntax is distinct from a composition operand: value arguments
    // and scoped parameters are allowed inside nominal constructions. Compound
    // operands retain their own rules; bare parameter operands stay unsupported.
    fn argument(ty: &Type, depth: usize, nodes: &mut usize) -> Result<(), Fault> {
        if depth > 32 || *nodes == 0 {
            return Err(Fault::new("compound signature resource limit"));
        }
        *nodes -= 1;
        match ty {
            Type::Union(_) | Type::Intersection(_) => visit(ty, depth, nodes),
            Type::Named(_) | Type::TypeParameter(_) | Type::MethodTypeParameter(_) => Ok(()),
            _ if scalar_union_alternative(ty) => Ok(()),
            Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } => {
                if arguments.len() > 256 {
                    return Err(Fault::new("too many compound generic arguments"));
                }
                for arg in arguments {
                    argument(arg, depth + 1, nodes)?;
                }
                Ok(())
            }
            Type::Function(shape) => {
                shape.validate()?;
                for parameter in &shape.parameters {
                    argument(parameter, depth + 1, nodes)?;
                }
                if !shape.no_result {
                    argument(&shape.returns, depth + 1, nodes)?;
                }
                Ok(())
            }
            Type::ArrayRef(element) => argument(element, depth + 1, nodes),
            _ if ty.is_primitive() => Ok(()),
            _ => Err(Fault::new(format!(
                "unsupported composition generic argument: {ty:?}"
            ))),
        }
    }
    fn visit(ty: &Type, depth: usize, nodes: &mut usize) -> Result<(), Fault> {
        if depth > 32 || *nodes == 0 {
            return Err(Fault::new("compound signature resource limit"));
        }
        *nodes -= 1;
        match ty {
            Type::Union(parts) | Type::Intersection(parts) => {
                if !(2..=256).contains(&parts.len()) {
                    return Err(Fault::new("compound signature requires 2 to 256 operands"));
                }
                for part in parts {
                    visit(part, depth + 1, nodes)?;
                }
                Ok(())
            }
            Type::Function(_) => argument(ty, depth + 1, nodes),
            Type::Named(_) | Type::String => Ok(()),
            _ if scalar_union_alternative(ty) => Ok(()),
            Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. } => {
                if arguments.len() > 256 {
                    return Err(Fault::new("too many compound generic arguments"));
                }
                for arg in arguments {
                    argument(arg, depth + 1, nodes)?;
                }
                Ok(())
            }
            _ => Err(Fault::new(
                "compound constituents must be nominal, function or supported scalar types",
            )),
        }
    }
    visit(ty, 0, &mut 4096)
}

pub(crate) fn normalized(union: bool, parts: Vec<Type>) -> Type {
    let mut flat = Vec::new();
    for part in parts {
        match part {
            Type::Union(parts) if union => flat.extend(parts),
            Type::Intersection(parts) if !union => flat.extend(parts),
            other => flat.push(other),
        }
    }
    flat.sort_by_cached_key(|t| serde_json::to_string(t).expect("type serializes"));
    flat.dedup();
    if flat.len() == 1 {
        return flat.pop().unwrap();
    }
    if union {
        Type::Union(flat)
    } else {
        Type::Intersection(flat)
    }
}

pub(crate) fn resolved(module: &Module, ty: &Type) -> bool {
    match ty {
        Type::Union(parts) | Type::Intersection(parts) => parts.iter().all(|t| resolved(module, t)),
        Type::Named(_) | Type::Constructed { .. } => module.type_definition(ty).is_some(),
        Type::Function(shape) => {
            fn signature_resolved(module: &Module, ty: &Type) -> bool {
                match ty {
                    Type::ByRef(t) | Type::ReadOnlyByRef(t) | Type::ArrayRef(t) => {
                        signature_resolved(module, t)
                    }
                    Type::TypeParameter(_) | Type::MethodTypeParameter(_) => true,
                    _ => ty.is_primitive() || resolved(module, ty),
                }
            }
            shape
                .parameters
                .iter()
                .chain(std::iter::once(&shape.returns))
                .all(|ty| signature_resolved(module, ty))
        }
        _ => scalar_union_alternative(ty),
    }
}

pub(crate) fn validate(module: &Module, ty: &Type) -> Result<(), Fault> {
    validate_in_context(module, ty, 0.into())
}

pub(crate) fn validate_in_context(
    module: &Module,
    ty: &Type,
    context: crate::vm::SignatureContext,
) -> Result<(), Fault> {
    check_shape(ty)?;
    fn visit(
        module: &Module,
        ty: &Type,
        intersection_bound: bool,
        context: crate::vm::SignatureContext,
    ) -> Result<(), Fault> {
        match ty {
            Type::Union(parts) | Type::Intersection(parts) => {
                for part in parts {
                    visit(
                        module,
                        part,
                        intersection_bound || matches!(ty, Type::Intersection(_)),
                        context,
                    )?;
                }
                Ok(())
            }
            Type::String if !intersection_bound => Ok(()),
            _ if !intersection_bound && scalar_union_alternative(ty) => Ok(()),
            Type::Function(_) if !intersection_bound => {
                crate::vm::check_type_context(ty, module, context, 0)
            }
            Type::Named(_) | Type::Constructed { .. } => {
                crate::vm::check_type_context(ty, module, context, 0)?;
                let def = module
                    .type_definition(ty)
                    .ok_or_else(|| Fault::new("unknown compound constituent"))?;
                if intersection_bound && def.is_sealed {
                    return Err(Fault::new(
                        "intersection bounds must be interfaces or reference classes that permit subclassing",
                    ));
                }
                if def.representation == Representation::Interface
                    || (def.representation == Representation::Record
                        && (def.is_reference_type || !intersection_bound))
                {
                    Ok(())
                } else {
                    Err(Fault::new(
                        "compound constituents must be records or interfaces; intersections require references",
                    ))
                }
            }
            _ => Err(Fault::new("unresolved compound constituent")),
        }
    }
    visit(module, ty, false, context)
}

pub(crate) fn assignable(module: &Module, source: &Type, target: &Type) -> bool {
    if source == target {
        return true;
    }
    match (source, target) {
        (Type::Union(parts), _) => parts.iter().all(|p| assignable(module, p, target)),
        (_, Type::Intersection(parts)) => parts.iter().all(|p| assignable(module, source, p)),
        (_, Type::Union(parts)) => parts.iter().any(|p| assignable(module, source, p)),
        (Type::Intersection(parts), _) => parts.iter().any(|p| assignable(module, p, target)),
        _ => module.reference_assignable(source, target),
    }
}

pub(crate) fn matches_object(module: &Module, concrete: &Type, target: &Type) -> bool {
    if let Type::Union(parts) = target {
        return parts
            .iter()
            .any(|part| concrete == part || matches_object(module, concrete, part));
    }
    (matches!(concrete, Type::Function(_) | Type::String)
        || module
            .type_definition(concrete)
            .is_some_and(|d| d.is_reference_type && d.representation == Representation::Record))
        && assignable(module, concrete, target)
}

// Deliberately narrow interpreter surface. Inspect before execution, including dead
// instructions, so compiler omission is never the only enforcement boundary.
pub(crate) fn validate_surface(module: &Module) -> Result<(), Fault> {
    use crate::metadata::Instruction as Op;
    for def in &module.types {
        if def.static_fields.iter().any(|f| contains(&f.ty))
            || def.base.iter().chain(&def.implements).any(contains)
        {
            return Err(Fault::new(
                "compound static fields and inheritance are not supported",
            ));
        }
        for field in &def.fields {
            if contains(&field.ty) {
                if matches!(&field.ty, Type::ByRef(_) | Type::ReadOnlyByRef(_)) {
                    return Err(Fault::new(
                        "compound managed-reference fields are not supported",
                    ));
                }
                if def.representation != Representation::Record {
                    return Err(Fault::new("compound fields require record storage"));
                }
                crate::vm::check_type_context(&field.ty, module, def.generic_parameters.len(), 0)?;
            }
        }
    }
    // Inspect closed bodies as well as source definitions: substituting T can
    // introduce compound addresses or unsupported instructions in an ordinary method.
    let mut pending: std::collections::VecDeque<_> = module
        .functions
        .iter()
        .map(|function| (std::borrow::Cow::Borrowed(function), None))
        .collect();
    // This worklist covers every function in the linked module. Allow larger
    // libraries more distinct closed calls while bounding generic expansion.
    let max_closed_calls = module.functions.len().clamp(256, 4096);
    let mut visited = std::collections::HashSet::new();
    while let Some((function, inherited_context)) = pending.pop_front() {
        let mut has_compound = false;
        // Bounds constrain instantiation; they do not introduce compound storage
        // into an otherwise ordinary generic method body.
        function.visit_executable_type_uses(|ty, _| {
            has_compound |= contains(ty);
            Ok(())
        })?;
        if !has_compound {
            continue;
        }
        if function.owner.as_ref().is_some_and(|owner| {
            inherited_context.is_none()
                && !module
                    .type_definition(owner)
                    .is_some_and(|def| def.representation == Representation::Record)
        }) || function.is_internal_call()
            || function.pinvoke.is_some()
        {
            return Err(Fault::new(
                "compound signatures require managed free functions or record methods",
            ));
        }
        let context = inherited_context.unwrap_or(crate::vm::SignatureContext {
            types: function
                .owner
                .as_ref()
                .and_then(|owner| module.type_definition(owner))
                .map_or(0, |owner| owner.generic_parameters.len()),
            methods: function.generic_parameters.len(),
            allow_self: false,
        });
        let check = |ty: &Type| {
            crate::vm::check_type_context(ty, module, context, 0).map_err(|error| {
                Fault::new(format!(
                    "{} in structural body {} checking {ty:?}",
                    error, function.name
                ))
            })
        };
        if inherited_context.is_some() {
            // The closed body has already been substituted. Check its bounds as
            // well as its executable operands in the caller's generic context.
            function.visit_type_uses(|ty, _| check(ty))?;
        }
        for (index, op) in function.body.iter().enumerate() {
            match op {
                Op::LoadTypeToken(ty) if contains(ty) => {
                    check(ty)?;
                }
                Op::LocalAddress(i) if function.locals.get(*i).is_some_and(contains) => {
                    if function
                        .locals
                        .get(*i)
                        .is_some_and(|ty| is_compound(ty) || matches!(ty, Type::Constructed { .. }))
                    {
                        continue;
                    }
                    // Admit the compiler's immediate local-default idiom only.
                    // No instruction can retain or forward this transient address.
                    if !matches!(function.body.get(index + 1), Some(Op::InitializeObject(ty))
                        if function.locals.get(*i) == Some(ty))
                    {
                        return Err(Fault::new(
                            "compound local addresses require immediate initialization",
                        ));
                    }
                }
                Op::ArgumentAddress(i) if function.parameters.get(*i).is_some_and(contains) => {
                    return Err(Fault::new("compound argument addresses are not supported"));
                }
                Op::InitializeObject(ty) if contains(ty) => {
                    if !matches!(index.checked_sub(1).and_then(|i| function.body.get(i)),
                        Some(Op::LocalAddress(local)) if function.locals.get(*local) == Some(ty))
                    {
                        return Err(Fault::new(
                            "compound initialization requires an immediate local address",
                        ));
                    }
                    check(ty)?;
                    crate::initialization::default_value(module, ty)?;
                }
                Op::LoadObject(ty) | Op::StoreObject(ty)
                    if is_compound(ty) || matches!(ty, Type::Constructed { .. }) =>
                {
                    check(ty)?;
                }
                Op::PackValue(ty) | Op::IsValue(ty) | Op::UnpackValue(ty) => {
                    check(ty)?;
                }
                Op::CastClass(_) | Op::IsInstance(_) => (),
                Op::BoxValue(ty) | Op::UnboxAny(ty) if matches!(ty, Type::Union(_)) => {
                    // The interpreter carries a union through its checked payload
                    // handle. Extraction from nominal generic carriers checks
                    // membership before restoring the union view.
                    check(ty)?;
                }
                Op::NewArray(ty)
                | Op::ReserveArray(ty)
                | Op::ArrayElement(ty)
                | Op::StoreArrayElement(ty)
                    if contains(ty) =>
                {
                    // Reference vectors reuse checked element storage and exact
                    // element identity. Element addresses/value arrays stay gated.
                    check(&Type::ArrayRef(Box::new(ty.clone())))?;
                }
                Op::BindFunction {
                    function_type,
                    target,
                } if contains(function_type)
                    || target.owner.as_ref().is_some_and(contains)
                    || target
                        .generic_arguments
                        .iter()
                        .chain(&target.parameters)
                        .any(contains) =>
                {
                    check(function_type)?;
                    if visited.insert(target.clone()) {
                        if visited.len() > max_closed_calls {
                            return Err(Fault::new("composition callback graph exceeds limit"));
                        }
                        let body = crate::vm::resolve(module, target)?;
                        pending.push_back((std::borrow::Cow::Owned(body), Some(context)));
                    }
                }
                Op::Call(target) | Op::CallVirtual(target)
                    if matches!(&target.owner, Some(Type::Function(_))) =>
                {
                    check(target.owner.as_ref().unwrap())?;
                }
                Op::New(ty) if matches!(ty, Type::Constructed { .. }) && contains(ty) => {
                    check(ty)?;
                }
                Op::Construct(target) | Op::Call(target) | Op::CallVirtual(target)
                    if target.owner.is_some()
                        && (target.owner.as_ref().is_some_and(contains)
                            || target.generic_arguments.iter().any(contains)
                            || target.parameters.iter().any(contains)) =>
                {
                    let owner = target.owner.as_ref().unwrap();
                    check(owner)?;
                    if module.type_definition(owner).is_some_and(|definition| {
                        definition.representation == Representation::Interface
                    }) {
                        return Err(Fault::new(
                            "composition argument interface dispatch is not supported",
                        ));
                    }
                    if visited.insert(target.clone()) {
                        if visited.len() > max_closed_calls {
                            return Err(Fault::new("composition wrapper call graph exceeds limit"));
                        }
                        let body = if matches!(op, Op::Construct(_)) {
                            crate::vm::resolve_constructor(module, target)?
                        } else {
                            crate::vm::resolve(module, target)?
                        };
                        if body.is_virtual
                            || body.is_override
                            || body.is_abstract
                            || body.is_internal_call()
                            || body.pinvoke.is_some()
                        {
                            return Err(Fault::new(
                                "composition wrapper calls require nonvirtual managed bodies",
                            ));
                        }
                        pending.push_back((std::borrow::Cow::Owned(body), Some(context)));
                    }
                }
                Op::Call(target) if target.owner.is_none() => {
                    if !target.generic_arguments.is_empty() && visited.insert(target.clone()) {
                        if visited.len() > max_closed_calls {
                            return Err(Fault::new("composition call graph exceeds limit"));
                        }
                        pending.push_back((
                            std::borrow::Cow::Owned(crate::vm::resolve(module, target)?),
                            Some(context),
                        ));
                    }
                }
                _ => {
                    function.visit_contextual_instruction_types(op, |ty, _| {
                        if contains(ty) {
                            return Err(Fault::new(format!(
                                "compound instruction operand is not supported in {}: {op:?}",
                                function.name,
                            )));
                        }
                        Ok(())
                    })?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod surface_scan_tests {
    use super::*;
    use crate::metadata::Instruction;

    #[test]
    fn inherited_context_checks_substituted_bounds_before_instruction_operands() {
        let mut module = crate::assemble(
            r#"
.module Context
.interface A
.end
.interface B
.end
.interface View<T>
.end
.function Checked<T,U,V>() -> Int32
.constraint T View<!!1>
.local union<A,B> value
ldtoken V
pop
ldc.i4 1
ret
.end
.function Caller<X>() -> Int32
.local union<A,B> value
call Checked<X,X,X>()
ret
.end
"#,
        )
        .unwrap();
        validate_surface(&module).unwrap();

        // Both references are legal in Checked's definition. Closing them over
        // Caller<X> must validate the substituted indices against Caller's arity.
        let set_argument = |module: &mut Module, argument: usize, index| {
            let caller = module
                .functions
                .iter_mut()
                .find(|f| f.name == "Caller")
                .unwrap();
            let Instruction::Call(target) = &mut caller.body[0] else {
                panic!("expected call")
            };
            target.generic_arguments[argument] = Type::MethodTypeParameter(index);
        };
        set_argument(&mut module, 1, 1);
        set_argument(&mut module, 2, 2);
        let prefix = "Fault: method type parameter outside declaring context [code=RuntimeError] in structural body Checked checking";
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            format!(
                "{prefix} Constructed {{ definition: \"View\", arguments: [MethodTypeParameter(1)] }}"
            )
        );
        set_argument(&mut module, 1, 0);
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            format!("{prefix} MethodTypeParameter(2)")
        );

        // Resolution must still reject an invalid index in the callee itself
        // before the inherited-context check sees the closed method.
        let checked = module
            .functions
            .iter_mut()
            .find(|f| f.name == "Checked")
            .unwrap();
        checked.body[0] = Instruction::LoadTypeToken(Type::MethodTypeParameter(9));
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            "method parameter index outside arguments"
        );
    }

    #[test]
    fn instruction_fallback_checks_dependent_and_boxed_types_at_the_current_instruction() {
        let mut module = crate::assemble(
            ".module Shapes\n.interface A\n.end\n.interface B\n.end\n.function F(union<A,B> value) -> Int32\nldc.i4 0\nret\n.end",
        )
        .unwrap();
        let method = &mut module.functions[0];
        let compound = method.parameters[0].clone();
        method.body = vec![
            Instruction::Int(0),
            Instruction::SizeOf(compound.clone()),
            Instruction::Return,
        ];
        let shape = crate::metadata::FunctionType {
            parameters: vec![],
            returns: compound.clone(),
            no_result: false,
            out_parameters: vec![],
            out_when_true: vec![],
        };
        module.functions[0].function_type = Some(Type::Function(Box::new(shape)));
        let first = "compound instruction operand is not supported in F: Int(0)";
        assert_eq!(validate_surface(&module).unwrap_err().message, first);

        if let Some(Type::Function(shape)) = &mut module.functions[0].function_type {
            shape.no_result = true;
        }
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            "no-result Function must return Void"
        );

        module.functions[0].function_type = None;
        module.functions[0].boxed_arguments = Some(compound);
        assert_eq!(validate_surface(&module).unwrap_err().message, first);

        module.functions[0].boxed_arguments = None;
        let op = &module.functions[0].body[1];
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            format!("compound instruction operand is not supported in F: {op:?}")
        );
    }

    #[test]
    fn malformed_shape_after_a_compound_operand_precedes_the_body_error() {
        let mut module = crate::assemble(
            ".module Shapes\n.interface A\n.end\n.interface B\n.end\n.function F(union<A,B> value) -> Int32\nldc.i4 0\nret\n.end",
        )
        .unwrap();
        let row = module.functions.iter().position(|f| f.name == "F").unwrap();
        module.functions[row]
            .body
            .insert(0, Instruction::ArgumentAddress(0));
        module.functions[row].function_type = Some(Type::Boolean);
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            "method function type must be a function or function-constrained parameter"
        );

        module.functions[row].function_type = None;
        assert_eq!(
            validate_surface(&module).unwrap_err().message,
            "compound argument addresses are not supported"
        );
    }
}
