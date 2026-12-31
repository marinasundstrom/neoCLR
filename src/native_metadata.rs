//! Unstable build-time bridge for the in-repository native compiler experiment.
//! Produces trusted snapshot recipes through the same metadata queries as the VM.
//! It does not invoke user code or grant executable reflection rights.
use crate::{Fault, Limits, Module, Value, metadata::Type};

/// Normalize scoped type uses against definition identities in an explicit context.
/// This is a compiler projection after original load-set verification, not a
/// substitute for reference, accessibility, ancestry or body verification.
/// Returns a copy; source artifacts and definition identities remain unchanged.
/// Preserves nominal Array<T> views for the compiler's existing array projection.
pub fn normalize_scoped_types(context: &Module, source: &Module) -> Result<Module, Fault> {
    crate::scope::normalize_nominal_scopes(context, source)
}

/// Use the runtime's relationship rules before native identity lowering.
pub fn assignable(module: &Module, source: &Type, target: &Type) -> Result<bool, Fault> {
    crate::type_relationships::assignable(module, source, target)
}

pub use crate::reflection_members::{field_signature, supported_field_value};
pub use crate::reflection_members::{has_boxed_view, supports_boxed_method};
pub use crate::reflection_properties::supported_property_value;

/// Diagnostic-only typed stack analysis of a caller in a partial projection.
#[doc(hidden)]
pub fn inspect_frontier_caller(module: &Module, index: usize) -> Result<usize, Fault> {
    let caller = module.functions.get(index).ok_or_else(|| Fault::new("invalid caller index"))?;
    crate::verifier::instruction_effects(module, caller)
        .map(|effects| effects.iter().flatten().count())
}

/// Typed stack and argument-flow verification before private JIT publication.
#[doc(hidden)]
pub fn verify_jit_body(module: &Module, function: &crate::metadata::Function) -> Result<(), Fault> {
    crate::verifier::instruction_effects(module, function).map(|_| ())
}

/// Whether constructor overload resolution considers this declaration.
pub fn constructor_search_candidate(
    module: &Module,
    owner: &Type,
    f: &crate::metadata::Function,
) -> bool {
    crate::reflection_members::search_candidate(module, owner, f)
}

/// Check the reflected signature and visibility before emitting a native invocation adapter.
pub fn invocation_status(
    module: &Module,
    owner: &Type,
    f: &crate::metadata::Function,
    constructor: bool,
) -> i32 {
    crate::reflection_members::candidate_status(module, owner, f, constructor)
}

/// Return transitive interface views using the runtime's Self and owner substitutions.
/// Interface declarations may still contain symbolic Self; concrete owners do not.
pub fn interface_views(module: &Module, owner: &Type) -> Result<Vec<Type>, Fault> {
    crate::interfaces::closure(module, owner)
}

/// Strict ancestry shares the interpreter's definition and implicit Object root.
pub fn subclass(module: &Module, source: &Type, target: &Type) -> Result<bool, Fault> {
    crate::type_relationships::subclass(module, source, target)
}

/// Return the logical property snapshot recipe, before runtime allocation.
pub fn properties(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::Properties.invoke_profile(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(crate::type_identity::describe_loaded(
                module, owner,
            )?)),
            Value::Int32(60),
        ],
        &Limits::default(),
        true,
    )
}

/// Return all field or constructor descriptors, without executing initialization.
pub fn members(module: &Module, owner: &Type, constructors: bool) -> Result<Value, Fault> {
    let query = if constructors {
        crate::reflection::Query::Constructors
    } else {
        crate::reflection::Query::Fields
    };
    query.invoke_profile(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(crate::type_identity::describe_loaded(
                module, owner,
            )?)),
            Value::Int32(60),
        ],
        &Limits::default(),
        true,
    )
}

/// Get a source declaration's owner signature, without executable specialization.
pub fn definition_owner(
    module: &Module,
    identity: &crate::metadata::TypeDefId,
) -> Result<Type, Fault> {
    module
        .types
        .iter()
        .find(|d| d.definition.as_ref() == Some(identity))
        .map(|d| d.open_type())
        .ok_or_else(|| Fault::new("missing source declaration"))
}

/// Describe declared methods on an exact closed owner or its open definition.
/// Retention is descriptive only and does not select any callable body.
pub fn methods(module: &Module, owner: &Type) -> Result<(crate::TypeDescriptor, Value), Fault> {
    let declaration = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("method discovery requires a nominal owner"))?;
    let descriptor = if owner == &declaration.open_type() {
        crate::type_identity::describe_definition(module, declaration)?
    } else {
        crate::type_identity::describe_loaded(module, owner)?
    };
    let value = crate::reflection::Query::Methods.invoke_profile(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(descriptor.clone())),
            Value::Int32(60),
        ],
        &Limits::default(),
        true,
    )?;
    Ok((descriptor, value))
}

/// Return the optional logical element descriptor recipe.
pub fn element_type(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::ElementType.invoke_profile(
        module,
        &[Value::RuntimeTypeHandle(Box::new(
            crate::type_identity::describe_loaded(module, owner)?,
        ))],
        &Limits::default(),
        true,
    )
}

/// Return the optional nominal callable signature descriptor recipe.
pub fn callable_signature(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::CallableSignature.invoke_profile(
        module,
        &[Value::RuntimeTypeHandle(Box::new(
            crate::type_identity::describe_loaded(module, owner)?,
        ))],
        &Limits::default(),
        true,
    )
}

/// Query the verified fieldless ValueType ancestry contract, including private native root renaming.
/// The renamed root proof is compiler-owned and cannot be supplied in serialized metadata.
pub fn has_value_type_base(module: &Module, owner: &Type) -> bool {
    module
        .type_definition(owner)
        .is_some_and(|definition| crate::inheritance::has_value_type_root(module, definition))
}

/// Return the optional base descriptor using the same query as interpreted reflection.
pub fn base_type(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::BaseType.invoke_profile(
        module,
        &[Value::RuntimeTypeHandle(Box::new(
            crate::type_identity::describe_loaded(module, owner)?,
        ))],
        &Limits::default(),
        true,
    )
}

/// Return the optional declaring-type recipe using the interpreter's identity rules.
/// Native callers must explicitly retain the queried declaration; this grants no invocation.
pub fn declaring_type(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::DeclaringType.invoke_profile(
        module,
        &[Value::RuntimeTypeHandle(Box::new(
            crate::type_identity::describe_token(module, owner)?,
        ))],
        &Limits::default(),
        true,
    )
}

/// Return a retained nominal type's logical module descriptor recipe.
/// This unstable backend bridge adds no loading or callable execution capability.
pub fn type_module(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::Module.invoke_profile(
        module,
        &[Value::RuntimeTypeHandle(Box::new(
            crate::type_identity::describe_token(module, owner)?,
        ))],
        &Limits::default(),
        true,
    )
}

/// Return the owning assembly recipe after validating exact logical module ownership.
pub fn module_assembly(module: &Module, identity: &str, name: &str) -> Result<Value, Fault> {
    crate::assembly_info::Query::ModuleAssembly.invoke(
        module,
        &[Value::String(identity.into()), Value::String(name.into())],
        &Limits::default(),
    )
}

