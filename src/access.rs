//! Member access checks on resolved identities, not source names or call operands.
use crate::{
    Fault, Module,
    metadata::{Function, Type, TypeDefId, Visibility},
};

pub(crate) fn check_call(
    module: &Module,
    caller: Option<&Function>,
    callee: &Function,
) -> Result<(), Fault> {
    if crate::type_initialization::is_initializer(callee) {
        return Err(Fault::new(
            "type initializers cannot be called or bound directly",
        ));
    }
    if let Some(owner) = &callee.owner {
        check_owner(module, caller.and_then(scope), owner)?;
    }
    if callee.visibility == Visibility::Public {
        return Ok(());
    }
    let permitted = caller.is_some_and(|caller| {
        let same_module = caller
            .definition
            .as_ref()
            .zip(callee.definition.as_ref())
            .is_some_and(|(a, b)| a.module == b.module && a.revision == b.revision);
        if callee.visibility == Visibility::Protected {
            return caller.owner.as_ref().is_some_and(|owner| {
                crate::inheritance::lineage(module, owner).is_ok_and(|ancestors| {
                    ancestors.iter().any(|ancestor| {
                        module
                            .type_definition(ancestor)
                            .and_then(|d| d.definition.as_ref())
                            .zip(declaring_type(module, callee))
                            .is_some_and(|(a, b)| a == b)
                    })
                })
            });
        }
        if !same_module {
            return callee.visibility == Visibility::Internal
                && crate::friend_access::permits(module, scope(caller), scope(callee));
        }
        match callee.visibility {
            Visibility::Public | Visibility::Internal => true,
            Visibility::Protected => unreachable!("handled above"),
            Visibility::Private => declaring_type(module, callee)
                .is_some_and(|owner| within_owner(module, caller, owner)),
        }
    });
    if permitted {
        Ok(())
    } else {
        Err(Fault::new(format!(
            "method access denied: {} is {:?}",
            callee.name, callee.visibility
        )))
    }
}

pub(crate) fn check_entry(module: &Module, entry: &Function) -> Result<(), Fault> {
    if crate::type_initialization::is_initializer(entry) {
        return Err(Fault::new("type initializer cannot be an entry point"));
    }
    // Explicit entry selection is an execution root, not arbitrary host member invocation.
    if entry
        .definition
        .as_ref()
        .is_some_and(|id| id.module == module.name && id.revision == module.revision)
    {
        Ok(())
    } else {
        check_call(module, None, entry)
    }
}

fn declaring_type<'a>(module: &'a Module, function: &Function) -> Option<&'a TypeDefId> {
    let owner = function.owner.as_ref()?;
    let definition = module.type_definition(owner)?;
    definition.definition.as_ref()
}

// Nested code has the private access of its enclosing declaration. Follow resolved
// identities, never name prefixes; unrelated or enclosing callers gain no privilege.
fn within_owner(module: &Module, caller: &Function, owner: &TypeDefId) -> bool {
    let mut current = caller
        .owner
        .as_ref()
        .and_then(|ty| module.type_definition(ty));
    for _ in 0..32 {
        let Some(definition) = current else {
            return false;
        };
        if definition.definition.as_ref() == Some(owner)
            || definition
                .native_access_definition
                .as_ref()
                .zip(
                    crate::metadata_tokens::definition_by_id(module, owner)
                        .and_then(|owner| owner.native_access_definition.as_ref()),
                )
                .is_some_and(|(a, b)| a == b)
        {
            return true;
        }
        current = crate::type_identity::declaring_definition(module, definition);
    }
    false
}

fn record_definition<'a>(
    module: &'a Module,
    owner: &Type,
) -> Result<&'a crate::metadata::TypeDef, Fault> {
    let definition = module.type_definition(owner);
    definition.ok_or_else(|| Fault::new("field owner has no type definition"))
}

