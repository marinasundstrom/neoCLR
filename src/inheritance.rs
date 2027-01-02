//! Record ancestry, field layout and managed-receiver dispatch contracts.
use crate::{
    Fault, Module,
    metadata::{Field, Representation, Type},
};

/// String has reference semantics while retaining runtime-owned text storage.
/// Its only admitted explicit base is the host-selected fieldless Object root.
pub(crate) fn has_intrinsic_string_root(
    module: &Module,
    definition: &crate::metadata::TypeDef,
) -> bool {
    definition.name == "System.String"
        && definition.representation == Representation::Runtime
        && definition.fields.is_empty()
        && definition.base.as_ref().is_some_and(|base| {
            base == &Type::from_name("System.Object")
                && module.type_definition(base).is_some_and(|parent| {
                    module.object_root.is_some()
                        && parent.definition.as_ref() == module.object_root.as_ref()
                        && parent.fields.is_empty()
                })
        })
}

// Text keeps intrinsic storage while implementing the selected Object slots.
fn has_text_object_root(module: &Module, definition: &crate::metadata::TypeDef) -> bool {
    has_intrinsic_string_root(module, definition)
        || (definition.name == "System.Character"
            && definition.representation == Representation::Runtime
            && has_value_type_root(module, definition))
}

/// A value record may name the selected runtime's fieldless ValueType foundation.
/// This is nominal ancestry only; arbitrary reference-storage inheritance stays invalid.
pub(crate) fn has_value_type_root(module: &Module, definition: &crate::metadata::TypeDef) -> bool {
    if definition.is_reference_type
        || !matches!(
            definition.representation,
            Representation::Record | Representation::Runtime
        )
    {
        return false;
    }
    let Some(mut parent) = definition
        .base
        .as_ref()
        .and_then(|base| module.type_definition(base))
    else {
        return false;
    };
    if definition.enum_info.is_some() {
        if parent
            .origin
            .as_ref()
            .map(|o| o.name.as_str())
            .unwrap_or(&parent.name)
            != "System.Enum"
            || !parent.is_reference_type
            || !parent.is_abstract
            || !parent.fields.is_empty()
            || !parent.generic_parameters.is_empty()
        {
            return false;
        }
        let Some(value_type) = parent
            .base
            .as_ref()
            .and_then(|base| module.type_definition(base))
        else {
            return false;
        };
        if !parent
            .definition
            .as_ref()
            .zip(value_type.definition.as_ref())
            .is_some_and(|(a, b)| a.module == b.module && a.revision == b.revision)
        {
            return false;
        }
        parent = value_type;
    }
    let Some(root_definition) = parent
        .base
        .as_ref()
        .and_then(|base| module.type_definition(base))
    else {
        return false;
    };
    let Some(root) = root_definition.definition.as_ref() else {
        return false;
    };
    if module.object_root.as_ref() != Some(root) && !root_definition.native_object_root {
        return false;
    }
    parent
        .origin
        .as_ref()
        .map(|o| o.name.as_str())
        .unwrap_or(&parent.name)
        == "System.ValueType"
        && parent.is_reference_type
        && parent.is_abstract
        && parent.fields.is_empty()
        && parent.generic_parameters.is_empty()
        && parent
            .definition
            .as_ref()
            .is_some_and(|id| id.module == root.module && id.revision == root.revision)
        && parent
            .base
            .as_ref()
            .and_then(|base| module.type_definition(base))
            .and_then(|d| d.definition.as_ref())
            == Some(root)
}

/// Nominal ValueType ancestry does not require a reference-base constructor.
pub(crate) fn construction_base(module: &Module, ty: &Type) -> Result<Option<Type>, Fault> {
    if module
        .type_definition(ty)
        .is_some_and(|definition| has_value_type_root(module, definition))
    {
        Ok(None)
    } else {
        base(module, ty)
    }
}

pub(crate) fn base(module: &Module, ty: &Type) -> Result<Option<Type>, Fault> {
    if matches!(ty, Type::Function(_)) {
        return Ok(Some(Type::from_name("System.Object")));
    }
    let Some(definition) = module.type_definition(ty) else {
        return Ok(None);
    };
    let arguments = ty.generic_arguments();
    definition
        .base
        .as_ref()
        .map(|base| base.substitute_type_parameters(arguments))
        .transpose()
}

