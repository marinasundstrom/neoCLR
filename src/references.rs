//! Direct metadata-reference visibility, not a security or runtime value boundary.
use crate::{
    Fault, Module,
    metadata::{CustomAttribute, FunctionRef, Instruction, Type},
};

pub(crate) fn validate_list(source: &Module, supplied: &[&Module]) -> Result<(), Fault> {
    let Some(references) = &source.references else {
        return Ok(());
    };
    let mut seen = std::collections::HashSet::new();
    for reference in references {
        let name = reference.name();
        if name.is_empty() || name == source.name || !seen.insert(name) {
            return Err(Fault::new(format!(
                "invalid or duplicate module reference {name:?} in {}",
                source.name
            )));
        }
        let target = supplied.iter().find(|m| m.name == name).ok_or_else(|| {
            Fault::new(format!(
                "missing referenced module {name} for {}",
                source.name
            ))
        })?;
        if let crate::metadata::ModuleReference::Assembly { assembly, .. } = reference {
            if !target
                .assemblies
                .iter()
                .any(|a| &a.full_name == assembly && a.name == name)
            {
                return Err(Fault::new(format!(
                    "CLI assembly identity mismatch for {name}"
                )));
            }
        }
        match reference.revision() {
            Some(revision)
                if !crate::metadata::valid_revision(revision)
                    || target.revision.as_deref() != Some(revision) =>
            {
                return Err(Fault::new(format!(
                    "module revision mismatch for {name}: expected {revision}"
                )));
            }
            _ => (),
        }
    }
    Ok(())
}

fn check_module(source: &Module, target: &str) -> Result<(), Fault> {
    if source.references.as_ref().is_some_and(|references| {
        target != source.name
            && target != "System"
            && !references.iter().any(|r| r.name() == target)
    }) {
        return Err(Fault::new(format!(
            "module {} does not reference {target}",
            source.name
        )));
    }
    Ok(())
}

// Called after structural type validation has enforced the signature nesting limit.
pub(crate) fn check_type(linked: &Module, source: &Module, ty: &Type) -> Result<(), Fault> {
    if source.references.is_none() {
        return Ok(());
    }
    match ty {
        Type::Tuple(parts) => {
            for part in parts {
                check_type(linked, source, part)?;
            }
        }
        Type::Union(parts) | Type::Intersection(parts) => {
            for part in parts {
                check_type(linked, source, part)?;
            }
        }
        Type::Function(shape) => {
            for part in shape
                .parameters
                .iter()
                .chain(std::iter::once(&shape.returns))
            {
                check_type(linked, source, part)?;
            }
        }
        Type::Array(t)
        | Type::ArrayRef(t)
        | Type::ByRef(t)
        | Type::ReadOnlyByRef(t)
        | Type::Ptr(t)
        | Type::InterfaceRef(t) => check_type(linked, source, t)?,
        Type::Constructed {
            definition,
            arguments,
        } => {
            check_named(linked, source, definition, arguments.len())?;
            for argument in arguments {
                check_type(linked, source, argument)?;
            }
        }
        Type::Named(name) => check_named(linked, source, name, 0)?,
        // Primitive signatures refer to implicit System; parameters are contextual.
        _ => (),
    }
    Ok(())
}

fn check_named(linked: &Module, source: &Module, name: &str, arity: usize) -> Result<(), Fault> {
    let resolve = || {
        linked
            .types
            .iter()
            .find(|d| d.name == name && (arity == 0 || d.generic_parameters.len() == arity))
            .and_then(|d| d.definition.as_ref())
            .ok_or_else(|| Fault::new(format!("missing definition identity for {name}")))
    };
    #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
    let owner = crate::framework_facts::measured_resolution(0, resolve)?;
    #[cfg(not(all(feature = "experimental-framework-facts", target_os = "macos")))]
    let owner = resolve()?;
    check_module(source, &owner.module)
}