pub(crate) fn check_field(
    module: &Module,
    caller: &Function,
    owner: &Type,
    index: usize,
) -> Result<(), Fault> {
    if let Type::Tuple(elements) = owner {
        crate::vm::check_type(owner, module)?;
        check_type(module, scope(caller), owner)?;
        return elements
            .get(index)
            .map(|_| ())
            .ok_or_else(|| Fault::new("tuple element index out of range"));
    }
    if caller.projects_callable_binding
        && index == 0
        && module.type_definition(owner).is_some_and(|definition| {
            definition
                .callable_signature
                .as_ref()
                .is_some_and(|signature| {
                    matches!(signature, Type::Function(_))
                        && definition.fields.len() == 1
                        && definition.fields[0].ty == *signature
                })
        })
    {
        return Ok(());
    }
    // Runtime-owned defaults may inspect their own instance fields, including
    // private source fields. The marker is nonserialized and cannot be supplied
    // by a caller; ordinary source/member checks below remain unchanged.
    if caller.value_default_slot.is_some() && caller.owner.as_ref() == Some(owner) {
        return record_definition(module, owner)?
            .fields
            .get(index)
            .map(|_| ())
            .ok_or_else(|| Fault::new("field index out of range"));
    }
    check_owner(module, scope(caller), owner)?;
    let (declaring_owner, index) = crate::inheritance::field_owner(module, owner, index)?;
    let definition = record_definition(module, &declaring_owner)?;
    let field = definition
        .fields
        .get(index)
        .ok_or_else(|| Fault::new("field index out of range"))?;
    check_type(module, scope(caller), &field.ty)?;
    let same_module = definition
        .definition
        .as_ref()
        .zip(caller.definition.as_ref())
        .is_some_and(|(ty, method)| ty.module == method.module && ty.revision == method.revision);
    let allowed = match field.visibility {
        Visibility::Public => true,
        Visibility::Internal => {
            same_module
                || crate::friend_access::permits(
                    module,
                    scope(caller),
                    definition
                        .definition
                        .as_ref()
                        .map(|id| (id.module.as_str(), id.revision.as_deref())),
                )
        }
        Visibility::Protected => false,
        Visibility::Private => {
            same_module
                && definition
                    .definition
                    .as_ref()
                    .is_some_and(|owner| within_owner(module, caller, owner))
        }
    };
    if allowed {
        Ok(())
    } else {
        Err(Fault::new(format!(
            "field access denied: {}.{} is {:?}",
            definition.name, field.name, field.visibility
        )))
    }
}

/// Init-only provenance is enforced for managed field operations. Missing flags retain
/// the legacy mutable contract; constructor privilege belongs to the declaring type.
pub(crate) fn field_is_readonly(
    module: &Module,
    caller: &Function,
    owner: &Type,
    index: usize,
) -> Result<bool, Fault> {
    if matches!(owner, Type::Tuple(_)) {
        check_field(module, caller, owner, index)?;
        return Ok(false);
    }
    let (declaring_owner, index) = crate::inheritance::field_owner(module, owner, index)?;
    let definition = record_definition(module, &declaring_owner)?;
    let readonly = definition
        .origin
        .as_ref()
        .is_some_and(|origin| origin.field_readonly.get(index) == Some(&true));
    let constructor = caller.instance
        && caller.name.ends_with("..ctor")
        && declaring_type(module, caller)
            .zip(definition.definition.as_ref())
            .is_some_and(|(a, b)| a == b);
    if !readonly || constructor {
        return Ok(false);
    }
    let init_accessor = caller.instance
        && declaring_type(module, caller)
            .zip(definition.definition.as_ref())
            .is_some_and(|(a, b)| a == b)
        && definition.properties.iter().any(|p| {
            p.init_only
                && p.setter.as_ref().is_some_and(|setter| {
                    crate::vm::resolve(module, setter).is_ok_and(|method| {
                        method
                            .definition
                            .as_ref()
                            .zip(caller.definition.as_ref())
                            .is_some_and(|(a, b)| a == b)
                    })
                })
        });
    Ok(readonly && !constructor && !init_accessor)
}

pub(crate) fn check_field_store(
    module: &Module,
    caller: &Function,
    owner: &Type,
    index: usize,
) -> Result<(), Fault> {
    check_field(module, caller, owner, index)?;
    if field_is_readonly(module, caller, owner, index)? {
        return Err(Fault::coded(
            crate::FaultCode::InvalidProgram,
            "readonly field can be assigned only by its declaring constructor or init accessor",
        ));
    }
    Ok(())
}