/// Return the simple name of an assembly in the loaded descriptive catalog.
pub fn assembly_name(module: &Module, identity: &str) -> Result<Value, Fault> {
    crate::assembly_info::Query::Name.invoke(
        module,
        &[Value::String(identity.into())],
        &Limits::default(),
    )
}

/// Return a complete explicit logical module catalog, including empty declarations.
/// Legacy namespace projections cannot establish completeness and are rejected.
pub fn assembly_modules(module: &Module, identity: &str) -> Result<Value, Fault> {
    if crate::assembly_info::lookup(module, identity)?
        .declaration_modules
        .is_none()
    {
        return Err(Fault::new(
            "native module catalog requires explicit declaration metadata",
        ));
    }
    crate::assembly_info::Query::Modules.invoke(
        module,
        &[Value::String(identity.into())],
        &Limits::default(),
    )
}

/// Describe all type definitions in an explicitly retained assembly catalog.
/// Includes open generic definitions; does not retain executable layouts or bodies.
pub fn assembly_types(module: &Module, identity: &str) -> Result<Value, Fault> {
    assembly_modules(module, identity)?;
    crate::assembly_info::Query::Types.invoke_profile(
        module,
        &[Value::String(identity.into())],
        &Limits::default(),
        true,
    )
}

/// Describe definitions in an exact assembly-local logical module, including empty ones.
/// Requires explicit module metadata and shares the interpreter's ownership checks.
pub fn module_types(module: &Module, identity: &str, name: &str) -> Result<Value, Fault> {
    assembly_modules(module, identity)?;
    crate::assembly_info::Query::ModuleTypes.invoke_profile(
        module,
        &[Value::String(identity.into()), Value::String(name.into())],
        &Limits::default(),
        true,
    )
}

/// Select free-function definition identities in metadata order, without invocation.
/// Requires an explicit assembly-local module catalog, not a legacy projection.
/// This unstable backend bridge grants no AOT body or attribute retention rights.
pub fn module_function_definitions(
    module: &Module,
    identity: &str,
    name: &str,
) -> Result<Vec<crate::metadata::MemberId>, Fault> {
    if crate::assembly_info::lookup(module, identity)?
        .declaration_modules
        .is_none()
    {
        return Err(Fault::new(
            "native module function discovery requires explicit declaration metadata",
        ));
    }
    crate::assembly_info::module_functions(module, identity, name)?
        .into_iter()
        .map(|function| {
            function
                .definition
                .clone()
                .ok_or_else(|| Fault::new("module function requires definition identity"))
        })
        .collect()
}

fn module_function<'a>(
    module: &'a Module,
    identity: &str,
    name: &str,
    definition: &crate::metadata::MemberId,
) -> Result<&'a crate::metadata::Function, Fault> {
    // Require the same explicit catalog and ambiguity checks as enumeration.
    if !module_function_definitions(module, identity, name)?.contains(definition) {
        return Err(Fault::new("function does not belong to assembly module"));
    }
    crate::assembly_info::module_functions(module, identity, name)?
        .into_iter()
        .find(|function| function.definition.as_ref() == Some(definition))
        .ok_or_else(|| Fault::new("missing module function definition"))
}

/// Describe an admitted module function without binding or executing it.
/// Open generic signatures retain declaration-owned parameter identities.
pub fn module_function_snapshot(
    module: &Module,
    identity: &str,
    name: &str,
    definition: &crate::metadata::MemberId,
) -> Result<Value, Fault> {
    crate::reflection::module_function_snapshot(
        module,
        module_function(module, identity, name, definition)?,
        true,
    )
}

/// Read method-level attribute data, without invoking constructors or test bodies.
pub fn module_function_attributes(
    module: &Module,
    identity: &str,
    name: &str,
    definition: &crate::metadata::MemberId,
) -> Result<Value, Fault> {
    crate::reflection::module_function_attributes(
        module,
        module_function(module, identity, name, definition)?,
        true,
    )
}

/// Snapshot method and ordinary parameter attributes by their source metadata token.
/// The named module must own the function; no attribute constructors are invoked.
pub fn module_function_attribute_snapshots(
    module: &Module,
    identity: &str,
    name: &str,
    definition: &crate::metadata::MemberId,
) -> Result<Vec<(i32, Value)>, Fault> {
    let target = module_function(module, identity, name, definition)?;
    let mut tokens = vec![crate::metadata_tokens::method(target)?];
    for index in 0..target.parameters.len() {
        tokens.push(crate::metadata_tokens::parameter(module, target, index)?);
    }
    tokens
        .into_iter()
        .map(|token| {
            crate::reflection::module_function_attributes_at(module, target, token, true)
                .map(|value| (token, value))
        })
        .collect()
}

/// Describe the assembly of a verified lexical caller, using the VM facade rules.
pub fn executing_assembly(
    module: &Module,
    facade: &crate::metadata::Function,
    caller: &crate::metadata::Function,
) -> Result<Value, Fault> {
    let identity =
        crate::assembly_info::executing_assembly(module, [facade, caller].into_iter())
            .ok_or_else(|| Fault::new("ExecutingAssembly requires source caller metadata"))?;
    crate::assembly_info::assembly_value(module, &identity)
}

/// Resolve a recipe handle to its source signature, without publishing native ordinals.
pub fn handle_type(module: &Module, handle: &crate::TypeDescriptor) -> Result<Type, Fault> {
    crate::reflection::from_identity(module, &handle.identity)
}

/// Emit a snapshot handle without giving closed types a second native identity.
/// Open declarations and their parameters use authenticated descriptive tokens.
pub fn snapshot_token(
    target: &mut Module,
    source: &Module,
    handle: &crate::TypeDescriptor,
) -> Result<crate::metadata::Instruction, Fault> {
    if !handle.identity.contains_generic_parameters() {
        return Ok(crate::metadata::Instruction::LoadTypeToken(handle_type(
            source, handle,
        )?));
    }
    let canonical = crate::type_identity::describe_identity(source, &handle.identity)?;
    if &canonical != handle {
        return Err(Fault::new(
            "snapshot descriptor does not match its source identity",
        ));
    }
    let index = if let Some(index) = target
        .native_descriptors
        .iter()
        .position(|d| d.identity == handle.identity)
    {
        index
    } else {
        target.native_descriptors.push(canonical);
        target.native_descriptors.len() - 1
    };
    Ok(crate::metadata::Instruction::LoadMetadataToken(
        u32::try_from(index).map_err(|_| Fault::new("metadata descriptor table overflow"))?,
    ))
}

/// Resolve the exact scoped runtime provider used by interpreter materialization.
pub fn provider(module: &Module, contract: &Type, fields: &[Value]) -> Result<Type, Fault> {
    crate::reflection_source::provider(module, contract, fields)
}