/// Derived-first chain. Reject definition cycles even if generic arguments expand.
pub(crate) fn lineage(module: &Module, ty: &Type) -> Result<Vec<Type>, Fault> {
    let mut chain = Vec::new();
    let mut current = Some(ty.clone());
    while let Some(ty) = current {
        let definition = module
            .type_definition(&ty)
            .ok_or_else(|| Fault::new("unknown base type"))?;
        if definition.representation != Representation::Record
            && !has_intrinsic_string_root(module, definition)
            && !has_value_type_root(module, definition)
        {
            return Err(Fault::new("base inheritance requires record definitions"));
        }
        if chain.len() >= 64
            || chain
                .iter()
                .any(|t: &Type| t.definition_name() == ty.definition_name())
        {
            return Err(Fault::new("cyclic or excessively deep base inheritance"));
        }
        current = base(module, &ty)?;
        chain.push(ty);
    }
    Ok(chain)
}

pub(crate) fn fields(module: &Module, ty: &Type) -> Result<Vec<Field>, Fault> {
    let mut fields = Vec::new();
    for owner in lineage(module, ty)?.into_iter().rev() {
        let definition = module.type_definition(&owner).unwrap();
        let arguments = owner.generic_arguments();
        for field in &definition.fields {
            if fields.iter().any(|f: &Field| f.name == field.name) {
                return Err(Fault::new(
                    "inherited field names cannot be hidden in this preview",
                ));
            }
            fields.push(Field {
                deferred: field.deferred,
                visibility: field.visibility,
                name: field.name.clone(),
                ty: field.ty.substitute_type_parameters(arguments)?,
            });
        }
    }
    Ok(fields)
}

pub(crate) fn field_owner(
    module: &Module,
    ty: &Type,
    mut index: usize,
) -> Result<(Type, usize), Fault> {
    for owner in lineage(module, ty)?.into_iter().rev() {
        let count = module.type_definition(&owner).unwrap().fields.len();
        if index < count {
            return Ok((owner, index));
        }
        index -= count;
    }
    Err(Fault::new("field index out of range"))
}

pub(crate) fn validate(module: &Module) -> Result<(), Fault> {
    for definition in &module.types {
        if definition.is_closed_hierarchy
            && definition.representation == Representation::Record
            && (!definition.is_reference_type || !definition.is_abstract || definition.is_sealed)
        {
            return Err(Fault::new(
                "closed class hierarchy requires an abstract nonsealed reference type",
            ));
        }
        if definition.is_abstract && definition.representation != Representation::Record {
            return Err(Fault::new("abstract applies only to record definitions"));
        }
        if definition.base.is_none() {
            continue;
        }
        if !definition.is_reference_type
            && !has_intrinsic_string_root(module, definition)
            && module.functions.iter().any(|f| {
                f.name.ends_with("..ctor")
                    && !f.receiver_byref
                    && f.owner
                        .as_ref()
                        .and_then(|t| module.type_definition(t))
                        .is_some_and(|d| std::ptr::eq(d, definition))
            })
        {
            return Err(Fault::new(
                "derived constructors require managed byref receivers",
            ));
        }
        let chain = lineage(module, &definition.open_type())?;
        fields(module, &definition.open_type())?;
        for (level, base) in chain.iter().skip(1).enumerate() {
            let parent = module.type_definition(base).unwrap();
            if parent.is_sealed {
                return Err(Fault::new("sealed class cannot be inherited"));
            }
            if level == 0
                && parent.is_closed_hierarchy
                && !definition
                    .definition
                    .as_ref()
                    .zip(parent.definition.as_ref())
                    .is_some_and(|(child, root)| {
                        child.module == root.module && child.revision == root.revision
                    })
            {
                return Err(Fault::new(
                    "closed hierarchy cannot be extended outside its defining assembly",
                ));
            }
            if module.functions.iter().any(|f| {
                f.instance
                    && !f.receiver_byref
                    && !parent.is_reference_type
                    && f.owner
                        .as_ref()
                        .and_then(|t| module.type_definition(t))
                        .is_some_and(|d| std::ptr::eq(d, parent))
            }) {
                return Err(Fault::new(
                    "inherited value receivers are not supported yet",
                ));
            }
        }
    }
    validate_methods(module)?;
    for definition in &module.types {
        if definition.representation != Representation::Record || definition.is_abstract {
            continue;
        }
        let concrete = definition.open_type();
        for owner in lineage(module, &concrete)? {
            let args = owner.generic_arguments();
            let Some(declaring_type) = module.type_definition(&owner) else {
                continue;
            };
            for method in crate::runtime_lookup::functions_for_owner(module, declaring_type) {
                if method.is_abstract
                    && method
                        .owner
                        .as_ref()
                        .and_then(|t| module.type_definition(t))
                        .is_some_and(|candidate| std::ptr::eq(candidate, declaring_type))
                {
                    let contract = method.map_types(|t| t.substitute_type_parameters(args))?;
                    dispatch(module, &concrete, &contract)?;
                }
            }
        }
    }
    Ok(())
}