pub(crate) fn check_call(
    linked: &Module,
    source: &Module,
    target: &FunctionRef,
) -> Result<(), Fault> {
    let resolve = || crate::vm::resolve_from(linked, target, &source.name);
    #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
    let function = crate::framework_facts::measured_resolution(1, resolve)?;
    #[cfg(not(all(feature = "experimental-framework-facts", target_os = "macos")))]
    let function = resolve()?;
    if matches!(function.owner, Some(Type::Function(_))) {
        return check_type(linked, source, function.owner.as_ref().unwrap());
    }
    let definition = function
        .definition
        .ok_or_else(|| Fault::new("missing function identity"))?;
    check_module(source, &definition.module)?;
    if let Some(owner) = &target.owner {
        check_type(linked, source, owner)?;
    }
    for parameter in target.parameters.iter().chain(&target.generic_arguments) {
        check_type(linked, source, parameter)?;
    }
    Ok(())
}

fn check_attributes(
    linked: &Module,
    source: &Module,
    attributes: &[CustomAttribute],
) -> Result<(), Fault> {
    for attribute in attributes {
        check_call(linked, source, &attribute.constructor)?;
        for value in attribute
            .arguments
            .iter()
            .chain(attribute.named_arguments.iter().map(|a| &a.value))
        {
            if let crate::metadata::AttributeArgument::Type(ty) = value {
                check_type(linked, source, ty)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn validate_uses(linked: &Module, source: &Module) -> Result<(), Fault> {
    crate::runtime_lookup::with_module(linked, || validate_rows(linked, source, &source.functions))
}

pub(crate) fn validate_rows<'a>(
    linked: &Module,
    source: &Module,
    functions: impl IntoIterator<Item = &'a crate::metadata::Function>,
) -> Result<(), Fault> {
    if source.references.is_none() {
        return Ok(());
    }
    for assembly in &source.assemblies {
        check_attributes(linked, source, &assembly.custom_attributes)?;
        for attributes in assembly.module_custom_attributes.values() {
            check_attributes(linked, source, attributes)?;
        }
    }
    if !source.entry.is_empty() {
        let entry = linked
            .functions
            .iter()
            .find(|f| {
                f.name == source.entry && crate::vm::entry_parameters(&f.parameters) && !f.instance
            })
            .and_then(|f| f.definition.as_ref())
            .ok_or_else(|| Fault::new("missing entry definition"))?;
        check_module(source, &entry.module)?;
    }
    for definition in &source.types {
        for bound in crate::constraints::bounds(&definition.generic_constraints) {
            check_type(linked, source, bound)?;
        }

        for property in &definition.properties {
            property.clone().map_types(|ty| {
                check_type(linked, source, ty)?;
                Ok(ty.clone())
            })?;
            for accessor in property.getter.iter().chain(property.setter.iter()) {
                check_call(linked, source, accessor)?;
            }
        }
        if let Some(base) = &definition.base {
            check_type(linked, source, base)?;
        }
        for ty in &definition.implements {
            check_type(linked, source, ty)?;
        }
        for field in &definition.static_fields {
            check_type(linked, source, &field.ty)?;
        }
        for field in &definition.fields {
            check_type(linked, source, &field.ty)?;
        }
        check_attributes(linked, source, &definition.custom_attributes)?;
    }
    for function in functions {
        function.visit_type_uses(|ty, _| check_type(linked, source, ty))?;
        for target in &function.interface_implementations {
            check_call(linked, source, target)?;
        }
        for instruction in &function.body {
            if let Instruction::Call(target)
            | Instruction::CallVirtual(target)
            | Instruction::Construct(target)
            | Instruction::CallSelf { target, .. }
            | Instruction::BindFunction { target, .. } = instruction
            {
                check_call(linked, source, target)?;
            }
        }
        check_attributes(linked, source, &function.custom_attributes)?;
    }
    Ok(())
}