/// Resolve an inherited interface target using the VM's conformance anchor rules.
pub fn interface_implementation(
    module: &Module,
    concrete: &Type,
    contract: &crate::metadata::Function,
) -> Result<crate::metadata::Function, Fault> {
    let interface = contract
        .owner
        .as_ref()
        .ok_or_else(|| Fault::new("missing interface owner"))?;
    crate::interfaces::implementation(module, concrete, interface, contract)
}

/// Resolve a class virtual slot using the same ancestry rules as interpreted calls.
/// Returns a concrete inherited implementation or a fault for an invalid receiver/slot.
pub fn class_implementation(
    module: &Module,
    concrete: &Type,
    contract: &crate::metadata::Function,
) -> Result<crate::metadata::Function, Fault> {
    crate::inheritance::dispatch(module, concrete, contract)
}

/// Resolve closed generic argument handles using the interpreter's type identity.
pub fn generic_arguments(module: &Module, owner: &Type) -> Result<Vec<Type>, Fault> {
    crate::type_identity::describe_loaded(module, owner)?
        .generic_arguments
        .iter()
        .map(|handle| handle_type(module, handle))
        .collect()
}

/// Classify a scoped built-in collection and its ordinary concrete implementation.
pub fn collection_shape(
    module: &Module,
    service: &crate::metadata::Function,
    owner: &Type,
) -> Result<Option<(i32, Type, Type)>, Fault> {
    crate::reflection_collections::shape(module, service, owner)
}

/// Plan a call to source-owned generic collection code without executing it.
pub fn collection_plan(
    module: &Module,
    service: &crate::metadata::Function,
    owner: &Type,
    operation: u8,
) -> Result<crate::metadata::Function, Fault> {
    crate::reflection_collections::plan(module, service, owner, operation)
}

/// Validate the private collection service before generating any native dispatch.
pub fn validate_collection_service(
    module: &crate::Module,
    service: &crate::metadata::Function,
    operation: u8,
) -> Result<(), crate::Fault> {
    crate::reflection_collections::validate_service(module, service, operation)
}

/// Return declared custom-attribute data without constructing attribute instances.
pub fn custom_attributes(module: &Module, owner: &Type, token: i32) -> Result<Value, Fault> {
    crate::reflection::custom_attribute_snapshot(module, owner, token)
}

/// Return the original module-scoped metadata token, not a native layout ordinal.
pub fn type_token(module: &Module, owner: &Type) -> Result<i32, Fault> {
    let handle = crate::type_identity::describe_loaded(module, owner)?;
    crate::metadata_tokens::type_token(module, &handle.identity)
}

/// Return the same logical display name as TypeInfo.DisplayName for native lowering.
pub fn display_name(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::DisplayName.invoke_profile(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(crate::type_identity::describe_loaded(
                module, owner,
            )?)),
            Value::Int32(0),
        ],
        &Limits::default(),
        true,
    )
}

#[cfg(test)]
mod module_function_tests {
    use super::*;

    fn fixture() -> Module {
        let mut module = crate::assemble(
            r#"
.module Functions
.type IntegerMetadata
.end
.type StringMetadata
.end
.type UnitMetadata
.end
.type System.Introspection.CustomAttributeNamedArgument
.end
.type Marker
.field public Tag String
.method instance .ctor(String description) -> Void
fault "attribute constructor must not execute"
.end
.end
.function Probe(Int32 input) -> Int32
.custom instance Marker::.ctor(String) = [{"String":"a discovered test"}]
fault "test body must not execute"
.end
"#,
        )
        .unwrap();
        for (definition, name) in
            module
                .types
                .iter_mut()
                .zip(["System.Int32", "System.String", "System.Void"])
        {
            definition.name = name.into();
        }
        module
            .functions
            .iter_mut()
            .find(|f| f.owner.is_none())
            .unwrap()
            .namespace = "Example.Tests".into();
        module.assemblies =
            vec![serde_json::from_value(serde_json::json!({
            "name":"Package", "full_name":"Package", "modules":["Functions"], "references":[],
            "declaration_modules":{"version":1,"names":["", "Example.Tests", "Other"]}
        })).unwrap()];
        module
    }

    fn fields(value: &Value) -> &[Value] {
        let Value::Object { fields, .. } = value else {
            panic!("expected descriptor");
        };
        fields
    }

    #[test]
    fn value_type_ancestry_proof_survives_private_root_rename_but_not_serialization() {
        let mut module = crate::assemble(".module Core\n.type class abstract System.Object\n.end\n.type class abstract System.ValueType\n.extends System.Object\n.end\n.type Item\n.end\n").unwrap();
        module.types[2].base = Some(Type::from_name("System.ValueType"));
        let item = Type::from_name("Item");
        assert!(!has_value_type_base(&module, &item));
        retain_object_reference_root(&mut module.types[0]).unwrap();
        module.types[0].name = "$private_root".into();
        module.types[1].base = Some(Type::from_name("$private_root"));
        assert!(has_value_type_base(&module, &item));
        let copied: Module =
            serde_json::from_value(serde_json::to_value(&module).unwrap()).unwrap();
        assert!(!has_value_type_base(&copied, &item));
    }

    #[test]
    fn base_type_recipe_preserves_identity_and_absence() {
        let module = crate::assemble(
            ".module Bases\n.type Parent\n.end\n.type Child\n.extends Parent\n.end\n",
        )
        .unwrap();
        let result = base_type(&module, &Type::from_name("Child")).unwrap();
        assert_eq!(fields(&result)[0], Value::Boolean(true));
        assert_eq!(
            fields(&fields(&result)[1])[0],
            Value::RuntimeTypeHandle(Box::new(
                crate::type_identity::describe_loaded(&module, &Type::from_name("Parent")).unwrap()
            ))
        );
        assert_eq!(
            fields(&base_type(&module, &Type::from_name("Parent")).unwrap()),
            [Value::Boolean(false)]
        );
        assert!(base_type(&module, &Type::from_name("Missing")).is_err());
    }

    #[test]
    fn declaring_type_recipe_preserves_nested_identity_and_absent_owner() {
        let module = crate::assemble(".module Nested\n.type Outer\n.type Inner\n.end\n.end\n.type Other\n.type Inner\n.end\n.end\n").unwrap();
        for (nested, parent) in [("Outer.Inner", "Outer"), ("Other.Inner", "Other")] {
            let result = declaring_type(&module, &Type::Named(nested.into())).unwrap();
            assert_eq!(fields(&result)[0], Value::Boolean(true));
            let descriptor = &fields(&result)[1];
            assert_eq!(
                fields(descriptor)[0],
                Value::RuntimeTypeHandle(Box::new(
                    crate::type_identity::describe_loaded(&module, &Type::Named(parent.into()))
                        .unwrap()
                ))
            );
        }
        let result = declaring_type(&module, &Type::Named("Outer".into())).unwrap();
        assert_eq!(fields(&result), [Value::Boolean(false)]);
        assert!(declaring_type(&module, &Type::Named("Missing".into())).is_err());
    }