pub(crate) fn check_construction(
    module: &Module,
    caller: &Function,
    owner: &Type,
) -> Result<(), Fault> {
    if matches!(owner, Type::Tuple(_)) {
        crate::vm::check_type(owner, module)?;
        return check_type(module, scope(caller), owner);
    }
    check_owner(module, scope(caller), owner)?;
    crate::inheritance::require_concrete(module, owner)?;
    // A validated enum has exactly one Int32 payload and admits every bit pattern.
    // Constructing that value is not access to an arbitrary record's private fields.
    if module
        .type_definition(owner)
        .is_some_and(|def| def.enum_info.is_some())
    {
        return Ok(());
    }
    for index in 0..crate::inheritance::fields(module, owner)?.len() {
        check_field(module, caller, owner, index)?;
    }
    Ok(())
}

type Scope<'a> = Option<(&'a str, Option<&'a str>)>;
fn scope(function: &Function) -> Scope<'_> {
    function
        .definition
        .as_ref()
        .map(|id| (id.module.as_str(), id.revision.as_deref()))
}

fn check_type(module: &Module, source: Scope<'_>, ty: &Type) -> Result<(), Fault> {
    fn visit(module: &Module, source: Scope<'_>, ty: &Type, depth: usize) -> Result<(), Fault> {
        if depth > 32 {
            return Err(Fault::new("type nesting exceeds 32"));
        }
        let mut definition = module.type_definition(ty);
        let mut owners = 0;
        while let Some(def) = definition {
            if owners > 32 {
                return Err(Fault::new("type ownership nesting exceeds 32"));
            }
            if def.visibility != Visibility::Public
                && def
                    .definition
                    .as_ref()
                    .is_none_or(|id| source != Some((id.module.as_str(), id.revision.as_deref())))
                && !(def.visibility == Visibility::Internal
                    && crate::friend_access::permits(
                        module,
                        source,
                        def.definition
                            .as_ref()
                            .map(|id| (id.module.as_str(), id.revision.as_deref())),
                    ))
            {
                return Err(Fault::new(format!(
                    "type access denied: {} is {:?}",
                    def.name, def.visibility
                )));
            }
            definition = def.declaring_type.as_ref().and_then(|owner| {
                module
                    .types
                    .iter()
                    .find(|candidate| candidate.definition.as_ref() == Some(owner))
            });
            owners += 1;
        }
        let nested = |ty| visit(module, source, ty, depth + 1);
        match ty {
            Type::Tuple(parts) => {
                for part in parts {
                    nested(part)?;
                }
            }
            Type::Union(parts) | Type::Intersection(parts) => {
                for part in parts {
                    nested(part)?;
                }
            }
            Type::Function(shape) => {
                for part in shape
                    .parameters
                    .iter()
                    .chain(std::iter::once(&shape.returns))
                {
                    nested(part)?;
                }
            }
            Type::Constructed { arguments, .. } => {
                for argument in arguments {
                    nested(argument)?;
                }
            }
            Type::Array(t)
            | Type::ArrayRef(t)
            | Type::ByRef(t)
            | Type::ReadOnlyByRef(t)
            | Type::Ptr(t)
            | Type::InterfaceRef(t) => nested(t)?,
            Type::Scoped { .. } => {
                return Err(Fault::new("unresolved type scope during access checking"));
            }
            Type::TypeParameter(_) | Type::MethodTypeParameter(_) => {}
            _ => {}
        }
        Ok(())
    }
    visit(module, source, ty, 0)
}

fn check_owner(module: &Module, source: Scope<'_>, owner: &Type) -> Result<(), Fault> {
    if matches!(owner, Type::Function(_)) {
        // Structural Invoke has no nominal declaring owner. Its open shape was
        // checked by validate_types; substitution must not revoke access to a
        // caller-supplied internal type (the same rule as nominal generic owners).
        return Ok(());
    }
    // Runtime specialization does not revoke access to caller-supplied generic arguments.
    // Explicit signature/operand types were checked in their open declaring context.
    let definition = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("owner has no type definition"))?;
    check_type(module, source, &definition.open_type())
}

