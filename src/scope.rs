//! Check source module scopes before lowering to the prototype's unique-name keys.
use crate::{
    Fault, Module,
    metadata::{CustomAttribute, Type},
};

pub(crate) fn normalize_type(context: &Module, ty: &Type) -> Result<Type, Fault> {
    normalize_type_profile(context, ty, false)
}

fn normalize_type_profile(
    context: &Module,
    ty: &Type,
    preserve_array_views: bool,
) -> Result<Type, Fault> {
    fn bind(
        context: &Module,
        ty: &Type,
        depth: usize,
        preserve_array_views: bool,
    ) -> Result<Type, Fault> {
        if depth > 32 {
            return Err(Fault::new("type nesting exceeds 32"));
        }
        let nested = |ty: &Type| bind(context, ty, depth + 1, preserve_array_views);
        let normalized = match ty {
            Type::Tuple(parts) => {
                if parts.is_empty() || parts.len() > 256 {
                    return Err(Fault::new("tuple signature requires one to 256 elements"));
                }
                Type::Tuple(parts.map_types(nested)?)
            }
            Type::Union(parts) | Type::Intersection(parts) => {
                crate::compositions::check_shape(ty)?;
                // Validate constituents before singleton collapse can conceal a value type.
                let parts = parts.iter().map(nested).collect::<Result<Vec<_>, _>>()?;
                let candidate = if matches!(ty, Type::Union(_)) {
                    Type::Union(parts.clone())
                } else {
                    Type::Intersection(parts.clone())
                };
                // The assembler also binds field owners against a partial context.
                // Preserve the expression until library/dependency definitions exist;
                // otherwise singleton collapse could erase a later-invalid operand.
                if crate::compositions::resolved(context, &candidate) {
                    // Binding has not reached the owning signature yet. As with
                    // nominal generic construction, retain scoped arguments here;
                    // signature validation checks their actual owner arity later.
                    crate::compositions::validate_in_context(
                        context,
                        &candidate,
                        crate::vm::SignatureContext {
                            types: u16::MAX as usize + 1,
                            methods: u16::MAX as usize + 1,
                            allow_self: false,
                        },
                    )?;
                    crate::compositions::normalized(matches!(ty, Type::Union(_)), parts)
                } else {
                    candidate
                }
            }
            Type::FunctionReturn(operand) => Type::function_return(nested(operand)?)?,
            Type::Function(shape) => Type::Function(Box::new(shape.map_types(nested)?)),
            Type::Scoped {
                module,
                name,
                arguments,
            } => {
                if module.is_empty() || name.is_empty() {
                    return Err(Fault::new("empty scoped type name"));
                }
                let canonical = Type::from_name(name);
                if canonical.is_primitive() && canonical.definition_name() != Some(name.as_str()) {
                    return Err(Fault::new("scoped primitive requires canonical type name"));
                }
                let origin = if canonical.is_primitive() {
                    if module == "System" {
                        // Retain the legacy canonical primitive scope. An explicit
                        // provider scope must instead match an owned runtime binding.
                        "System"
                    } else {
                        let mut owners = context.types.iter().filter(|definition| {
                            definition.name == *name
                                && !definition.primitive_reference
                                && definition.representation
                                    == crate::metadata::Representation::Runtime
                        });
                        let owner = owners
                            .next()
                            .ok_or_else(|| Fault::new("missing scoped primitive owner"))?;
                        if owners.next().is_some() {
                            return Err(Fault::new("ambiguous scoped primitive owner"));
                        }
                        owner
                            .definition
                            .as_ref()
                            .map(|id| id.module.as_str())
                            .ok_or_else(|| Fault::new("scoped primitive owner has no identity"))?
                    }
                } else {
                    context
                        .types
                        .iter()
                        .find(|d| {
                            &d.name == name
                                && (arguments.is_empty()
                                    || d.generic_parameters.len() == arguments.len())
                        })
                        .and_then(|d| d.definition.as_ref())
                        .map(|d| d.module.as_str())
                        .ok_or_else(|| {
                            Fault::new(format!("unknown scoped type [{module}]{name}"))
                        })?
                };
                if origin != module {
                    return Err(Fault::new(format!(
                        "type {name} belongs to {origin}, not {module}"
                    )));
                }
                if arguments.is_empty() {
                    canonical
                } else {
                    Type::Constructed {
                        definition: name.clone(),
                        arguments: arguments.iter().map(nested).collect::<Result<_, _>>()?,
                    }
                }
            }
            Type::Constructed {
                definition,
                arguments,
            } => Type::Constructed {
                definition: definition.clone(),
                arguments: arguments.iter().map(nested).collect::<Result<_, _>>()?,
            },
            Type::ByRef(t) => Type::ByRef(Box::new(nested(t)?)),
            Type::ReadOnlyByRef(t) => Type::ReadOnlyByRef(Box::new(nested(t)?)),
            Type::Array(t) => Type::Array(Box::new(nested(t)?)),
            Type::ArrayRef(t) => Type::ArrayRef(Box::new(nested(t)?)),
            Type::Ptr(t) => Type::Ptr(Box::new(nested(t)?)),
            Type::InterfaceRef(t) => Type::InterfaceRef(Box::new(nested(t)?)),
            other => other.clone(),
        };
        if preserve_array_views {
            Ok(normalized)
        } else {
            canonical_array(context, normalized)
        }
    }
    bind(context, ty, 0, preserve_array_views)
}

// Keep CLI array signatures and the generic library name on one storage identity.
fn canonical_array(context: &Module, ty: Type) -> Result<Type, Fault> {
    if let Type::Constructed {
        definition,
        arguments,
    } = &ty
    {
        if definition == "System.Array"
            && arguments.len() == 1
            && context
                .type_definition(&ty)
                .is_some_and(|d| {
                    d.is_reference_type
                        && !context.array_backing().is_some_and(|backing| std::ptr::eq(backing, d))
                })
        {
            return Ok(Type::ArrayRef(Box::new(arguments[0].clone())));
        }
    }
    Ok(ty)
}