    #[test]
    fn ownerless_snapshot_preserves_signature_and_module_without_a_declaring_type() {
        let module = fixture();
        let ids = module_function_definitions(&module, "Package", "Example.Tests").unwrap();
        assert_eq!(ids.len(), 1);
        let snapshot =
            module_function_snapshot(&module, "Package", "Example.Tests", &ids[0]).unwrap();
        let values = fields(&snapshot);
        assert_eq!(values[0], Value::String("Probe".into()));
        assert!(matches!(values[1], Value::NullObjectReference(_)));
        assert_eq!(fields(&values[3])[0], Value::Boolean(true));
        assert_eq!(
            fields(&fields(&values[3])[1]),
            [
                Value::String("Package".into()),
                Value::String("Example.Tests".into())
            ]
        );
        assert_eq!(values[5], Value::Boolean(true)); // Static.
        let Value::Array { elements, .. } = &values[11] else {
            panic!("expected parameters");
        };
        assert_eq!(elements.len(), 1);
        let parameter = fields(&elements[0]);
        assert_eq!(parameter[0], Value::String("input".into()));
        assert_eq!(parameter[1], Value::Int32(0));
        assert_eq!(parameter[9], Value::Int32(4)); // Ownerless member identity.
        assert_eq!(fields(&parameter[7]), fields(&values[3]));
        assert!(module_function_snapshot(&module, "Package", "Other", &ids[0]).is_err());
    }

    #[test]
    fn module_attribute_recipes_preserve_descriptions_and_exclude_parameter_annotations() {
        let mut module = fixture();
        let index = module
            .functions
            .iter()
            .position(|f| f.owner.is_none())
            .unwrap();
        let id = module.functions[index].definition.clone().unwrap();
        module.functions[index].custom_attributes[0]
            .named_arguments
            .push(crate::metadata::CustomAttributeNamedArgument {
                name: "Tag".into(),
                is_field: true,
                value: crate::metadata::AttributeArgument::String(Some("named description".into())),
            });
        let mut parameter_attribute = module.functions[index].custom_attributes[0].clone();
        parameter_attribute.target_token = Some(0x08000001);
        module.functions[index]
            .custom_attributes
            .push(parameter_attribute);
        let parameter_token =
            crate::metadata_tokens::parameter(&module, &module.functions[index], 0).unwrap();
        module.functions[index]
            .custom_attributes
            .last_mut()
            .unwrap()
            .target_token = Some(parameter_token as u32);
        let snapshots =
            module_function_attribute_snapshots(&module, "Package", "Example.Tests", &id).unwrap();
        assert_eq!(snapshots.len(), 2);
        let parameter = &snapshots
            .iter()
            .find(|(token, _)| *token == parameter_token)
            .unwrap()
            .1;
        let Value::Array { elements, .. } = parameter else {
            panic!("expected parameter attributes")
        };
        assert_eq!(elements.len(), 1);
        let selected = crate::assembly_info::Query::ModuleMemberAttributes
            .invoke_profile(
                &module,
                &[
                    Value::String("Package".into()),
                    Value::String("Example.Tests".into()),
                    Value::Int32(parameter_token),
                ],
                &crate::Limits::default(),
                true,
            )
            .unwrap();
        assert_eq!(&selected, parameter);
        assert!(
            crate::assembly_info::Query::ModuleMemberAttributes
                .invoke_profile(
                    &module,
                    &[
                        Value::String("Package".into()),
                        Value::String("Example.Tests".into()),
                        Value::Int32(-1)
                    ],
                    &crate::Limits::default(),
                    true
                )
                .is_err()
        );
        let result = module_function_attributes(&module, "Package", "Example.Tests", &id).unwrap();
        let Value::Array { elements, .. } = result else {
            panic!("expected attributes");
        };
        assert_eq!(elements.len(), 1);
        let Value::Array {
            elements: arguments,
            ..
        } = &fields(&elements[0])[2]
        else {
            panic!("expected arguments");
        };
        assert_eq!(
            fields(&arguments[0])[1],
            Value::Erased(Box::new(Value::String("a discovered test".into())))
        );
        let Value::Array {
            elements: named, ..
        } = &fields(&elements[0])[3]
        else {
            panic!("expected named arguments");
        };
        assert_eq!(named.len(), 1);
        assert_eq!(fields(&named[0])[0], Value::String("Tag".into()));
        module.functions[index].generic_parameters = vec![Some("T".into())];
        module.functions[index].parameters[0] = Type::MethodTypeParameter(0);
        module.functions[index].returns = Type::MethodTypeParameter(0);
        let snapshot = module_function_snapshot(&module, "Package", "Example.Tests", &id).unwrap();
        assert_eq!(
            &fields(&snapshot)[16..19],
            &[
                Value::Boolean(true),
                Value::Boolean(true),
                Value::Boolean(true)
            ]
        );
        // Attribute discovery does not depend on signature closedness.
        assert!(module_function_attributes(&module, "Package", "Example.Tests", &id).is_ok());
    }
    #[test]
    fn fields_and_initializer_are_descriptive_and_keep_distinct_tokens() {
        let mut source = fixture();
        let owner = Type::from_name("Marker");
        let d = source
            .types
            .iter_mut()
            .find(|d| d.name == "Marker")
            .unwrap();
        d.static_fields = serde_json::from_value(serde_json::json!([
            {"name":"Answer", "ty":"Int32", "readonly":true}
        ]))
        .unwrap();
        d.literal_fields = serde_json::from_value(serde_json::json!([
            {"name":"Literal", "value":42, "visibility":"public"}
        ]))
        .unwrap();
        let mut initializer = source
            .functions
            .iter()
            .find(|f| f.owner.as_ref() == Some(&owner))
            .unwrap()
            .clone();
        initializer.name = "Marker..cctor".into();
        initializer.instance = false;
        initializer.visibility = crate::metadata::Visibility::Private;
        initializer.parameters.clear();
        initializer.definition.as_mut().unwrap().index += 100;
        source.functions.push(initializer);
        let Value::Array { elements, .. } = members(&source, &owner, false).unwrap() else {
            panic!()
        };
        assert_eq!(elements.len(), 3);
        let tokens: Vec<_> = elements.iter().map(|f| fields(f)[2].clone()).collect();
        assert_ne!(tokens[0], tokens[1]);
        assert_ne!(tokens[1], tokens[2]);
        let readonly = fields(&elements[1]);
        assert_eq!(readonly[8], Value::Boolean(true));
        assert_eq!(readonly[10], Value::Boolean(true));
        let literal = fields(&elements[2]);
        assert_eq!(literal[11], Value::Boolean(true));
        assert_eq!(literal[12], Value::Erased(Box::new(Value::Int32(42))));
        let Value::Array { elements, .. } = members(&source, &owner, true).unwrap() else {
            panic!()
        };
        assert_eq!(elements.len(), 2);
        let Value::Object { ty, .. } = &elements[1] else {
            panic!()
        };
        assert_eq!(*ty, Type::from_name("System.Introspection.ConstructorInfo"));
        let methods = crate::reflection::Query::Methods
            .invoke_profile(
                &source,
                &[
                    Value::RuntimeTypeHandle(Box::new(
                        crate::type_identity::describe_loaded(&source, &owner).unwrap(),
                    )),
                    Value::Int32(60),
                ],
                &Limits::default(),
                true,
            )
            .unwrap();
        let Value::Array { elements, .. } = methods else {
            panic!()
        };
        assert!(
            elements.is_empty(),
            "instance and static constructors must not become methods"
        );
    }
}

