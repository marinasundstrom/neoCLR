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
            && context.type_definition(&ty).is_some_and(|d| {
                d.is_reference_type
                    && !context
                        .array_backing()
                        .is_some_and(|backing| std::ptr::eq(backing, d))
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

#[cfg(feature = "native-metadata")]
pub(crate) fn normalize_nominal_scopes(context: &Module, source: &Module) -> Result<Module, Fault> {
    normalize_module_profile(context, source, true)
}

fn normalize_module_profile(
    context: &Module,
    source: &Module,
    preserve_array_views: bool,
) -> Result<Module, Fault> {
    let context = normalization_context(context, preserve_array_views)?;
    let mut result = source.clone();
    normalize_header(&context, &mut result, preserve_array_views)?;
    for function in &mut result.functions {
        *function = normalize_function(&context, function, preserve_array_views)?;
    }
    Ok(result)
}

fn normalization_context(
    context: &Module,
    preserve_array_views: bool,
) -> Result<std::borrow::Cow<'_, Module>, Fault> {
    // Constructed composition validation walks the context's inherited types.
    // Bind that ancestry first, rather than observing the source image's scoped
    // bases while another declaration is being normalized. Keep the caller's
    // context immutable and avoid cloning it when ancestry is already bound.
    let ancestry = context
        .types
        .iter()
        .map(|definition| {
            let base = definition
                .base
                .as_ref()
                .map(|ty| normalize_type_profile(context, ty, preserve_array_views))
                .transpose()?;
            let implements = definition
                .implements
                .iter()
                .map(|ty| normalize_type_profile(context, ty, preserve_array_views))
                .collect::<Result<Vec<_>, Fault>>()?;
            Ok((base, implements))
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    let changed = context
        .types
        .iter()
        .zip(&ancestry)
        .any(|(definition, (base, implements))| {
            &definition.base != base || &definition.implements != implements
        });
    Ok(if changed {
        let mut bound = context.clone();
        for (definition, (base, implements)) in bound.types.iter_mut().zip(ancestry) {
            definition.base = base;
            definition.implements = implements;
        }
        std::borrow::Cow::Owned(bound)
    } else {
        std::borrow::Cow::Borrowed(context)
    })
}

fn normalize_header(
    context: &Module,
    result: &mut Module,
    preserve_array_views: bool,
) -> Result<(), Fault> {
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
    Ok(())
}

fn normalize_function(
    context: &Module,
    function: &crate::metadata::Function,
    preserve_array_views: bool,
) -> Result<crate::metadata::Function, Fault> {
    let mut row =
        function.map_types(|ty| normalize_type_profile(context, ty, preserve_array_views))?;
    attributes(context, &mut row.custom_attributes, preserve_array_views)?;
    Ok(row)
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

#[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
pub(crate) fn validate_source_rows(
    linked: &Module,
    source: &Module,
    mode: &str,
) -> Result<(), Fault> {
    use crate::framework_facts::RowMeter;
    use crate::metadata::Function;
    enum Row<'a> {
        Input(&'a Function),
        Normalized(Box<Function>),
    }
    impl Row<'_> {
        fn get(&self) -> &Function {
            match self {
                Self::Input(f) => f,
                Self::Normalized(f) => f,
            }
        }
    }

    // A conservative identity projection. Types with contextual rewriting or
    // value restrictions go through the ordinary normalizer, including its errors.
    fn fixed(ty: &Type, depth: usize) -> bool {
        if depth > 32 {
            return false;
        }
        match ty {
            Type::Scoped { .. }
            | Type::Tuple(_)
            | Type::Union(_)
            | Type::Intersection(_)
            | Type::FunctionReturn(_)
            | Type::Function(_) => false,
            Type::Constructed {
                definition,
                arguments,
            } => definition != "System.Array" && arguments.iter().all(|t| fixed(t, depth + 1)),
            Type::Array(t)
            | Type::ArrayRef(t)
            | Type::ByRef(t)
            | Type::ReadOnlyByRef(t)
            | Type::Ptr(t)
            | Type::InterfaceRef(t) => fixed(t, depth + 1),
            Type::Void
            | Type::Single
            | Type::Double
            | Type::Int32
            | Type::SByte
            | Type::Byte
            | Type::Int16
            | Type::UInt16
            | Type::Char
            | Type::UInt32
            | Type::Int64
            | Type::UInt64
            | Type::IntPtr
            | Type::UIntPtr
            | Type::Boolean
            | Type::String
            | Type::Value
            | Type::RuntimeTypeHandle
            | Type::Named(_)
            | Type::TypeParameter(_)
            | Type::SelfType
            | Type::MethodTypeParameter(_) => true,
        }
    }

    let meter = || RowMeter::start();
    let record = |m: RowMeter, phase| m.end(&source.name, phase);
    let elapsed = meter();
    let context = normalization_context(linked, false)?;
    record(elapsed, "ancestry");
    let borrow = mode == "borrow" || mode == "audit";
    let elapsed = meter();
    let mut header = if borrow {
        Module {
            functions: Vec::new(),
            types: source.types.clone(),
            assemblies: source.assemblies.clone(),
            name: source.name.clone(),
            format: source.format,
            revision: source.revision.clone(),
            references: source.references.clone(),
            entry: source.entry.clone(),
            native_descriptors: Vec::new(),
            friend_access: Default::default(),
            object_root: source.object_root.clone(),
        }
    } else {
        source.clone()
    };
    record(elapsed, "clone");
    let elapsed = meter();
    normalize_header(&context, &mut header, false)?;
    record(elapsed, "header");
    let elapsed = meter();
    let detail = std::env::var_os("NEOCLR_SOURCE_DETAIL").is_some();
    let clone_scope = crate::framework_facts::CloneScope::begin(detail);
    let mut rows = Vec::new();
    let mut borrowed = 0;
    if borrow {
        rows.reserve_exact(source.functions.len());
        for f in &source.functions {
            let mut identity = f.function_type.is_none() && f.custom_attributes.is_empty();
            if identity {
                f.visit_type_uses(|ty, _| {
                    identity &= fixed(ty, 0);
                    Ok(())
                })?;
            }
            if identity {
                if mode == "audit" {
                    assert_eq!(
                        serde_json::to_vec(f).unwrap(),
                        serde_json::to_vec(&normalize_function(&context, f, false)?).unwrap()
                    );
                }
                rows.push(Row::Input(f));
                borrowed += 1;
            } else {
                rows.push(Row::Normalized(Box::new(normalize_function(
                    &context, f, false,
                )?)));
            }
        }
    } else {
        for f in &mut header.functions {
            *f = normalize_function(&context, f, false)?;
        }
    }
    drop(clone_scope);
    record(elapsed, "functions");
    drop(context);
    eprintln!(
        "SOURCE_ROWS {} {} {} {}",
        source.name,
        source.functions.len(),
        borrowed,
        source.references.is_some()
    );
    let elapsed = meter();
    crate::framework_facts::detail(detail);
    use crate::framework_facts::IdentityPolicy;
    let policy = match std::env::var("NEOCLR_REFERENCE_IDENTITY").as_deref() {
        Ok("project") => IdentityPolicy::Project,
        Ok("audit") => IdentityPolicy::Audit,
        Err(_) if std::env::var_os("NEOCLR_DEMAND_ASYNC_ENTRY").is_some() => {
            IdentityPolicy::Project
        }
        _ => IdentityPolicy::Full,
    };
    let validation = crate::framework_facts::with_identity_policy(policy, &source.name, || {
        if borrow {
            crate::runtime_lookup::with_module(linked, || {
                crate::references::validate_rows(linked, &header, rows.iter().map(Row::get))
            })
        } else {
            crate::references::validate_uses(linked, &header)
        }
    });
    if detail {
        crate::framework_facts::finish_resolution(&source.name);
    }
    validation?;
    record(elapsed, "references");
    let elapsed = meter();
    drop(rows);
    drop(header);
    record(elapsed, "release");
    Ok(())
}

#[cfg(all(test, feature = "experimental-framework-facts", target_os = "macos"))]
mod source_row_tests {
    use super::*;

    #[test]
    fn later_scope_fault_precedes_earlier_missing_call() {
        let mut source = crate::assembler::parse_module(
            ".module App\n.references ()\n.function First() -> Int32\ncall Missing()\nret\n.end\n.function Last() -> Int32\nldc.i4 1\nret\n.end",
        ).unwrap();
        source.functions[1].returns = Type::Scoped {
            module: "Nonexistent".into(),
            name: "MissingOwner".into(),
            arguments: vec![],
        };
        let expected = normalize_module(&source, &source).unwrap_err();
        assert!(expected.message.contains("unknown scoped type"));
        for mode in ["control", "borrow"] {
            let error = validate_source_rows(&source, &source, mode).unwrap_err();
            assert_eq!(error.message, expected.message);
        }
    }
}