fn attributes(
    context: &Module,
    attributes: &mut [CustomAttribute],
    preserve_array_views: bool,
) -> Result<(), Fault> {
    for attribute in attributes {
        for value in attribute
            .arguments
            .iter_mut()
            .chain(attribute.named_arguments.iter_mut().map(|a| &mut a.value))
        {
            if let crate::metadata::AttributeArgument::Type(ty) = value {
                *ty = normalize_type_profile(context, ty, preserve_array_views)?;
            }
        }
        let target = &mut attribute.constructor;
        if let Some(owner) = &mut target.owner {
            *owner = normalize_type_profile(context, owner, preserve_array_views)?;
        }
        for ty in &mut target.parameters {
            *ty = normalize_type_profile(context, ty, preserve_array_views)?;
        }
    }
    Ok(())
}

pub(crate) fn normalize_module(context: &Module, source: &Module) -> Result<Module, Fault> {
    normalize_module_profile(context, source, false)
}

pub(crate) fn normalize_nominal_scopes(context: &Module, source: &Module) -> Result<Module, Fault> {
    normalize_module_profile(context, source, true)
}

fn normalize_module_profile(
    context: &Module,
    source: &Module,
    preserve_array_views: bool,
) -> Result<Module, Fault> {
    // Constructed composition validation walks the context's inherited types.
    // Bind that ancestry first, rather than observing the source image's scoped
    // bases while another declaration is being normalized. Keep the caller's
    // context immutable and avoid cloning it when ancestry is already bound.
    let ancestry = context.types.iter().map(|definition| {
        let base = definition.base.as_ref()
            .map(|ty| normalize_type_profile(context, ty, preserve_array_views)).transpose()?;
        let implements = definition.implements.iter()
            .map(|ty| normalize_type_profile(context, ty, preserve_array_views))
            .collect::<Result<Vec<_>, Fault>>()?;
        Ok((base, implements))
    }).collect::<Result<Vec<_>, Fault>>()?;
    let changed = context.types.iter().zip(&ancestry)
        .any(|(definition, (base, implements))| &definition.base != base || &definition.implements != implements);
    let prepared;
    let context = if changed {
        prepared = {
            let mut bound = context.clone();
            for (definition, (base, implements)) in bound.types.iter_mut().zip(ancestry) {
                definition.base = base;
                definition.implements = implements;
            }
            bound
        };
        &prepared
    } else {
        context
    };
    let mut result = source.clone();
    for assembly in &mut result.assemblies {
        for values in assembly.module_custom_attributes.values_mut() {
            attributes(context, values, preserve_array_views)?;
        }
        attributes(
            context,
            &mut assembly.custom_attributes,
            preserve_array_views,
        )?;
    }
    for definition in &mut result.types {
        if let Some(signature) = &mut definition.callable_signature {
            *signature = normalize_type_profile(context, signature, preserve_array_views)?;
        }
        crate::constraints::map_types(&mut definition.generic_constraints, |ty| {
            normalize_type_profile(context, ty, preserve_array_views)
        })?;
        if let Some(base) = &mut definition.base {
            *base = normalize_type_profile(context, base, preserve_array_views)?;
        }
        for ty in &mut definition.implements {
            *ty = normalize_type_profile(context, ty, preserve_array_views)?;
        }
        for property in &mut definition.properties {
            property.map_types(|ty| normalize_type_profile(context, ty, preserve_array_views))?;
        }
        for field in &mut definition.static_fields {
            field.ty = normalize_type_profile(context, &field.ty, preserve_array_views)?;
        }
        for field in &mut definition.fields {
            field.ty = normalize_type_profile(context, &field.ty, preserve_array_views)?;
        }
        attributes(
            context,
            &mut definition.custom_attributes,
            preserve_array_views,
        )?;
    }
    for function in &mut result.functions {
        *function =
            function.map_types(|ty| normalize_type_profile(context, ty, preserve_array_views))?;
        attributes(
            context,
            &mut function.custom_attributes,
            preserve_array_views,
        )?;
    }
    Ok(result)
}

#[cfg(test)]
mod primitive_owner_tests {
    use super::*;

    #[test]
    fn explicit_primitive_scope_requires_its_runtime_owner() {
        let mut context = crate::metadata_container::decode(include_bytes!(
            "../tests/fixtures/cli-nominal-extended/GraphemeStorage.dll"
        ))
        .unwrap();
        context.normalize_definition_ids().unwrap();
        let scoped = Type::Scoped {
            module: context.name.clone(),
            name: "System.Character".into(),
            arguments: vec![],
        };
        assert_eq!(normalize_type(&context, &scoped).unwrap(), Type::Char);
        let wrong = Type::Scoped {
            module: "Unrelated".into(),
            name: "System.Character".into(),
            arguments: vec![],
        };
        assert!(normalize_type(&context, &wrong).is_err());
        let legacy = Type::Scoped {
            module: "System".into(),
            name: "System.Character".into(),
            arguments: vec![],
        };
        assert_eq!(normalize_type(&context, &legacy).unwrap(), Type::Char);
        context.types[0].representation = crate::metadata::Representation::Record;
        assert!(normalize_type(&context, &scoped).is_err());
        context.types[0].representation = crate::metadata::Representation::Runtime;
        context.types.push(context.types[0].clone());
        assert!(normalize_type(&context, &scoped).is_err());
        context.types.clear();
        assert!(normalize_type(&context, &scoped).is_err());
    }
}