/// Retain a verified interface's source identity in a private native compiler shape.
/// These facts are in-memory compiler IR, not serialized metadata or new inheritance.
pub fn retain_interface_shape(
    target: &mut crate::metadata::TypeDef,
    source: &Module,
    index: usize,
    arguments: Vec<Type>,
) -> Result<(), Fault> {
    let original = source
        .types
        .get(index)
        .ok_or_else(|| Fault::new("missing source interface"))?;
    if original.representation != crate::metadata::Representation::Interface
        || !original
            .generic_variance
            .iter()
            .any(|v| *v != crate::metadata::Variance::Invariant)
    {
        return Ok(());
    }
    if arguments.len() != original.generic_parameters.len() {
        return Err(Fault::new("native interface argument arity mismatch"));
    }
    target.native_interface = Some(crate::variance::NativeInterface {
        source: original
            .definition
            .clone()
            .unwrap_or(crate::metadata::TypeDefId {
                module: source.name.clone(),
                revision: source.revision.clone(),
                index: index as u32,
            }),
        arguments,
        annotations: original.generic_variance.clone(),
    });
    Ok(())
}

/// Retain verified intrinsic String conformance on a closed native interface shape.
/// Callers supply verified source IR and its original (unlowered) interface type.
pub fn retain_string_view(
    target: &mut crate::metadata::TypeDef,
    source: &Module,
    interface: &Type,
) {
    target.native_string_view = crate::interfaces::interface_definition(source, interface).is_ok()
        && crate::interfaces::ensure_reference_implementation(source, &Type::String, interface)
            .is_ok();
}

/// Retain a verified array backing's closed element in private compiler IR.
/// This records nominal conformance, not a new array layout or element conversion.
pub fn retain_array_shape(
    target: &mut crate::metadata::TypeDef,
    source: &Module,
    index: usize,
    arguments: &[Type],
) -> Result<(), Fault> {
    let original = source
        .types
        .get(index)
        .ok_or_else(|| Fault::new("missing source array backing"))?;
    if !source
        .array_backing()
        .is_some_and(|backing| std::ptr::eq(backing, original))
    {
        return Ok(());
    }
    if arguments.len() != 1 || original.generic_parameters.len() != 1 || !original.is_reference_type
    {
        return Err(Fault::new(
            "native array proof requires a verified unary reference backing",
        ));
    }
    target.native_array_element = Some(arguments[0].clone());
    Ok(())
}
/// Retain the element of an opaque memory view before native specialization erases
/// its generic parameters. The source must be verified IR; this private fact grants
/// no native layout, construction, conversion or execution rights.
pub fn retain_memory_view_shape(
    target: &mut crate::metadata::TypeDef,
    source: &Module,
    index: usize,
    arguments: &[Type],
) -> Result<(), Fault> {
    let original = source
        .types
        .get(index)
        .ok_or_else(|| Fault::new("missing source memory view"))?;
    let Some(kind) = original.memory_view else {
        return Ok(());
    };
    crate::memory_view_contract::validate(source)?;
    if arguments.len() != 1 || target.memory_view != Some(kind) {
        return Err(Fault::new(
            "native memory-view proof requires matching kind and one element",
        ));
    }
    target.native_memory_view_element = Some(arguments[0].clone());
    Ok(())
}

/// Exact element dependency retained in a private specialized memory-view shape.
/// Absent on ordinary source metadata and after serialization. This is compiler
/// bookkeeping, not an executable ABI or a public guest reflection contract.
pub fn memory_view_element(definition: &crate::metadata::TypeDef) -> Option<&Type> {
    definition.native_memory_view_element.as_ref()
}

/// Preserve a variant contract slot across closed owner specialization.
pub fn retain_interface_slot(
    target: &mut crate::metadata::Function,
    source: &Module,
    index: usize,
) {
    let original = &source.functions[index];
    if original
        .owner
        .as_ref()
        .is_some_and(|owner| interface_has_variance(source, owner))
    {
        target.native_interface_slot = Some(original.definition.clone().unwrap_or(
            crate::metadata::MemberId {
                module: source.name.clone(),
                revision: source.revision.clone(),
                index: index as u32,
            },
        ));
    }
}

/// Whether a source or private specialized interface carries declared variance.
pub fn interface_has_variance(module: &Module, interface: &Type) -> bool {
    module.type_definition(interface).is_some_and(|definition| {
        definition.native_interface.is_some()
            || definition
                .generic_variance
                .iter()
                .any(|v| *v != crate::metadata::Variance::Invariant)
    })
}

/// Resolve the declared interface view used to satisfy a reference conversion.
pub fn interface_view(module: &Module, source: &Type, target: &Type) -> Result<Type, Fault> {
    crate::variance::implemented_view(module, source, target)
}

/// Validate a closed method category, nominal class or structural bound using ordinary runtime constraints.
/// Requires linked type metadata; native specialization must not erase an open proof.
pub fn validate_method_constraint(
    module: &Module,
    concrete: &Type,
    constraint: &crate::metadata::ConstraintKind,
) -> Result<(), Fault> {
    use crate::metadata::{ConstraintKind, GenericConstraint};
    let supported_class = if let ConstraintKind::TypeBound(bound) = constraint {
        !crate::constraints::symbolic(bound)
            && module.type_definition(bound).is_some_and(|owner| {
                owner.is_reference_type
                    && owner.representation == crate::metadata::Representation::Record
                    && owner.generic_parameters.is_empty()
            })
    } else {
        false
    };
    let supported_structural = if let ConstraintKind::TypeBound(bound) = constraint {
        if crate::compositions::is_compound(bound) && !crate::constraints::symbolic(bound) {
            crate::compositions::validate(module, bound)?;
            true
        } else {
            false
        }
    } else {
        false
    };
    if !(supported_class
        || supported_structural
        || matches!(
            constraint,
            ConstraintKind::ReferenceType
                | ConstraintKind::ValueType
                | ConstraintKind::DefaultConstructor
                | ConstraintKind::FunctionType
        ))
        || crate::constraints::symbolic(concrete)
    {
        return Err(Fault::new(
            "method specialization requires a closed supported constraint argument",
        ));
    }
    crate::vm::check_type(concrete, module)?;
    crate::constraints::check(
        module,
        &[GenericConstraint {
            parameter: 0,
            kind: constraint.clone(),
        }],
        core::slice::from_ref(concrete),
    )
}