pub(crate) fn check_signature(
    module: &Module,
    source: Scope<'_>,
    function: &Function,
) -> Result<(), Fault> {
    for ty in function
        .owner
        .iter()
        .chain(&function.parameters)
        .chain([&function.returns])
    {
        check_type(module, source, ty)?;
    }
    Ok(())
}

pub(crate) fn validate_types(module: &Module) -> Result<(), Fault> {
    let attributes =
        |source, attributes: &[crate::metadata::CustomAttribute]| -> Result<(), Fault> {
            for attribute in attributes {
                for ty in attribute
                    .constructor
                    .owner
                    .iter()
                    .chain(&attribute.constructor.parameters)
                {
                    check_type(module, source, ty)?;
                }
            }
            Ok(())
        };
    for definition in &module.types {
        let source = definition
            .definition
            .as_ref()
            .map(|id| (id.module.as_str(), id.revision.as_deref()));
        if let Some(base) = &definition.base {
            check_type(module, source, base)?;
        }

        for bound in crate::constraints::bounds(&definition.generic_constraints) {
            check_type(module, source, bound)?;
        }
        for ty in &definition.implements {
            check_type(module, source, ty)?;
        }
        for field in &definition.fields {
            check_type(module, source, &field.ty)?;
        }
        for property in &definition.properties {
            property.clone().map_types(|ty| {
                check_type(module, source, ty)?;
                Ok(ty.clone())
            })?;
        }
        attributes(source, &definition.custom_attributes)?;
    }
    for function in &module.functions {
        let source = scope(function);
        function.visit_type_uses(|ty, _| check_type(module, source, ty))?;
        attributes(source, &function.custom_attributes)?;
        // A free call can expose a type through its return without spelling it in IL.
        for op in &function.body {
            if let crate::metadata::Instruction::Call(target)
            | crate::metadata::Instruction::CallVirtual(target)
            | crate::metadata::Instruction::Construct(target)
            | crate::metadata::Instruction::BindFunction { target, .. } = op
            {
                let callee = crate::vm::resolve_declaration(module, target)?;
                check_signature(module, source, &callee)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn static_field(
    module: &Module,
    caller: &Function,
    owner: &Type,
    index: usize,
    write: bool,
) -> Result<crate::metadata::StaticField, Fault> {
    check_owner(module, scope(caller), owner)?;
    let definition = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("static owner has no definition"))?;
    let field = definition
        .static_fields
        .get(index)
        .ok_or_else(|| Fault::new("static field index out of range"))?;
    let same_module = definition
        .definition
        .as_ref()
        .zip(caller.definition.as_ref())
        .is_some_and(|(a, b)| a.module == b.module && a.revision == b.revision);
    let allowed = match field.visibility {
        Visibility::Public => true,
        Visibility::Internal => {
            same_module
                || crate::friend_access::permits(
                    module,
                    scope(caller),
                    definition
                        .definition
                        .as_ref()
                        .map(|d| (d.module.as_str(), d.revision.as_deref())),
                )
        }
        Visibility::Private => {
            same_module
                && definition
                    .definition
                    .as_ref()
                    .is_some_and(|d| within_owner(module, caller, d))
        }
        Visibility::Protected => false,
    };
    if !allowed {
        return Err(Fault::new("static field access denied"));
    }
    let initializer = crate::type_initialization::is_initializer(caller)
        && caller.owner.as_ref().is_some_and(|ty| {
            module
                .type_definition(ty)
                .is_some_and(|d| std::ptr::eq(d, definition))
                && ty.generic_arguments() == owner.generic_arguments()
        });
    if write && field.readonly && !initializer {
        return Err(Fault::new(
            "readonly static field cannot be assigned outside type initialization",
        ));
    }
    let mut field = field.clone();
    field.ty = field
        .ty
        .substitute_type_parameters(owner.generic_arguments())?;
    check_type(module, scope(caller), &field.ty)?;
    Ok(field)
}