/// Only same-type or ancestor projections; no downcasts or value slicing.
pub(crate) fn require_base(module: &Module, from: &Type, to: &Type) -> Result<(), Fault> {
    if matches!(from, Type::Function(_)) && (from == to || *to == Type::from_name("System.Object"))
    {
        return Ok(());
    }
    if lineage(module, from)?.contains(to) {
        Ok(())
    } else {
        Err(Fault::new(
            "castclass requires the same record type or an ancestor",
        ))
    }
}

fn declared_method(
    module: &Module,
    owner: &Type,
    contract: &crate::metadata::Function,
) -> Result<Option<crate::metadata::Function>, Fault> {
    let definition = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("unknown method owner"))?;
    // CLI array storage carries the nominal System.Array<T> element argument too.
    let arguments = owner.generic_arguments();
    let find = |methods: &mut dyn Iterator<Item = &crate::metadata::Function>| {
        for method in methods {
            if method.instance
                && method.interface_implementations.is_empty()
                && method
                    .owner
                    .as_ref()
                    .and_then(|t| module.type_definition(t))
                    .is_some_and(|d| std::ptr::eq(d, definition))
            {
                let candidate = method.map_types(|ty| ty.substitute_type_parameters(arguments))?;
                if candidate.name.rsplit('.').next() == contract.name.rsplit('.').next()
                    && candidate.parameters == contract.parameters
                {
                    return Ok(Some(candidate));
                }
            }
        }
        Ok(None)
    };
    if let Some(rows) = crate::runtime_lookup::owned_functions(module, definition) {
        find(&mut rows.iter().map(|&row| &module.functions[row]))
    } else {
        find(&mut module.functions.iter())
    }
}
/// The nearest declared ancestor member, using the same slot matching as verification.
pub(crate) fn inherited_method(
    module: &Module,
    owner: &Type,
    method: &crate::metadata::Function,
) -> Result<Option<crate::metadata::Function>, Fault> {
    for base in lineage(module, owner)?.iter().skip(1) {
        if let Some(candidate) = declared_method(module, base, method)? {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

// Rootless nominal records have an implicit Object view. Values adapt its slot
// to a managed box receiver; reference classes retain their object receiver.
fn implicit_object_contract(
    module: &Module,
    owner: &Type,
    method: &crate::metadata::Function,
) -> Result<Option<crate::metadata::Function>, Fault> {
    if module.type_definition(owner).is_none_or(|d| {
        d.representation != Representation::Record && !has_text_object_root(module, d)
    }) {
        return Ok(None);
    }
    let object = Type::from_name("System.Object");
    if module.type_definition(&object).is_none() {
        return Ok(None);
    }
    Ok(declared_method(module, &object, method)?.filter(|f| {
        crate::object_root::owns_slot(module, f)
            && f.is_virtual
            && !f.receiver_byref
            && f.generic_parameters.is_empty()
    }))
}

fn validate_methods(module: &Module) -> Result<(), Fault> {
    fn flags(values: &[usize]) -> std::collections::BTreeSet<usize> {
        values.iter().copied().collect()
    }
    for method in &module.functions {
        if crate::interfaces::is_contract(module, method)
            || crate::function_objects::is_contract(module, method)
        {
            continue;
        }
        if method.is_abstract
            && (!method.is_virtual
                || !method.body.is_empty()
                || !method.locals.is_empty()
                || method
                    .owner
                    .as_ref()
                    .and_then(|t| module.type_definition(t))
                    .is_none_or(|d| !d.is_abstract))
        {
            return Err(Fault::new(
                "abstract methods require an abstract record and no body or locals",
            ));
        }
        let text_override = method.is_override
            && !method.is_abstract
            && method
                .owner
                .as_ref()
                .and_then(|owner| module.type_definition(owner))
                .is_some_and(|definition| has_text_object_root(module, definition))
            && implicit_object_contract(module, method.owner.as_ref().unwrap(), method)?.is_some();
        if (method.is_virtual || method.is_override)
            && (!method.is_virtual
                || !method.instance
                || !(method.receiver_byref
                    || (text_override && method.owner.as_ref() == Some(&Type::String))
                    || method
                        .owner
                        .as_ref()
                        .is_some_and(|owner| module.is_reference_type(owner)))
                || method.visibility != crate::metadata::Visibility::Public
                || method.name.ends_with("..ctor")
                || method.is_internal_call()
                || method.pinvoke.is_some()
                || method
                    .owner
                    .as_ref()
                    .and_then(|t| module.type_definition(t))
                    .is_none_or(|d| d.representation != Representation::Record && !text_override))
        {
            return Err(Fault::new(
                "virtual and override require public IL record methods with managed receivers",
            ));
        }
        let Some(owner) = &method.owner else {
            continue;
        };
        if !method.instance
            || !method.interface_implementations.is_empty()
            || module
                .type_definition(owner)
                .is_none_or(|d| d.representation != Representation::Record && !text_override)
        {
            continue;
        }
        let inherited = inherited_method(module, owner, method)?;
        let boxed_parent = if method.is_override && inherited.is_none() {
            implicit_object_contract(module, owner, method)?
        } else {
            None
        };
        // Explicit ValueType ancestry reaches the same Object slot as the
        // legacy implicit view. A value receiver still borrows its boxed payload.
        let adapted_receiver = method.receiver_byref
            && (boxed_parent.is_some()
                || inherited.as_ref().is_some_and(|parent| {
                    crate::object_root::owns_slot(module, parent)
                        && !module.is_reference_type(owner)
                }));
        if method.is_override {
            let parent = inherited.or(boxed_parent).ok_or_else(|| {
                Fault::new(format!(
                    "override requires an inherited virtual method: {}",
                    method.name
                ))
            })?;
            if !parent.is_virtual
                || (adapted_receiver && !method.generic_parameters.is_empty())
                || parent.returns != method.returns
                || parent.no_result != method.no_result
                || (!adapted_receiver && parent.receiver_readonly != method.receiver_readonly)
                || (!adapted_receiver && parent.receiver_byref != method.receiver_byref)
                || flags(&parent.out_parameters) != flags(&method.out_parameters)
                || flags(&parent.out_when_true) != flags(&method.out_when_true)
                || flags(&parent.readonly_parameters) != flags(&method.readonly_parameters)
            {
                return Err(Fault::new(
                    "override must preserve the exact inherited virtual contract",
                ));
            }
        } else if inherited
            .as_ref()
            .is_some_and(|parent| method.is_virtual || parent.is_virtual)
            && !method.name.ends_with("..ctor")
        {
            return Err(Fault::new(
                "inherited method hiding is unsupported; use override for virtual methods",
            ));
        }
    }
    Ok(())
}

pub(crate) fn dispatch(
    module: &Module,
    concrete: &Type,
    contract: &crate::metadata::Function,
) -> Result<crate::metadata::Function, Fault> {
    if !contract.is_virtual {
        return Err(Fault::new("class callvirt requires a virtual method"));
    }
    let owner = contract
        .owner
        .as_ref()
        .ok_or_else(|| Fault::new("virtual method requires owner"))?;
    if owner == &Type::from_name("System.Object")
        && implicit_object_contract(module, concrete, contract)?.is_some()
    {
        for ty in lineage(module, concrete)? {
            if let Some(candidate) = declared_method(module, &ty, contract)? {
                if candidate.is_override && !candidate.is_abstract {
                    return Ok(candidate);
                }
            }
        }
        let value_display = contract.name == "System.Object.ToString"
            && contract.parameters.is_empty()
            && contract.returns == Type::String
            && !contract.is_abstract;
        if !(module.is_reference_type(concrete) || value_display) {
            if let Some(default) = crate::value_defaults::body(module, concrete, contract)? {
                return Ok(default);
            }
            return Err(Fault::new("boxed value has no supported Object default"));
        }
        return Ok(contract.clone());
    }
    // Arrays and other admitted reference views use the concrete Object default.
    if owner == &Type::from_name("System.Object")
        && module.is_reference_type(concrete)
        && require_base(module, concrete, owner).is_err()
    {
        if contract.is_abstract {
            return Err(Fault::new(
                "concrete type has an unimplemented abstract method",
            ));
        }
        return Ok(contract.clone());
    }
    require_base(module, concrete, owner)?;
    for ty in lineage(module, concrete)? {
        if let Some(candidate) = declared_method(module, &ty, contract)? {
            if candidate.is_abstract {
                return Err(Fault::new(
                    "concrete type has an unimplemented abstract method",
                ));
            }
            return Ok(candidate);
        }
        if &ty == owner {
            break;
        }
    }
    Err(Fault::new("virtual implementation not found"))
}

pub(crate) fn dispatch_targets(
    module: &Module,
    contract: &crate::metadata::Function,
) -> Result<Vec<crate::metadata::Function>, Fault> {
    // Rootless classes and arrays can reach a concrete Object default even when
    // Object itself is abstract and no declared subclass is in this module.
    let mut targets = if contract.owner.as_ref() == Some(&Type::from_name("System.Object"))
        && !contract.is_abstract
    {
        vec![contract.clone()]
    } else {
        Vec::new()
    };
    for definition in &module.types {
        if (definition.representation != Representation::Record
            && !has_text_object_root(module, definition))
            || definition.is_abstract
        {
            continue;
        }
        let owner = definition.open_type();
        // Open generic class target inference is deliberately not advertised as closed.
        if !definition.generic_parameters.is_empty() {
            if contract.owner.as_ref() == Some(&Type::from_name("System.Object"))
                && implicit_object_contract(module, &owner, contract)?.is_some()
                && declared_method(module, &owner, contract)?
                    .is_some_and(|method| method.is_override)
            {
                return Err(Fault::new(
                    "closed Object dispatch graph cannot infer generic value overrides yet",
                ));
            }
            if lineage(module, &owner)?.iter().any(|t| {
                t.definition_name() == contract.owner.as_ref().and_then(Type::definition_name)
            }) {
                return Err(Fault::new(
                    "closed class dispatch graph cannot infer generic implementers yet",
                ));
            }
            continue;
        }
        let mut implicit_override = false;
        if contract.owner.as_ref() == Some(&Type::from_name("System.Object"))
            && implicit_object_contract(module, &owner, contract)?.is_some()
        {
            for ty in lineage(module, &owner)? {
                if declared_method(module, &ty, contract)?.is_some_and(|m| m.is_override) {
                    implicit_override = true;
                    break;
                }
            }
        }
        if implicit_override
            || require_base(module, &owner, contract.owner.as_ref().unwrap()).is_ok()
        {
            let target = dispatch(module, &owner, contract)?;
            if !targets.iter().any(|f: &crate::metadata::Function| {
                f.definition == target.definition && f.owner == target.owner
            }) {
                targets.push(target);
            }
        }
    }
    Ok(targets)
}

pub(crate) fn require_concrete(module: &Module, ty: &Type) -> Result<(), Fault> {
    if module.type_definition(ty).is_some_and(|d| d.is_abstract) {
        Err(Fault::new("cannot instantiate an abstract record"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod owner_index_tests {
    use super::*;

    #[test]
    fn indexed_validation_and_dispatch_match_linear_results() {
        let module = crate::assemble(".module Owners\n.entry Main\n.type Base\n.method instance virtual byref Read() -> Int32\nldc.i4 1\nret\n.end\n.end\n.type Child\n.extends Base\n.method instance override byref Read() -> Int32\nldc.i4 42\nret\n.end\n.end\n.function Main() -> Int32\nldc.i4 0\nret\n.end").unwrap();
        let contract = module
            .functions
            .iter()
            .find(|f| f.name == "Base.Read")
            .unwrap()
            .clone();
        let child = Type::from_name("Child");
        let check = |module: &Module| {
            let expected = validate(module).map_err(|fault| fault.message);
            let target = dispatch(module, &child, &contract)
                .map(|f| serde_json::to_value(f).unwrap())
                .map_err(|fault| fault.message);
            crate::runtime_lookup::with_module(module, || {
                assert_eq!(validate(module).map_err(|fault| fault.message), expected);
                assert_eq!(
                    dispatch(module, &child, &contract)
                        .map(|f| serde_json::to_value(f).unwrap())
                        .map_err(|fault| fault.message),
                    target
                );
            });
        };
        assert!(validate(&module).is_ok());
        check(&module);
        for change in 0..3 {
            let mut invalid = module.clone();
            let method = invalid
                .functions
                .iter_mut()
                .find(|f| f.name == "Child.Read")
                .unwrap();
            match change {
                0 => method.is_override = false,
                1 => method.receiver_readonly = true,
                _ => method.returns = Type::String,
            }
            assert!(validate(&invalid).is_err());
            check(&invalid);
        }
    }
}