/// Validate an exact closed nominal interface bound before native specialization.
/// Requires complete linked metadata; structural matching and variant conversions do not qualify.
/// Self contracts must be declared for this implementing type, including exact member signatures.
pub fn validate_self_interface_bound(
    module: &Module,
    concrete: &Type,
    interface: &Type,
) -> Result<(), Fault> {
    if crate::constraints::symbolic(concrete) || crate::constraints::symbolic(interface) {
        return Err(Fault::new("interface specialization requires closed types"));
    }
    crate::vm::check_type(concrete, module)?;
    crate::vm::check_type(interface, module)?;
    crate::interfaces::ensure_implementation(module, concrete, interface)?;
    if !crate::interfaces::satisfies_self_bound(module, concrete, interface)? {
        return Err(Fault::new(
            "interface specialization requires exact Self conformance",
        ));
    }
    Ok(())
}

/// Resolve a closed static Self contract to its nominal implementation for code generation.
/// This does not execute code; instance and borrowed receiver adaptation remain unsupported here.
pub fn resolve_static_self_call(
    module: &Module,
    concrete: &Type,
    target: &crate::metadata::FunctionRef,
) -> Result<crate::metadata::Function, Fault> {
    if crate::constraints::symbolic(concrete) || target.instance {
        return Err(Fault::new(
            "static Self specialization requires a closed implementing type",
        ));
    }
    resolve_self_call(module, concrete, target)
}

/// Resolve a closed nominal constrained call, preserving the implementation's receiver mode.
/// Code generation must retain a borrowed value receiver or load a reference receiver;
/// virtual reference implementations still require ordinary virtual dispatch.
pub fn resolve_self_call(
    module: &Module,
    concrete: &Type,
    target: &crate::metadata::FunctionRef,
) -> Result<crate::metadata::Function, Fault> {
    if crate::constraints::symbolic(concrete) {
        return Err(Fault::new(
            "Self specialization requires a closed implementing type",
        ));
    }
    let contract = crate::vm::resolve(module, target)?;
    let interface = contract
        .owner
        .as_ref()
        .ok_or_else(|| Fault::new("Self contract requires an owner"))?;
    validate_self_interface_bound(module, concrete, interface)?;
    crate::self_types::implementation(module, concrete, target)
}

/// Closed contract peers needed to preserve a specialized interface slot.
pub fn interface_slot_peers(module: &Module, function: &crate::metadata::Function) -> Vec<usize> {
    let Some(slot) = &function.native_interface_slot else {
        return vec![];
    };
    module
        .functions
        .iter()
        .enumerate()
        .filter_map(|(i, f)| (f.native_interface_slot.as_ref() == Some(slot)).then_some(i))
        .collect()
}

/// Type dependencies of the private native interface proof.
pub fn interface_shape_arguments(definition: &crate::metadata::TypeDef) -> &[Type] {
    definition
        .native_interface
        .as_ref()
        .map(|shape| shape.arguments.as_slice())
        .unwrap_or(&[])
}

/// Preserve the verified Object root's reference role before its private native rename.
/// This flag is compiler-owned and cannot be supplied by serialized applications.
pub fn retain_object_reference_root(
    definition: &mut crate::metadata::TypeDef,
) -> Result<(), Fault> {
    if definition.name != "System.Object"
        || !definition.is_reference_type
        || !definition.generic_parameters.is_empty()
    {
        return Err(Fault::new(
            "native Object proof requires the verified nongeneric reference root",
        ));
    }
    definition.native_object_root = true;
    Ok(())
}

/// Preserve private variance, memory-view and reference-root facts across a row-preserving compiler rewrite.
/// The mapper must perform the same type renaming as the rewrite. Serialized input
/// cannot supply these facts; the original must be verified compiler IR.
pub fn restore_interface_proofs(
    target: &mut Module,
    original: &Module,
    map_type: impl Fn(&Type) -> Result<Type, String>,
) -> Result<(), Fault> {
    if target.types.len() != original.types.len()
        || target.functions.len() != original.functions.len()
    {
        return Err(Fault::new(
            "variance proof restoration requires identical rows",
        ));
    }
    for (target, original) in target.types.iter_mut().zip(&original.types) {
        target.native_object_root = original.native_object_root;
        target.native_string_view = original.native_string_view;
        target.native_access_definition = original.native_access_definition.clone();
        target.native_array_element = original
            .native_array_element
            .as_ref()
            .map(&map_type)
            .transpose()
            .map_err(Fault::new)?;
        target.native_memory_view_element = original
            .native_memory_view_element
            .as_ref()
            .map(&map_type)
            .transpose()
            .map_err(Fault::new)?;
        target.native_interface = original.native_interface.clone();
        if let Some(shape) = &mut target.native_interface {
            shape.arguments = shape
                .arguments
                .iter()
                .map(&map_type)
                .collect::<Result<_, _>>()
                .map_err(Fault::new)?;
        }
    }
    for (target, original) in target.functions.iter_mut().zip(&original.functions) {
        // A row-preserving rename keeps the generated invocation adapter's private
        // payload access. This capability is never read from serialized input.
        target.projects_callable_binding = original.projects_callable_binding;
        target.identity_descriptor = original.identity_descriptor;
        target.jit_declaration = original.jit_declaration;
        target.native_interface_slot = original.native_interface_slot.clone();
    }
    Ok(())
}

/// Retain a descriptive open definition or one of its owner-bound parameters.
/// This trusted compiler bridge grants no executable layout or invocation rights.
pub fn retain_definition_token(
    target: &mut Module,
    source: &Module,
    definition: &crate::metadata::TypeDefId,
    parameter: Option<u16>,
) -> Result<crate::metadata::Instruction, Fault> {
    let declaration = source
        .types
        .iter()
        .find(|d| d.definition.as_ref() == Some(definition))
        .ok_or_else(|| Fault::new("unknown metadata token definition"))?;
    if declaration.generic_parameters.is_empty() {
        return Err(Fault::new(
            "descriptive token requires an open generic definition",
        ));
    }
    let mut value = crate::type_identity::describe_definition(source, declaration)?;
    if let Some(index) = parameter {
        value = value
            .generic_arguments
            .get(index as usize)
            .cloned()
            .ok_or_else(|| Fault::new("generic parameter index out of range"))?;
    }
    let index = if let Some(index) = target
        .native_descriptors
        .iter()
        .position(|d| d.identity == value.identity)
    {
        index
    } else {
        target.native_descriptors.push(value);
        target.native_descriptors.len() - 1
    };
    Ok(crate::metadata::Instruction::LoadMetadataToken(
        u32::try_from(index).map_err(|_| Fault::new("metadata descriptor table overflow"))?,
    ))
}

/// Read a compiler-owned descriptor; serialized programs cannot supply this table.
pub fn descriptor(
    module: &Module,
    index: u32,
) -> Result<&crate::type_identity::TypeDescriptor, Fault> {
    crate::type_identity::retained_descriptor(module, index)
}

/// Preserve descriptive identity across a row-preserving private nominal rewrite.
/// Executable names may change; source descriptor identities must not change.
pub fn restore_descriptor_table(target: &mut Module, original: &Module) -> Result<(), Fault> {
    if target.types.len() != original.types.len()
        || target.functions.len() != original.functions.len()
    {
        return Err(Fault::new(
            "descriptor restoration requires a row-preserving rewrite",
        ));
    }
    target.native_descriptors = original.native_descriptors.clone();
    Ok(())
}

#[cfg(test)]
mod descriptor_token_tests {
    use super::*;
    use crate::metadata::Instruction as Op;
    use crate::type_identity::TypeIdentity;

    #[test]
    fn descriptor_tokens_preserve_owner_identity_and_reject_serialized_forgery() {
        let source = crate::assemble(".module Descriptors\n.entry Main\n.interface First<T>\n.variance out\n.end\n.interface Second<T>\n.end\n.type Plain\n.end\n.function Main() -> Int32\nldc.i4 42\nret\n.end\n").unwrap();
        let first = source.types[0].definition.as_ref().unwrap();
        let second = source.types[1].definition.as_ref().unwrap();
        let mut target = source.clone();
        let a = retain_definition_token(&mut target, &source, first, Some(0)).unwrap();
        let repeated = retain_definition_token(&mut target, &source, first, Some(0)).unwrap();
        let other = retain_definition_token(&mut target, &source, second, Some(0)).unwrap();
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&repeated).unwrap()
        );
        assert_ne!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&other).unwrap()
        );
        let Op::LoadMetadataToken(index) = a.clone() else {
            panic!("descriptive token")
        };
        let parameter = descriptor(&target, index).unwrap();
        assert_eq!(parameter.name, "T");
        assert_eq!(
            parameter.identity,
            TypeIdentity::GenericParameter {
                definition: first.clone(),
                index: 0
            }
        );
        let definition = retain_definition_token(&mut target, &source, first, None).unwrap();
        let Op::LoadMetadataToken(index) = definition else {
            panic!("definition token")
        };
        assert_eq!(
            descriptor(&target, index).unwrap().generic_arguments[0].identity,
            TypeIdentity::GenericParameter {
                definition: first.clone(),
                index: 0
            }
        );
        assert!(retain_definition_token(&mut target, &source, first, Some(1)).is_err());
        assert!(
            retain_definition_token(
                &mut target,
                &source,
                source.types[2].definition.as_ref().unwrap(),
                None
            )
            .is_err()
        );
        target.functions[0].body = vec![
            a,
            repeated,
            Op::Equal,
            Op::BranchFalse(6),
            Op::Int(42),
            Op::Return,
            Op::Int(1),
            Op::Return,
        ];
        let program = crate::LoadedProgram::new(&target).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(crate::Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let encoded = serde_json::to_value(&target).unwrap();
        assert!(encoded.get("native_descriptors").is_none());
        let decoded: Module = serde_json::from_value(encoded.clone()).unwrap();
        assert!(
            crate::LoadedProgram::new(&decoded)
                .and_then(|p| p.verify())
                .is_err()
        );
        let mut forged = encoded;
        forged["native_descriptors"] = serde_json::json!([]);
        assert!(serde_json::from_value::<Module>(forged).is_err());
    }
}

/// Evaluate a descriptive shape fact using the interpreter's source metadata rules.
pub fn descriptor_shape(
    module: &Module,
    descriptor: &crate::TypeDescriptor,
    selector: i32,
) -> Result<bool, Fault> {
    match crate::reflection::Query::Shape.invoke_profile(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(descriptor.clone())),
            Value::Int32(selector),
        ],
        &Limits::default(),
        true,
    )? {
        Value::Boolean(value) => Ok(value),
        _ => Err(Fault::new("invalid descriptor shape result")),
    }
}

/// Query full display names or namespaces using source descriptor identity.
pub fn descriptor_display_name(
    module: &Module,
    descriptor: &crate::TypeDescriptor,
    selector: i32,
) -> Result<String, Fault> {
    match crate::reflection::Query::DisplayName.invoke_profile(
        module,
        &[
            Value::RuntimeTypeHandle(Box::new(descriptor.clone())),
            Value::Int32(selector),
        ],
        &Limits::default(),
        true,
    )? {
        Value::String(value) => Ok(value.to_string()),
        _ => Err(Fault::new("invalid descriptor display name result")),
    }
}

/// Query the display name of an ordinary closed type without losing source identity.
pub fn type_display_name(module: &Module, owner: &Type, selector: i32) -> Result<String, Fault> {
    descriptor_display_name(
        module,
        &crate::type_identity::describe_loaded(module, owner)?,
        selector,
    )
}

/// Preserve source definition tokens; parameters have no TypeDef token.
pub fn descriptor_metadata_token(
    module: &Module,
    descriptor: &crate::TypeDescriptor,
) -> Result<i32, Fault> {
    crate::metadata_tokens::type_token(module, &descriptor.identity)
}

#[cfg(test)]
mod type_catalog_tests {
    use super::*;

    fn handles(value: Value) -> Vec<crate::TypeDescriptor> {
        let Value::Array { elements, .. } = value else {
            panic!("type array")
        };
        elements
            .into_iter()
            .map(|value| {
                let Value::Object { fields, ty } = value else {
                    panic!("type snapshot")
                };
                assert_eq!(ty, Type::Named("System.Introspection.TypeInfo".into()));
                let [Value::RuntimeTypeHandle(handle)] = fields.as_slice() else {
                    panic!("type handle")
                };
                (**handle).clone()
            })
            .collect()
    }

    #[test]
    fn discovery_preserves_open_definitions_and_exact_module_ownership() {
        let mut source = crate::assemble(".module Catalog\n.interface Example.Producer<T>\n.variance out\n.end\n.type Other.Plain\n.end\n").unwrap();
        source.assemblies = serde_json::from_value(serde_json::json!([
            {"name":"Package", "full_name":"Package, Version=1.0.0.0", "modules":["Catalog"], "references":[],
             "declaration_modules":{"version":1,"names":["Example","Other","Empty"]}},
            {"name":"Foreign", "full_name":"Foreign", "modules":["Foreign.dll"], "references":[],
             "declaration_modules":{"version":1,"names":["ForeignOnly"]}},
            {"name":"Legacy", "full_name":"Legacy", "modules":["Legacy.dll"], "references":[]}
        ])).unwrap();
        let identity = "Package, Version=1.0.0.0";
        let all = handles(assembly_types(&source, identity).unwrap());
        assert_eq!(all.len(), 2);
        for (actual, definition) in all.iter().zip(&source.types) {
            assert_eq!(
                *actual,
                crate::type_identity::describe_definition(&source, definition).unwrap()
            );
        }
        assert_eq!(all[0].generic_arguments.len(), 1);
        assert_eq!(all[0].generic_arguments[0].name, "T");
        assert!(descriptor_shape(&source, &all[0].generic_arguments[0], 18).unwrap());
        assert!(all[1].generic_arguments.is_empty());
        assert_eq!(
            handles(module_types(&source, identity, "Example").unwrap()),
            vec![all[0].clone()]
        );
        assert_eq!(
            handles(module_types(&source, identity, "Other").unwrap()),
            vec![all[1].clone()]
        );
        assert!(handles(module_types(&source, identity, "Empty").unwrap()).is_empty());
        assert!(handles(assembly_types(&source, "Foreign").unwrap()).is_empty());
        for bad in ["Package", "Missing", "Legacy"] {
            assert!(assembly_types(&source, bad).is_err());
        }
        assert!(module_types(&source, identity, "ForeignOnly").is_err());
        assert!(module_types(&source, identity, "Missing").is_err());
    }
}

/// Enum general-format masks in the same order and alias policy as the interpreter.
/// Build-time data only; no new guest reflection or formatting contract.
pub fn enum_format_candidates(
    info: &crate::metadata::EnumInfo,
) -> Vec<&crate::metadata::EnumMember> {
    crate::enums::format_candidates(info)
}

/// Resolve a generic view to its source-owned generic definition.
pub fn generic_definition(
    module: &Module,
    descriptor: &crate::TypeDescriptor,
) -> Result<crate::TypeDescriptor, Fault> {
    crate::type_identity::generic_definition(module, descriptor)
}

/// Resolve a closed semantic signature to its source-owned generic definition.
pub fn type_generic_definition(
    module: &Module,
    owner: &Type,
) -> Result<crate::TypeDescriptor, Fault> {
    generic_definition(
        module,
        &crate::type_identity::describe_loaded(module, owner)?,
    )
}

/// Apply an argument using shared generic identity and constraint validation.
pub fn apply_generic_argument(
    module: &Module,
    owner: &crate::TypeDescriptor,
    index: i32,
    argument: &crate::TypeDescriptor,
) -> Result<crate::TypeDescriptor, Fault> {
    crate::type_identity::apply_generic_argument(module, owner, index, argument)
}

/// Describe an already admitted semantic signature.
pub fn describe_type(module: &Module, owner: &Type) -> Result<crate::TypeDescriptor, Fault> {
    crate::type_identity::describe_loaded(module, owner)
}

/// Resolve an already verified bound function for native inspection planning.
pub fn function_target(
    module: &Module,
    target: &crate::metadata::FunctionRef,
) -> Result<crate::metadata::Function, Fault> {
    crate::vm::resolve(module, target)
}

/// Describe a bound managed target without invoking it or retaining its receiver.
pub fn function_snapshot(
    module: &Module,
    shape: &Type,
    target: &crate::metadata::Function,
) -> Result<Value, Fault> {
    crate::reflection::bound_function_shape(module, shape, target, &Limits::default())
}

/// Generate an exact enum conversion adapter for a validated private service.
pub fn enum_conversion_plan(
    module: &Module,
    service: &crate::metadata::Function,
    owner: &Type,
    create: bool,
) -> Result<crate::metadata::Function, Fault> {
    crate::reflection_enums::plan(module, service, owner, create)
}

/// Nominal case declaration snapshots; does not inspect or invoke union payload code.
pub fn union_cases(module: &Module, owner: &Type) -> Result<Value, Fault> {
    crate::reflection::Query::UnionCases.invoke_profile(module,
        &[Value::RuntimeTypeHandle(Box::new(crate::type_identity::describe_loaded(module, owner)?))],
        &Limits::default(), true)
}

#[cfg(test)]
mod scoped_projection_tests {
    use super::*;

    #[test]
    fn scoped_binding_preserves_nominal_array_views_and_checks_owner() {
        let context = crate::assemble(".module Scope\n.type class Cell\n.end\n").unwrap();
        let mut source = crate::assemble(
            ".module App\n.function Identity(Int32 item) -> Int32\nldarg item\nret\n.end\n",
        )
        .unwrap();
        let array = Type::Constructed {
            definition: "System.Array".into(),
            arguments: vec![Type::Scoped {
                module: "Scope".into(),
                name: "Cell".into(),
                arguments: vec![],
            }],
        };
        source.functions[0].parameters[0] = array.clone();
        source.functions[0].returns = array.clone();
        let projected = normalize_scoped_types(&context, &source).unwrap();
        let expected = Type::Constructed {
            definition: "System.Array".into(),
            arguments: vec![Type::Named("Cell".into())],
        };
        assert_eq!(projected.functions[0].parameters[0], expected);
        assert_eq!(projected.functions[0].returns, expected);
        assert_eq!(source.functions[0].parameters[0], array);
        source.functions[0].parameters[0] = Type::Scoped {
            module: "Wrong".into(),
            name: "Cell".into(),
            arguments: vec![],
        };
        assert!(normalize_scoped_types(&context, &source).is_err());
    }
}

/// Retain source declaration equality for private lexical access during
/// native specialization. The caller supplies verified source IR. This in-memory
/// proof does not equate runtime types or change their storage or constructor rights.
pub fn retain_declaration_access(
    target: &mut crate::metadata::TypeDef,
    source: &Module,
    index: usize,
) -> Result<(), Fault> {
    let original = source
        .types
        .get(index)
        .ok_or_else(|| Fault::new("missing source declaration"))?;
    target.native_access_definition = Some(original.definition.clone().unwrap_or(
        crate::metadata::TypeDefId {
            module: source.name.clone(),
            revision: source.revision.clone(),
            index: index as u32,
        },
    ));
    Ok(())
}

#[cfg(test)]
mod declaration_access_tests {
    #[test]
    fn nominal_rewrite_restores_callable_access_only_for_the_original_adapter() {
        let mut source = crate::assemble(
            ".module Callables\n.function Adapter() -> Int32\nldc.i4 1\nret\n.end\n.function Ordinary() -> Int32\nldc.i4 0\nret\n.end\n",
        ).unwrap();
        source.functions[0].projects_callable_binding = true;
        let encoded = serde_json::to_value(&source).unwrap();
        let mut rewritten: crate::Module = serde_json::from_value(encoded).unwrap();
        assert!(!rewritten.functions[0].projects_callable_binding);
        super::restore_interface_proofs(&mut rewritten, &source, |ty| Ok(ty.clone())).unwrap();
        assert!(rewritten.functions[0].projects_callable_binding);
        assert!(!rewritten.functions[1].projects_callable_binding);
    }

    #[test]
    fn native_declaration_access_proof_is_not_persisted() {
        let source = crate::assemble(".module AccessProof\n.type class Owner<T>\n.end\n").unwrap();
        let mut shape = source.types[0].clone();
        super::retain_declaration_access(&mut shape, &source, 0).unwrap();
        assert!(shape.native_access_definition.is_some());
        let serialized = serde_json::to_value(&shape).unwrap();
        assert!(serialized.get("native_access_definition").is_none());
        let mut forged = serialized.clone();
        forged["native_access_definition"] = serde_json::json!({"module":"Other", "index":0});
        assert!(serde_json::from_value::<crate::metadata::TypeDef>(forged).is_err());
        let restored: crate::metadata::TypeDef = serde_json::from_value(serialized).unwrap();
        assert!(restored.native_access_definition.is_none());
        let mut original = source.clone();
        original.types[0] = shape;
        let mut rewritten = source.clone();
        rewritten.types[0] = restored;
        super::restore_interface_proofs(&mut rewritten, &original, |ty| Ok(ty.clone())).unwrap();
        assert_eq!(
            rewritten.types[0].native_access_definition,
            original.types[0].native_access_definition
        );
    }
}
