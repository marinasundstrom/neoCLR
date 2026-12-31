//! Bounded explicit library load sets. Verify original module scopes before any
//! canonical projection; never let relocation authorize cross-module access.
use neoclr::metadata::{Instruction as Op, MemberId, Type, TypeDefId};
use serde_json::{Value, json};
type Error = Box<dyn std::error::Error>;

pub struct RuntimeContext {
    pub system: neoclr::Module,
    pub object_root: Option<TypeDefId>,
    pub reflection_roots: Option<Value>,
    pub compile_system: bool,
    pub bind_user_fault: bool,
    pub bind_console_read_byte: bool,
    pub bind_console_write_line: bool,
    pub bind_console_stream_output: bool,
    pub bind_cryptography: bool,
    pub bind_tls: bool,
    pub bind_int32_to_string: bool,
    pub bind_utf8_text: bool,
    pub bind_paths: bool,
    pub bind_file_output: bool,
    pub bind_file_input: bool,
    pub bind_storage: bool,
    pub bind_character_text: bool,
    pub bind_system_culture: bool,
    pub bind_environment_platform: bool,
    pub bind_child_process: bool,
    pub bind_time_zone_rules: bool,
    pub bind_integer_text: bool,
    pub bind_socket_listener: bool,
    pub bind_socket_accept: bool,
    pub bind_task_queue: bool,
    pub bind_socket_transfer: bool,
    pub bind_timers: bool,
    pub bind_file_watch: bool,
    pub bind_gc_collect: bool,
    pub bind_runtime_async: bool,
    pub bind_stack_trace: bool,
    pub bind_scheduler: bool,
    pub bind_socket_client: bool,
    pub reference_arena: bool,
}

// This bounds full input metadata, before reachability selection. Neo.Web with
// JSON localization catalogues already exceeds 8,192 input methods.
const MAX_LOAD_SET_FUNCTIONS: usize = 16384;
const MAX_LOAD_SET_TYPES: usize = 2048;

fn check_inventory_size(
    functions: usize,
    types: usize,
    includes_system: bool,
) -> Result<(), Error> {
    if functions > MAX_LOAD_SET_FUNCTIONS || types > MAX_LOAD_SET_TYPES {
        let scope = if includes_system {
            " including System"
        } else {
            ""
        };
        return Err(format!("load-set inventory{scope} exceeds AOT bounds: {functions}/{MAX_LOAD_SET_FUNCTIONS} methods, {types}/{MAX_LOAD_SET_TYPES} types").into());
    }
    Ok(())
}

// Before source identities are restored, selection rows refer to the expanded
// module. A closed nongeneric declaration keeps its joined source row. Require
// evidence that both specialization and selection actually processed that row.
fn reuse_selected_host_roots(
    joined: &neoclr::Module,
    processed_methods: &std::collections::HashSet<usize>,
    report: &mut Value,
    roots: &[usize],
) -> Result<bool, Error> {
    let functions = report["functions"].as_array().unwrap();
    let mut host_roots = Vec::with_capacity(roots.len());
    for &source in roots {
        if !processed_methods.contains(&source) {
            return Ok(false);
        }
        super::specialization::validate_host_root(joined, source)?;
        let Ok(i) = functions.binary_search_by_key(&(source as u64), |row| {
            row["sourceIndex"].as_u64().unwrap()
        }) else {
            return Ok(false);
        };
        let row = &functions[i];
        host_roots.push(super::selection::host_root_row(
            source,
            row["compiledIndex"].as_u64().unwrap() as usize,
            row["name"].as_str().unwrap(),
        ));
    }
    report["hostRoots"] = Value::Array(host_roots);
    Ok(true)
}

pub fn prepare(
    app: &neoclr::Module,
    dependencies: &[neoclr::Module],
    root: &str,
    context: Option<&RuntimeContext>,
) -> Result<(neoclr::Module, Value), Error> {
    prepare_with_admission(app, dependencies, root, context, None)
}

pub(crate) fn verified_inputs<'a>(
    app: &'a neoclr::Module, dependencies: &'a [neoclr::Module], root: &str,
    context: Option<&'a RuntimeContext>,
) -> Result<(neoclr::LoadedProgram, Vec<&'a neoclr::Module>, &'a neoclr::Module), Error> {
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    neoclr::framework_facts::start_validation();
    if dependencies.is_empty() {
        return Err("explicit load sets require at least one dependency".into());
    }
    if app.functions.iter().filter(|f| f.name == root).count() != 1 {
        return Err("load-set root must resolve uniquely inside the application".into());
    }
    let mut inputs: Vec<_> = std::iter::once(app).chain(dependencies).collect();
    check_inventory_size(
        inputs.iter().map(|m| m.functions.len()).sum(),
        inputs.iter().map(|m| m.types.len()).sum(),
        false,
    )?;
    for input in &inputs {
        super::selection::validate_source(input, true)?;
    }
    // This checks reference lists/revisions, source access, signatures, field access,
    // definite initialization and borrows in the ORIGINAL scopes, including all bodies.
    let system = if let Some(context) = context {
        super::selection::validate_source(&context.system, true)?;
        &context.system
    } else {
        neoclr::library::system().map_err(|e| e.to_string())?
    };
    let compile_system = context.is_some_and(|c| c.compile_system);
    if compile_system {
        inputs.push(system);
        check_inventory_size(
            inputs.iter().map(|m| m.functions.len()).sum(),
            inputs.iter().map(|m| m.types.len()).sum(),
            true,
        )?;
    }
    let program = if let Some(object_root) = context.and_then(|c| c.object_root.as_ref()) {
        neoclr::LoadedProgram::with_modules_and_object_root(app, system, dependencies, object_root)
    } else {
        neoclr::LoadedProgram::with_modules(app, system, dependencies)
    };
    let program = program.map_err(|e| e.to_string())?;
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    neoclr::framework_facts::verify(&program)?;
    #[cfg(not(all(target_os = "macos", feature = "experimental-framework-facts")))]
    program.verify().map_err(|e| e.to_string())?;
    Ok((program, inputs, system))
}

pub(crate) fn prepare_with_admission(
    app: &neoclr::Module, dependencies: &[neoclr::Module], root: &str,
    context: Option<&RuntimeContext>,
    admission: Option<&mut Option<crate::jit_admission::Blueprint>>,
) -> Result<(neoclr::Module, Value), Error> {
    let (program, inputs, system) = verified_inputs(app, dependencies, root, context)?;
    let compile_system = context.is_some_and(|c| c.compile_system);
    {
        // Release the original verified snapshot before constructing the native projection.
        let program = program;
        if admission.is_some() && std::env::var_os("NEOCLR_AUDIT_ENTRY_DECLARATIONS").is_some() {
            let facts = program.audit_jit_entry_declarations(app.functions.len(), "STARTING").map_err(|e| e.to_string())?;
            eprintln!("ENTRY_DECLARATIONS {facts}");
        }
    }

    let mut joined = app.clone();
    joined.format = inputs
        .iter()
        .map(|module| module.format)
        .max()
        .unwrap_or(app.format);
    joined.types.clear();
    joined.functions.clear();
    joined.assemblies.clear();
    joined.references = None;
    let mut methods = vec![];
    let mut types = vec![];
    for input in &inputs {
        for (i, _) in input.functions.iter().enumerate() {
            methods.push(MemberId {
                module: input.name.clone(),
                revision: input.revision.clone(),
                index: i as u32,
            });
        }
        for (i, ty) in input.types.iter().enumerate() {
            if ty.primitive_reference {
                continue;
            }
            types.push(TypeDefId {
                module: input.name.clone(),
                revision: input.revision.clone(),
                index: i as u32,
            });
        }
        joined.functions.extend(input.functions.iter().cloned());
        joined.types.extend(
            input
                .types
                .iter()
                .filter(|t| !t.primitive_reference)
                .cloned(),
        );
        for assembly in &input.assemblies {
            if joined
                .assemblies
                .iter()
                .any(|a| a.full_name == assembly.full_name)
            {
                return Err("library profile requires distinct source assemblies".into());
            }
            joined.assemblies.push(assembly.clone());
        }
    }
    // Keep original scope identities and property associations before relocation.
    let mut source_metadata = joined.clone();
    for (ty, id) in source_metadata.types.iter_mut().zip(&types) {
        ty.definition = Some(id.clone());
    }
    for (f, id) in source_metadata.functions.iter_mut().zip(&methods) {
        f.definition = Some(id.clone());
    }
    // Original verification above checked source scopes. Normalize through the
    // same checked binder as the interpreter before native matching/relocation;
    // a scoped TypeRef is not a different owner from its resolved definition.
    joined = neoclr::native_metadata::normalize_scoped_types(&source_metadata, &joined)
        .map_err(|e| e.to_string())?;
    source_metadata = neoclr::native_metadata::normalize_scoped_types(&source_metadata, &source_metadata)
        .map_err(|e| e.to_string())?;
    let method_id = |i| MemberId {
        module: app.name.clone(),
        revision: app.revision.clone(),
        index: i as u32,
    };
    let type_id = |i| TypeDefId {
        module: app.name.clone(),
        revision: app.revision.clone(),
        index: i as u32,
    };
    // LoadedProgram binds matching InternalCall declarations in the caller's
    // original module. Reproduce that narrow rule before flattening scopes;
    // otherwise a source-owned service and its seed declaration become ambiguous.
    // Original loading/verification above remains the authority for access/registry
    // checks. This does not grant general name-based calls a local preference.
    let local_services: Vec<_> = joined
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| f.is_internal_call())
        .map(|(i, f)| (i, f.clone()))
        .collect();
    for (i, function) in joined.functions.iter_mut().enumerate() {
        function.definition = Some(method_id(i));
        // Explicit mappings carry the same imported declaration identities as calls.
        // Resolve against the verified source catalog before flattening module IDs.
        for target in &mut function.interface_implementations {
            if target.import.is_some() {
                let resolved = neoclr::native_metadata::function_target(&source_metadata, target)
                    .map_err(|e| e.to_string())?;
                let id = resolved.definition.as_ref()
                    .ok_or("explicit mapping has no declaration identity")?;
                let index = methods.iter().position(|candidate| candidate == id)
                    .ok_or("explicit mapping targets an unsupplied definition")?;
                target.definition = Some(method_id(index));
                target.import = None;
            }
        }
        for op in &mut function.body {
            if let Op::Call(target)
            | Op::CallVirtual(target)
            | Op::Construct(target)
            | Op::BindFunction { target, .. } = op
            {
                if target.import.is_some() {
                    target.definition =
                        neoclr::native_metadata::function_target(&source_metadata, target)
                            .map_err(|e| e.to_string())?
                            .definition;
                    target.import = None;
                }
                if target.definition.is_none() {
                    let matches: Vec<_> = local_services
                        .iter()
                        .filter(|(index, f)| {
                            methods[*index].module == methods[i].module
                                && f.name == target.name
                                && f.owner == target.owner
                                && f.instance == target.instance
                                && f.parameters == target.parameters
                                && f.generic_parameters.is_empty()
                                && target.generic_arguments.is_empty()
                        })
                        .collect();
                    if let [candidate] = matches.as_slice() {
                        target.definition = Some(methods[candidate.0].clone());
                    }
                }
                if let Some(id) = &target.definition {
                    let i = methods
                        .iter()
                        .position(|candidate| candidate == id)
                        .ok_or("load-set call targets an unsupplied definition")?;
                    target.definition = Some(method_id(i));
                }
            }
        }
    }
    for (i, ty) in joined.types.iter_mut().enumerate() {
        ty.definition = Some(type_id(i));
        if let Some(owner) = &ty.declaring_type {
            let i = types
                .iter()
                .position(|candidate| candidate == owner)
                .ok_or("load-set type has an unsupplied lexical owner")?;
            ty.declaring_type = Some(type_id(i));
        }
    }
    // Retain the verified array-backing identity while canonicalizing the load set.
    for assembly in &mut joined.assemblies {
        if let Some(id) = &assembly.array_backing {
            let index = types
                .iter()
                .position(|candidate| candidate == id)
                .ok_or("array backing targets an unsupplied definition")?;
            assembly.array_backing = Some(type_id(index));
        }
    }
    // Use the existing checked binders to identify executable policy roots.
    // Metadata-only requests must not become analysis roots or invocation grants.
    let explicit_bodies = context
        .and_then(|c| c.reflection_roots.as_ref())
        .map(|policy| retained_analysis_bodies(&joined, &source_metadata, &types, &methods, policy))
        .transpose()?
        .unwrap_or_default();
    let mut dynamic_access =
        neoclr::dynamic_access::analyze_with_roots(&joined, root, &explicit_bodies)
            .map_err(|e| e.to_string())?;
    dynamic_access.diagnostics.extend(
        neoclr::dynamic_access::interface_contract_diagnostics(&source_metadata)
            .map_err(|e| e.to_string())?,
    );
    dynamic_access.diagnostics.extend(
        neoclr::dynamic_access::override_contract_diagnostics(&source_metadata)
            .map_err(|e| e.to_string())?,
    );
    // Definition-token operands describe metadata; they never instantiate an
    // executable generic type or consume the caller's type parameter scope.
    for fi in 0..joined.functions.len() {
        for oi in 0..joined.functions[fi].body.len() {
            let Op::LoadTypeToken(Type::Named(name)) = &joined.functions[fi].body[oi] else {
                continue;
            };
            let Some(declaration) = source_metadata
                .types
                .iter()
                .find(|d| &d.name == name && !d.generic_parameters.is_empty())
            else {
                continue;
            };
            let id = declaration
                .definition
                .as_ref()
                .ok_or("generic token has no source definition")?;
            joined.functions[fi].body[oi] = neoclr::native_metadata::retain_definition_token(
                &mut joined,
                &source_metadata,
                id,
                None,
            )
            .map_err(|e| e.to_string())?;
        }
    }
    let mut reflection_retention = context
        .and_then(|c| c.reflection_roots.as_ref())
        .map(|roots| {
            // Binding rewrites InternalCalls. Validate explicit input on a copy
            // when inferred roots still need merging, then bind the union once.
            let mut validation_input;
            let input = if dynamic_access.types.is_empty() {
                &mut joined
            } else {
                validation_input = joined.clone();
                &mut validation_input
            };
            super::reflection_construction::bind(input, &source_metadata, &types, &methods, roots)
        })
        .transpose()?;
    for diagnostic in &dynamic_access.diagnostics {
        eprintln!("warning: {diagnostic}");
    }
    if !dynamic_access.types.is_empty() {
        if !context.is_some_and(|c| c.compile_system && c.reference_arena) {
            return Err("DynamicallyAccessedMembers retention requires --compile-system and --reference-arena".into());
        }
        // The explicit policy was validated above before upgrading its shape.
        let mut policy = context
            .and_then(|c| c.reflection_roots.clone())
            .unwrap_or_else(|| json!({"schemaVersion":8,"types":[]}));
        if policy["schemaVersion"] != 9 {
            policy["schemaVersion"] = json!(8);
        }
        for key in [
            "moduleCatalogs",
            "moduleFunctions",
            "typeCatalogs",
            "methodTypes",
        ] {
            if policy.get(key).is_none() {
                policy[key] = json!([]);
            }
        }
        let rows = policy["types"].as_array_mut().unwrap();
        for row in rows.iter_mut() {
            for key in [
                "properties",
                "getters",
                "setters",
                "customAttributes",
                "fields",
                "fieldGetters",
                "fieldSetters",
                "constructors",
            ] {
                if row.get(key).is_none() {
                    row[key] = json!(false);
                }
            }
        }
        for (&index, &flags) in &dynamic_access.types {
            let definition = json!(types[index]);
            let row = if let Some(at) = rows.iter().position(|r| r["definition"] == definition) {
                &mut rows[at]
            } else {
                rows.push(
                    json!({"definition":definition,"construct":false,"constructors":false,
                    "properties":false,"getters":false,"setters":false,"customAttributes":false,
                    "fields":false,"fieldGetters":false,"fieldSetters":false}),
                );
                rows.last_mut().unwrap()
            };
            if flags & neoclr::dynamic_access::PUBLIC_CONSTRUCTORS != 0 {
                row["construct"] = json!(true);
                row["constructors"] = json!(true);
            }
            if flags & neoclr::dynamic_access::PUBLIC_PROPERTIES != 0 {
                for key in ["properties", "getters", "setters"] {
                    row[key] = json!(true);
                }
            }
        }
        reflection_retention = Some(super::reflection_construction::bind(
            &mut joined,
            &source_metadata,
            &types,
            &methods,
            &policy,
        )?);
    }
    // Shared library dispatch may reach reflection helpers even when the app has
    // no retained models. Bind an empty internal policy so these calls report
    // NotRetained instead of leaving unsupported InternalCalls in native output.
    if reflection_retention.is_none()
        && context.is_some_and(|c| c.compile_system && c.reference_arena)
    {
        reflection_retention = Some(super::reflection_construction::bind_empty(
            &mut joined,
            &source_metadata,
            &types,
            &methods,
        )?);
    }
    // Conformance was verified in original scopes. Metadata-only relationships
    // must not consume executable specialization shapes (Option and Result share
    // Propagatable with different arguments, including metadata-only Void).
    let mut reflection_roots = reflection_retention
        .as_ref()
        .map(|retention| retained_parameterless_bodies(retention, &methods))
        .transpose()?
        .unwrap_or_default();
    super::reflection_enums::bind(&mut joined)?;
    if let Some(retention) = reflection_retention.as_mut() {
        reflection_roots.extend(super::reflection_properties::bind(
            &mut joined,
            &source_metadata,
            &types,
            &methods,
            retention,
        )?);
        reflection_roots.extend(super::reflection_constructors::bind(
            &mut joined,
            &source_metadata,
            &types,
            &methods,
            retention,
        )?);
        super::reflection_fields::bind(&mut joined, &source_metadata, &types, retention)?;
        super::reflection_collections::bind(&mut joined, &source_metadata, &types, retention)?;
        super::reflection_snapshots::bind(&mut joined, &source_metadata, &types, retention)?;
    } else if super::runtime_context::has_queries(&joined, &source_metadata)
        || joined.functions.iter().any(|f| {
            matches!(
                f.name.as_str(),
                "neoCLR.Runtime.TypeMethods"
                    | "neoCLR.Runtime.ReflectionConstructorInvoke"
                    | "neoCLR.Runtime.ReflectionConstructorInvokeBoxed"
                    | "neoCLR.Runtime.ReflectionConstructorInvokeBoxedCheck"
                    | "neoCLR.Runtime.ReflectionConstructorInvokeCheck"
                    | "neoCLR.Runtime.ReflectionFieldGet"
                    | "neoCLR.Runtime.ReflectionFieldGetCheck"
                    | "neoCLR.Runtime.ReflectionFieldSet"
                    | "neoCLR.Runtime.ReflectionFieldSetCheck"
                    | "neoCLR.Runtime.ReflectionFieldSetBoxedCheck"
                    | "neoCLR.Runtime.ReflectionFieldSetBoxed"
                    | "neoCLR.Runtime.ReflectionFieldGetBoxedCheck"
                    | "neoCLR.Runtime.ReflectionFieldGetBoxed"
                    | "neoCLR.Runtime.ReflectionConstructArgs"
                    | "neoCLR.Runtime.ReflectionConstructArgsCheck"
                    | "neoCLR.Runtime.ReflectionInvoke"
                    | "neoCLR.Runtime.ReflectionInvokeCheck"
                    | "neoCLR.Runtime.ReflectionInvokeBoxed"
                    | "neoCLR.Runtime.ReflectionInvokeBoxedCheck"
                    | "neoCLR.Runtime.ReflectionPropertyGet"
                    | "neoCLR.Runtime.ReflectionPropertyGetCheck"
                    | "neoCLR.Runtime.ReflectionPropertySet"
                    | "neoCLR.Runtime.ReflectionPropertySetCheck"
                    | "neoCLR.Runtime.ReflectionPropertySetValue"
                    | "neoCLR.Runtime.ReflectionPropertySetValueCheck"
                    | "neoCLR.Runtime.ReflectionPropertyGetValue"
                    | "neoCLR.Runtime.ReflectionPropertyGetValueCheck"
            )
        })
    {
        // APIs may contain reflection fallbacks without retaining any properties.
        // This internal plan is not admission of an empty user roots policy, and
        // grants neither a module catalog nor nominal type/member execution rights.
        // Direct executing-assembly queries still retain their descriptive identity.
        let mut retention = json!({"types":[],"moduleCatalogs":[],"propertyBindings":[],
            "policy":"source queries and guarded reflection fallbacks; no general reflection roots"});
        // Generic APIs may contain a reflection fallback even when their runtime
        // input is an intrinsic JSON node. Lower unretained property operations to
        // the existing explicit fault instead of leaving raw InternalCalls behind.
        reflection_roots.extend(super::reflection_properties::bind(
            &mut joined,
            &source_metadata,
            &types,
            &methods,
            &mut retention,
        )?);
        reflection_roots.extend(super::reflection_constructors::bind(
            &mut joined,
            &source_metadata,
            &types,
            &methods,
            &retention,
        )?);
        super::reflection_fields::bind(&mut joined, &source_metadata, &types, &retention)?;
        super::reflection_collections::bind(&mut joined, &source_metadata, &types, &mut retention)?;
        super::reflection_snapshots::bind(&mut joined, &source_metadata, &types, &mut retention)?;
        reflection_retention = Some(retention);
    }
    // Attribute snapshot helpers are private generated execution bodies, not
    // newly reflected declarations. Keep the source-identity table aligned.
    let metadata_snapshot_start = methods.len();
    for index in metadata_snapshot_start..joined.functions.len() {
        methods.push(MemberId {
            module: "$runtime.metadata-snapshots".into(),
            revision: app.revision.clone(),
            index: (index - metadata_snapshot_start) as u32,
        });
    }
    let function_snapshot_start = joined.functions.len();
    let mut function_projections = vec![];
    let function_roots = source_metadata.with_metadata_lookups(|source| {
        super::reflection_snapshots::bind_functions(
            &mut joined,
            source,
            &mut function_projections,
            root,
            &reflection_roots,
        )
    })?;
    reflection_roots.extend(function_roots);
    if !function_projections.is_empty() {
        let retention =
            reflection_retention.get_or_insert_with(|| json!({"snapshotFactories": []}));
        retention["snapshotFactories"]
            .as_array_mut()
            .ok_or("missing snapshot factory inventory")?
            .extend(function_projections);
    }
    for index in function_snapshot_start..joined.functions.len() {
        methods.push(MemberId {
            module: "$runtime.function-snapshots".into(),
            revision: app.revision.clone(),
            index: (index - function_snapshot_start) as u32,
        });
    }
    // Source metadata was verified and captured above. Default value bodies are
    // private execution helpers and must not become reflected declared members.
    let default_start = joined.functions.len();
    neoclr::value_defaults::materialize(&mut joined).map_err(|e| e.to_string())?;
    for index in default_start..joined.functions.len() {
        joined.functions[index].definition = Some(method_id(index));
        methods.push(MemberId {
            module: "$runtime.value-defaults".into(),
            revision: app.revision.clone(),
            index: (index - default_start) as u32,
        });
    }
    if let Some(slot) = admission {
        let blueprint = crate::jit_admission::Blueprint::from_verified_source(app)?;
        for (f, id) in joined.functions.iter_mut().zip(&methods) {
            if blueprint.contains(id) {
                f.detach_jit_recipe().ok_or("linked forwarding method outside the publication profile")?;
                f.sequence_points.clear();
            }
        }
        *slot = Some(blueprint);
    }
    let source_conformance = joined.clone();
    let relationships: Vec<_> = joined
        .types
        .iter_mut()
        .map(|ty| {
            let relationships = ty.implements.clone();
            // Generic boxing operands can still be type parameters here. Preserve
            // conformance until specialization reveals their nominal owners;
            // selection then drops value views without reachable box sites.
            if !context.is_some_and(|c| c.reference_arena) {
                ty.implements.clear();
            }
            relationships
        })
        .collect();
    let mut processed_methods = std::collections::HashSet::new();
    let mut specialized = if super::specialization::required(&joined) {
        Some(super::specialization::expand_tracking_methods(
            &joined,
            &source_conformance,
            root,
            &reflection_roots,
            &mut processed_methods,
        )?)
    } else {
        None
    };
    let input = specialized.as_ref().map_or(&joined, |(module, _)| module);
    let reference_backings = specialized
        .as_ref()
        .map(|(_, r)| super::selection::reference_array_backings(r))
        .unwrap_or_default();
    let (mut selected, mut report) = super::selection::select_inventory_with_host_roots(
        input,
        root,
        false,
        &reflection_roots,
        &reference_backings,
    )?;
    let mut select_host_roots =
        |roots: &[usize], selected: &mut neoclr::Module, report: &mut Value| -> Result<(), Error> {
            if reuse_selected_host_roots(&joined, &processed_methods, report, roots)? {
                return Ok(());
            }
            let (expanded, expansion) = super::specialization::expand_tracking_methods(
                &joined,
                &source_conformance,
                root,
                roots,
                &mut processed_methods,
            )?;
            (*selected, *report) = super::selection::select_inventory_with_host_roots(
                &expanded,
                root,
                false,
                roots,
                &super::selection::reference_array_backings(&expansion),
            )?;
            specialized = Some((expanded, expansion));
            Ok(())
        };
    if context.is_some_and(|c| c.bind_task_queue) {
        // Host pumping is an explicit additional reachability root, never a fake
        // call inserted into guest CIL. Only the verified source-owned queue type
        // already needed by the application may add this root.
        let mut host_roots = vec![];
        for (index, ty) in joined.types.iter().enumerate() {
            let source_queue = ty
                .origin
                .as_ref()
                .is_some_and(|o| o.name == "System.Concurrency.Tasks.TaskQueue")
                || (ty.name == "System.Concurrency.Tasks.TaskQueue"
                    && types[index].module == "System");
            if !source_queue || !selected.types.iter().any(|t| t.name == ty.name) {
                continue;
            }
            if !ty.is_reference_type || !ty.generic_parameters.is_empty() {
                return Err("host queue requires nongeneric source reference type".into());
            }
            let members: Vec<_> = joined
                .functions
                .iter()
                .enumerate()
                .filter(|(_, f)| {
                    f.owner.as_ref() == Some(&neoclr::metadata::Type::Named(ty.name.clone()))
                        && f.origin.as_ref().map_or_else(
                            || f.name.rsplit('.').next().unwrap_or(""),
                            |o| o.name.as_str(),
                        ) == "Drain"
                })
                .collect();
            let [(method, f)] = members.as_slice() else {
                return Err("host queue requires unique Drain member".into());
            };
            if !f.instance
                || !f.no_result
                || !f.parameters.is_empty()
                || !f.generic_parameters.is_empty()
                || f.impl_flags != 0
                || f.is_abstract
                || f.is_virtual
                || f.is_override
            {
                return Err("host queue requires ordinary instance Drain() with no result".into());
            }
            host_roots.push(*method);
        }
        if host_roots.len() > 1 {
            return Err("host queue requires one TaskQueue type".into());
        }
        if !host_roots.is_empty() {
            host_roots.extend_from_slice(&reflection_roots);
            select_host_roots(&host_roots, &mut selected, &mut report)?;
        }
    }
    let array_handle_getter = if context.is_some_and(|c| c.reference_arena)
        && selected.functions.iter().any(|f| {
            matches!(
                f.name.as_str(),
                "neoCLR.Runtime.ReflectionArrayCreate" | "neoCLR.Runtime.ReflectionArrayAllocate"
            )
        })
    {
        let getter = super::reflection_arrays::support_root(&joined)?;
        let mut roots: Vec<_> = report["hostRoots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["sourceIndex"].as_u64().unwrap() as usize)
            .collect();
        if !roots.contains(&getter) {
            roots.push(getter);
        }
        select_host_roots(&roots, &mut selected, &mut report)?;
        Some(methods[getter].clone())
    } else {
        None
    };
    let input = specialized.as_ref().map_or(&joined, |(module, _)| module);
    // Retain original closed String conformance before private specialization
    // erases interface arguments and primitive declarations leave the inventory.
    let mut string_interfaces = vec![];
    let mut scalar_interfaces = vec![];
    for row in report["types"].as_array().unwrap() {
        let source = row["sourceIndex"].as_u64().unwrap() as usize;
        if input.types[source].representation != neoclr::metadata::Representation::Interface {
            continue;
        }
        let shape = specialized
            .as_ref()
            .and_then(|(_, data)| data["types"].as_array())
            .and_then(|rows| rows.iter().find(|r| r["expandedIndex"] == source));
        let target = if let Some(shape) = shape {
            neoclr::metadata::Type::Constructed {
                definition: shape["name"]
                    .as_str()
                    .ok_or("invalid String interface shape")?
                    .to_owned(),
                arguments: serde_json::from_value(shape["arguments"].clone())?,
            }
        } else {
            neoclr::metadata::Type::Named(input.types[source].name.clone())
        };
        for primitive in super::selection::SCALAR_PRIMITIVES {
            if super::selection::implements_interface(&source_conformance, primitive, &target) {
                scalar_interfaces.push(
                    json!({"primitive":primitive,"interfaceCompiledIndex":row["compiledIndex"]}),
                );
            }
        }
        if super::selection::implements_interface(
            &source_conformance,
            &neoclr::metadata::Type::String,
            &target,
        ) {
            string_interfaces.push(row["compiledIndex"].clone());
        }
    }
    report["stringInterfaceViews"] = json!(string_interfaces);
    report["scalarInterfaceViews"] = json!(scalar_interfaces);
    if let Some((_, mut specialization)) = specialized {
        for row in specialization["types"].as_array_mut().unwrap() {
            row["definition"] = json!(types[row["sourceIndex"].as_u64().unwrap() as usize]);
        }
        for row in specialization["methods"].as_array_mut().unwrap() {
            row["definition"] = json!(methods[row["sourceIndex"].as_u64().unwrap() as usize]);
        }
        super::specialization::restore_methods(&mut report, &specialization);
        report["specialization"] = specialization;
    }
    for key in ["functions", "excludedFunctions"] {
        for row in report[key].as_array_mut().unwrap() {
            row["definition"] = json!(methods[row["sourceIndex"].as_u64().unwrap() as usize]);
        }
    }
    for key in ["types", "excludedTypes"] {
        for row in report[key].as_array_mut().unwrap() {
            row["definition"] = json!(types[row["sourceIndex"].as_u64().unwrap() as usize]);
        }
    }
    report["sourceMetadata"] =
        super::reflection_metadata::catalogue(&source_metadata, &types, &methods, &report)?;
    report["dynamicAccess"] = serde_json::to_value(&dynamic_access)?;
    if let Some(retention) = reflection_retention {
        report["reflectionRetention"] = retention;
    }
    report["reflectionArrayHandleGetterDefinition"] = json!(array_handle_getter);
    if let Some(index) = report["arrayBackingProjection"]["compiledIndex"].as_u64()
        && let Some(row) = report["types"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["compiledIndex"] == index)
            .cloned()
    {
        report["arrayBackingProjection"]["definition"] = row["definition"].clone();
        report["arrayBackingProjection"]["sourceName"] = row["name"].clone();
    }
    for (at, backing) in report["referenceArrayBackingProjections"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        if let Some(row) = report["types"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["compiledIndex"] == backing["compiledIndex"])
            .cloned()
        {
            report["referenceArrayBackingProjections"][at]["definition"] =
                row["definition"].clone();
            report["referenceArrayBackingProjections"][at]["sourceName"] = row["name"].clone();
            report["referenceArrayBackingProjections"][at]["typeArguments"] =
                row["typeArguments"].clone();
        }
    }
    let mut verified_relationships = vec![];
    for row in report["types"].as_array().unwrap() {
        if row["lexicalOnly"] == true { continue; }
        let index = row["sourceIndex"].as_u64().unwrap() as usize;
        if relationships[index].is_empty() {
            continue;
        }
        let arguments: Vec<neoclr::metadata::Type> = report["specialization"]["types"]
            .as_array()
            .and_then(|rows| {
                rows.iter()
                    .find(|r| r["expandedIndex"] == row["expandedIndex"])
            })
            .map(|r| serde_json::from_value(r["arguments"].clone()))
            .transpose()?
            .unwrap_or_default();
        let interfaces = relationships[index]
            .iter()
            .map(|t| {
                t.substitute_type_parameters(&arguments)
                    .map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        verified_relationships.push(
            json!({"definition": types[index], "name": row["name"], "interfaces": interfaces}),
        );
    }
    report["verifiedInterfaceRelationships"] = json!(verified_relationships);
    report["interfacePolicy"] = json!(
        "original load-set conformance verified; unboxed value relationships omitted from private projection; reference-arena class and boxed nominal value interface views and verified dispatch retained; explicit implementations unsupported"
    );
    let bind_user_fault = context.is_some_and(|c| c.bind_user_fault);
    report["nativeBindings"] = if bind_user_fault {
        super::bindings::user_fault(&mut selected, &report)?
    } else {
        json!([])
    };
    let bind_console_read_byte = context.is_some_and(|c| c.bind_console_read_byte);
    if bind_console_read_byte {
        let rows = super::bindings::console_read_byte(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_console_write_line = context.is_some_and(|c| c.bind_console_write_line);
    if bind_console_write_line {
        let rows = super::bindings::console_write_line(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_console_stream_output = context.is_some_and(|c| c.bind_console_stream_output);
    if bind_console_stream_output {
        let rows = super::bindings::console_stream_output(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_int32_to_string = context.is_some_and(|c| c.bind_int32_to_string);
    if bind_int32_to_string {
        let rows = super::bindings::int32_to_string(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_paths = context.is_some_and(|c| c.bind_paths);
    if bind_paths {
        let rows = super::bindings::paths(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_file_output = context.is_some_and(|c| c.bind_file_output);
    if bind_file_output {
        let mut rows = super::bindings::file_output(&mut selected, &report)?;
        rows.extend(super::bindings::file_append(&mut selected, &report)?);
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_file_input = context.is_some_and(|c| c.bind_file_input);
    if bind_file_input {
        let rows = super::bindings::file_input(
            &mut selected,
            &report,
            context.is_some_and(|c| c.bind_storage),
        )?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_cryptography = context.is_some_and(|c| c.bind_cryptography);
    if bind_cryptography {
        let rows = super::bindings::cryptography(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_tls = context.is_some_and(|c| c.bind_tls);
    if bind_tls {
        let rows = super::bindings::tls(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    // These replacements require diagnostic status propagation. Without either
    // context-enabling contract, leave InternalCalls unbound and fail closed.
    if compile_system && context.is_some_and(|c| c.reference_arena || c.bind_user_fault) {
        let rows = super::memory_views::bind(
            &mut selected,
            &report,
            context.is_some_and(|c| c.reference_arena),
        )?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_utf8_text = context.is_some_and(|c| c.bind_utf8_text);
    if bind_utf8_text {
        let rows = super::bindings::utf8_text(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_system_culture = context.is_some_and(|c| c.bind_system_culture);
    if bind_system_culture {
        let rows = super::bindings::system_culture(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    if context.is_some() {
        let rows = super::bindings::child_process(
            &mut selected,
            &report,
            context.is_some_and(|c| c.bind_child_process),
        )?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_environment_platform = context.is_some_and(|c| c.bind_environment_platform);
    if bind_environment_platform {
        let mut rows = super::bindings::environment_platform(&mut selected, &report)?;
        rows.extend(super::bindings::environment_snapshot(
            &mut selected,
            &report,
        )?);
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_time_zone_rules = context.is_some_and(|c| c.bind_time_zone_rules);
    if bind_time_zone_rules {
        let rows = super::bindings::time_zone_rules(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_character_text = context.is_some_and(|c| c.bind_character_text);
    if bind_character_text {
        let rows = super::bindings::character_text(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_integer_text = context.is_some_and(|c| c.bind_integer_text);
    if bind_integer_text {
        let rows = super::bindings::integer_text(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_socket_listener = context.is_some_and(|c| c.bind_socket_listener);
    if bind_socket_listener {
        let rows = super::bindings::socket_listener(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_socket_accept = context.is_some_and(|c| c.bind_socket_accept);
    if bind_socket_accept {
        let rows = super::bindings::socket_accept(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_socket_client = context.is_some_and(|c| c.bind_socket_client);
    if bind_socket_client {
        let rows = super::bindings::socket_client(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_socket_transfer = context.is_some_and(|c| c.bind_socket_transfer);
    if bind_socket_transfer {
        let rows = super::bindings::socket_transfer(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_scheduler = context.is_some_and(|c| c.bind_scheduler);
    if bind_scheduler {
        let rows = super::bindings::scheduler(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_stack_trace = context.is_some_and(|c| c.bind_stack_trace);
    if bind_stack_trace {
        let rows = super::bindings::stack_trace(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_gc_collect = context.is_some_and(|c| c.bind_gc_collect);
    if bind_gc_collect {
        let rows = super::bindings::gc_collect(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_runtime_async = context.is_some_and(|c| c.bind_runtime_async);
    if bind_runtime_async {
        let rows = super::bindings::runtime_async(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_file_watch = context.is_some_and(|c| c.bind_file_watch);
    if bind_file_watch {
        let rows = super::bindings::file_watch(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_timers = context.is_some_and(|c| c.bind_timers);
    if bind_timers {
        let rows = super::bindings::timers(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let bind_task_queue = context.is_some_and(|c| c.bind_task_queue);
    if bind_task_queue {
        let (rows, frames) = super::bindings::task_queue(&mut selected, &report, &joined)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
        report["taskQueueFrames"] = frames;
    }
    let reference_arena = context.is_some_and(|c| c.reference_arena);
    report["referenceArena"] = json!(reference_arena);
    if report["reflectionRetention"].is_object() {
        let rows: Vec<_> = report["functions"].as_array().unwrap().iter()
            .filter(|r| matches!(r["name"].as_str(), Some("neoCLR.Runtime.ReflectionConstructionCheck" | "neoCLR.Runtime.ReflectionConstruct")))
            .map(|r| json!({"compiledIndex":r["compiledIndex"],"name":r["name"],"implementation":"reflection-construction-retained-v1"})).collect();
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
        let rows: Vec<_> = report["functions"].as_array().unwrap().iter()
            .filter(|r| matches!(r["name"].as_str(),Some("neoCLR.Runtime.TypeProperties" | "neoCLR.Runtime.TypeElementType" | "neoCLR.Runtime.TypeCallableSignature" | "neoCLR.Runtime.MemberCustomAttributes")))
            .map(|r| json!({"compiledIndex":r["compiledIndex"],"name":r["name"],"implementation":"reflection-snapshot-retained-v1"})).collect();
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
        let collection_rows: Vec<_> = report["functions"].as_array().unwrap().iter()
            .filter(|r| r["name"].as_str().is_some_and(|n|n.starts_with("neoCLR.Runtime.ReflectionCollection")))
            .map(|r| json!({"compiledIndex":r["compiledIndex"],"name":r["name"],"implementation":"reflection-collection-retained-v1"})).collect();
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(collection_rows);
        let bindings = report["reflectionRetention"]["propertyBindings"]
            .as_array()
            .unwrap()
            .clone();
        for binding in bindings {
            let row = report["functions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["definition"] == binding["definition"]);
            if let Some(row) = row {
                let entry = json!({"compiledIndex":row["compiledIndex"],"name":row["name"],"implementation":"reflection-property-retained-v1","instructionMap":binding["instructionMap"],"boxedReceivers":binding["boxedReceivers"]});
                report["nativeBindings"].as_array_mut().unwrap().push(entry);
            }
        }
    }

    if reference_arena {
        let rows = super::bindings::type_equals(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
        let rows = super::bindings::object_reference_equals(&mut selected, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    report["nativeAbi"] = if report["entryArguments"] == true {
        json!("process-arguments-v1")
    } else if reference_arena
        || report["nativeBindings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| {
                matches!(
                    r["implementation"].as_str(),
                    Some("int32-to-string-v1" | "int64-to-string-v1" | "uint64-to-string-v1")
                )
            })
    {
        json!("caller-owned-text-arena-v4")
    } else {
        json!("no-text-arena")
    };
    // Projected primitive members remain in their canonical System declaration
    // module after losing their type owner. An empty namespace would invent a
    // global module that native core assemblies need not declare.
    // Static primitive wrappers have no receiver/storage. Preserve their verified
    // source identity in the report, then use private free-function bodies: the
    // backend's bundled primitive declarations belong to a different verification module.
    // Original-scope verification above has already enforced private access.
    // Removing an instance caller's intrinsic owner must not invalidate its calls
    // to private static helpers. Widen only selected String helpers in this closed private
    // projection; never change source metadata or authorize an original caller.
    let private_string_members: std::collections::BTreeSet<_> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            f.owner == Some(neoclr::metadata::Type::String)
                && !f.instance
                && f.visibility == neoclr::metadata::Visibility::Private
        })
        .map(|(i, _)| i)
        .collect();
    for &i in &private_string_members {
        let f = &mut selected.functions[i];
        f.visibility = neoclr::metadata::Visibility::Internal;
        if let Some(origin) = &mut f.origin {
            origin.member_access = Some(neoclr::metadata_origin::SourceAccess::Assembly);
        }
    }
    report["privateStringHelperProjections"] = json!(private_string_members.iter()
        .map(|i| json!({"compiledIndex": i, "policy": "original private access verified before closed projection"}))
        .collect::<Vec<_>>());
    let primitive_static: std::collections::BTreeSet<_> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            f.owner.as_ref().is_some_and(|owner| {
                super::selection::projected_value_member(owner)
                    || *owner == neoclr::metadata::Type::String
            }) && !f.instance
                && !f.receiver_byref
        })
        .map(|(i, _)| i)
        .collect();
    report["staticPrimitiveOwners"] = json!(primitive_static.iter().map(|i| json!({
        "compiledIndex": i, "owner": selected.functions[*i].owner, "lowering": "verified static wrapper to private free function"
    })).collect::<Vec<_>>());
    for (i, f) in selected.functions.iter_mut().enumerate() {
        if primitive_static.contains(&i) {
            f.namespace = if f.owner == Some(neoclr::metadata::Type::Value) {
                "System.Runtime"
            } else {
                "System"
            }
            .into();
            f.owner = None;
        }
        for op in &mut f.body {
            if let Op::Call(target) = op
                && target
                    .definition
                    .as_ref()
                    .is_some_and(|id| primitive_static.contains(&(id.index as usize)))
            {
                target.owner = None;
            }
        }
    }
    // Original verification has checked exact Object slot identity. Text has
    // no derived storage representation; retain the body and receiver convention.
    let text_overrides: Vec<_> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| super::selection::text_object_override(f))
        .map(|(i, _)| i)
        .collect();
    for &i in &text_overrides {
        selected.functions[i].is_virtual = false;
        selected.functions[i].is_override = false;
    }
    report["textObjectOverrideProjections"] = json!(text_overrides);
    // Preserve borrowed intrinsic storage when moving verified instance wrappers
    // to private free functions. No receiver copy or replacement CIL body.
    let primitive_members: std::collections::BTreeMap<_, _> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            f.owner
                .as_ref()
                .is_some_and(super::selection::projected_value_member)
                && f.instance
        })
        .map(|(i, f)| (i, f.owner.clone().unwrap()))
        .collect();
    for &i in primitive_members.keys() {
        let f = &selected.functions[i];
        if !reference_arena
            || !f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || f.impl_flags != 0
            || f.pinvoke.is_some()
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || f.visibility != neoclr::metadata::Visibility::Public
            || f.name.ends_with("..ctor")
        {
            return Err("primitive instance projection requires public nonvirtual ordinary byref wrappers and --reference-arena".into());
        }
    }
    for (i, f) in selected.functions.iter_mut().enumerate() {
        if let Some(owner) = primitive_members.get(&i) {
            f.namespace = if *owner == neoclr::metadata::Type::Value {
                "System.Runtime"
            } else {
                "System"
            }
            .into();
            f.owner = None;
            f.instance = false;
            f.receiver_byref = false;
            f.parameters
                .insert(0, neoclr::metadata::Type::ByRef(Box::new(owner.clone())));
            if !f.parameter_names.is_empty() {
                f.parameter_names.insert(0, None);
            }
            for index in &mut f.out_parameters {
                *index += 1;
            }
            for index in &mut f.readonly_parameters {
                *index += 1;
            }
            for index in &mut f.out_when_true {
                *index += 1;
            }
            if let Some(origin) = &mut f.origin {
                origin.parameter_tokens.insert(0, 0);
                origin.nullable_annotations.clear();
            }
        }
        for op in &mut f.body {
            if let Op::Call(target) = op
                && let Some(owner) = target
                    .definition
                    .as_ref()
                    .and_then(|id| primitive_members.get(&(id.index as usize)))
            {
                target.owner = None;
                target.instance = false;
                target
                    .parameters
                    .insert(0, neoclr::metadata::Type::ByRef(Box::new(owner.clone())));
            }
        }
    }
    report["primitiveInstanceProjections"] = json!(primitive_members.iter().map(|(i, owner)| json!({
        "compiledIndex": i, "receiverType": owner,
        "policy": "verified public nonvirtual primitive wrapper; exact borrowed receiver, unchanged CIL"
    })).collect::<Vec<_>>());
    // Retain the earlier diagnostic field for existing evidence consumers.
    report["int32InstanceProjections"] = json!(primitive_members.iter()
        .filter(|(_, owner)| **owner == neoclr::metadata::Type::Int32)
        .map(|(i, _)| json!({"compiledIndex": i,
            "policy": "verified public nonvirtual Int32 wrapper; explicit borrowed receiver, unchanged CIL"})).collect::<Vec<_>>());
    // The original load set owns its String methods. The backend's bundled String
    // cannot be redeclared; lower verified nonvirtual instance wrappers and explicit interface implementations to
    // free functions with an explicit receiver, preserving the original CIL body.
    super::string_projection::constructors(&mut selected, &mut report)?;
    let string_members: std::collections::BTreeSet<_> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| f.owner == Some(neoclr::metadata::Type::String) && f.instance)
        .map(|(i, _)| i)
        .collect();
    for &i in &string_members {
        let f = &selected.functions[i];
        if !reference_arena
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || (f.visibility != neoclr::metadata::Visibility::Public
                && f.interface_implementations.is_empty())
            || f.name.ends_with("..ctor")
        {
            return Err("String instance projection requires public or explicit-interface nonvirtual wrappers and --reference-arena".into());
        }
    }
    // Projection erases instance-call metadata. Preserve each callvirt check at
    // its original caller site; a callee-entry check would also affect direct call.
    let mut string_virtual_calls = Vec::new();
    for (i, f) in selected.functions.iter_mut().enumerate() {
        if string_members.contains(&i) {
            if !f.interface_implementations.is_empty() {
                f.interface_implementations.clear();
                f.visibility = neoclr::metadata::Visibility::Internal;
                if let Some(origin) = &mut f.origin {
                    origin.member_access = Some(neoclr::metadata_origin::SourceAccess::Assembly);
                }
            }
            f.owner = None;
            f.namespace = "System".into();
            f.instance = false;
            f.parameters.insert(0, neoclr::metadata::Type::String);
            if !f.parameter_names.is_empty() {
                f.parameter_names.insert(0, None);
            }
            for index in &mut f.out_parameters {
                *index += 1;
            }
            for index in &mut f.readonly_parameters {
                *index += 1;
            }
            // These remain unsupported by the value profile; retain facts rather
            // than accidentally authorizing conditional-output methods.
            for contract in &mut f.out_when_true {
                *contract += 1;
            }
            if let Some(origin) = &mut f.origin {
                origin.parameter_tokens.insert(0, 0);
                origin.nullable_annotations.clear();
            }
        }
        for (pc, op) in f.body.iter_mut().enumerate() {
            let checked_receiver = matches!(op, Op::CallVirtual(_));
            if let Op::Call(target) | Op::CallVirtual(target) = op
                && target
                    .definition
                    .as_ref()
                    .is_some_and(|id| string_members.contains(&(id.index as usize)))
            {
                if checked_receiver {
                    string_virtual_calls.push(json!({"compiledIndex": i, "instruction": pc}));
                }
                target.owner = None;
                target.instance = false;
                target.parameters.insert(0, neoclr::metadata::Type::String);
                *op = Op::Call(target.clone());
            }
        }
    }
    report["stringVirtualCallSites"] = json!(string_virtual_calls);
    report["stringInstanceProjections"] = json!(string_members.iter().map(|i| json!({"compiledIndex":i,
        "policy":"verified public nonvirtual String wrapper; explicit receiver, unchanged CIL argument indices"})).collect::<Vec<_>>());
    if reference_arena
        && let Some(index) = selected
            .types
            .iter()
            .position(|t| t.name == "System.Object")
    {
        let mut name = "$aot_ObjectBase".to_owned();
        while selected.types.iter().any(|t| t.name == name) {
            name.push('_');
        }
        // Keep the ordinary empty base and constructor, but do not ask the
        // backend verifier to install a second runtime Object slot registry.
        // The complete original Object contract was verified above.
        neoclr::native_metadata::retain_object_reference_root(&mut selected.types[index])
            .map_err(|error| error.to_string())?;
        selected.types[index].name = name.clone();
        rename_nominal(&mut selected, "System.Object", &name, root)?;
        report["objectBaseProjection"] = json!({"compiledIndex": index, "sourceName": "System.Object", "compiledName": name,
                "policy": "verified empty Object base/ordinary constructor; private nominal base, no virtual Object slots"});
        for row in report["types"].as_array_mut().unwrap() {
            if row["compiledIndex"] == index {
                row["compiledName"] = json!(name);
            }
        }
    }
    if report["objectDisplayDispatch"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(|row| row["kind"] == "ToString"))
    {
        let boxed_values: std::collections::BTreeSet<_> = selected
            .functions
            .iter()
            .flat_map(|f| &f.body)
            .filter_map(|op| {
                if let Op::BoxValue(neoclr::metadata::Type::Named(name)) = op {
                    Some(name.clone())
                } else {
                    None
                }
            })
            .collect();
        let mut defaults = vec![];
        for (index, ty) in selected.types.iter().enumerate() {
            if (!ty.is_reference_type && !boxed_values.contains(&ty.name))
                || ty.representation != neoclr::metadata::Representation::Record
            {
                continue;
            }
            // The Object base has already received a private name; its abstract
            // definition can never be a concrete receiver.
            if ty.is_abstract {
                continue;
            }
            let backing = report["arrayBackingProjection"]["compiledIndex"] == index
                || report["referenceArrayBackingProjections"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|r| r["compiledIndex"] == index));
            let native_type = if backing {
                ty.fields
                    .first()
                    .ok_or("array display requires backing storage")?
                    .ty
                    .clone()
            } else {
                neoclr::metadata::Type::Named(ty.name.clone())
            };
            let token =
                super::reflection_metadata::semantic_token(&selected, &report, &native_type)
                    .map_err(|e| format!("Object display token {native_type:?}: {e}"))?;
            let neoclr::Value::String(name) =
                neoclr::native_metadata::display_name(&source_metadata, &token)
                    .map_err(|e| format!("Object display name {native_type:?}: {e}"))?
            else {
                return Err("Object default display requires a String descriptor".into());
            };
            defaults.push(json!({"typeCompiledIndex":index,"name":name.to_string()}));
        }
        report["objectDefaultDisplay"] = json!(defaults);
    }
    if let Some(rows) = report["objectDisplayDispatch"].as_array() {
        if !rows.is_empty() && !reference_arena {
            return Err("Object display dispatch requires --reference-arena".into());
        }
        for row in rows {
            let contract = row["contractCompiledIndex"]
                .as_u64()
                .ok_or("invalid Object display contract")? as usize;
            // The original virtual slot and overrides were verified in the full
            // load set. Keep instance calling conventions and callvirt null checks;
            // native dispatch replaces only this private placeholder body.
            let mut suffix = format!("$aot_ObjectDisplay_{contract}");
            while selected
                .functions
                .iter()
                .any(|f| f.name.rsplit('.').next() == Some(suffix.as_str()))
            {
                suffix.push('_');
            }
            let name = format!(
                "{}.{}",
                selected.functions[contract]
                    .owner
                    .as_ref()
                    .unwrap()
                    .definition_name()
                    .unwrap(),
                suffix
            );
            for f in &mut selected.functions {
                for op in &mut f.body {
                    if let Op::CallVirtual(target) = op
                        && target
                            .definition
                            .as_ref()
                            .is_some_and(|id| id.index as usize == contract)
                    {
                        target.name = name.clone();
                    }
                }
            }
            let f = &mut selected.functions[contract];
            // A distinct private slot name avoids creating a nonvirtual hiding
            // relationship when the original owner is a declared Object base.
            f.name = name;
            f.is_virtual = false;
            f.is_override = false;
            f.body = super::selection::object_placeholder(f);
            f.locals.clear();
            f.local_names.clear();
            for target in row["targets"]
                .as_array()
                .ok_or("invalid Object display targets")?
            {
                let i = target["functionCompiledIndex"]
                    .as_u64()
                    .ok_or("invalid Object display target")? as usize;
                selected.functions[i].is_virtual = false;
                selected.functions[i].is_override = false;
            }
        }
    }
    // Value receivers have no derived allocation type. Original-scope verification
    // has checked their Object slot override contract; retain its borrowed body.
    let value_display: Vec<_> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            f.instance
                && f.receiver_byref
                && !f.receiver_readonly
                && f.is_virtual
                && f.is_override
                && !f.is_abstract
                && f.impl_flags == 0
                && super::selection::object_slot_shape(f)
                && !f.no_result
                && f.generic_parameters.is_empty()
                && f.generic_arguments.is_empty()
                && f.generic_constraints.is_empty()
                && f.interface_implementations.is_empty()
                && f.owner
                    .as_ref()
                    .and_then(|t| selected.type_definition(t))
                    .is_some_and(|t| {
                        !t.is_reference_type
                            && t.representation == neoclr::metadata::Representation::Record
                            && (t.base.is_none()
                                || neoclr::native_metadata::has_value_type_base(
                                    &selected,
                                    &neoclr::metadata::Type::Named(t.name.clone()),
                                ))
                            && t.generic_parameters.is_empty()
                    })
        })
        .map(|(i, _)| i)
        .collect();
    for &i in &value_display {
        selected.functions[i].is_virtual = false;
        selected.functions[i].is_override = false;
    }
    report["valueDisplayProjections"] = json!(value_display.iter().map(|i| json!({"compiledIndex":i,
        "policy":"verified value Object override; preserve direct by-reference receiver and original CIL"})).collect::<Vec<_>>());
    super::class_dispatch::project(&mut selected, &mut report)?;
    // The complete source hierarchy was verified above. Both Object dispatch and
    // class dispatch now call private compiled targets. Give the retained bodies
    // distinct names so removing their original slots cannot create method hiding
    // between intermediate overrides and their derived implementations.
    let object_bodies: std::collections::BTreeMap<_, _> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            f.instance
                && !f.receiver_byref
                && super::selection::object_slot_shape(f)
                && f.owner
                    .as_ref()
                    .and_then(|t| selected.type_definition(t))
                    .is_some_and(|t| t.is_reference_type)
        })
        .map(|(i, f)| {
            (
                i,
                format!(
                    "{}.$aot_ObjectBody_{i}",
                    f.owner.as_ref().unwrap().definition_name().unwrap()
                ),
            )
        })
        .collect();
    for (i, name) in &object_bodies {
        selected.functions[*i].name = name.clone();
        selected.functions[*i].is_virtual = false;
        selected.functions[*i].is_override = false;
    }
    for f in &mut selected.functions {
        for op in &mut f.body {
            if let Op::Call(target) | Op::CallVirtual(target) = op
                && let Some(name) = target
                    .definition
                    .as_ref()
                    .and_then(|id| object_bodies.get(&(id.index as usize)))
            {
                target.name = name.clone();
            }
        }
    }

    let sealed_members: Vec<_> = selected
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            !super::selection::class_contract(&selected, f)
                && (f.is_virtual || f.is_override)
                && (super::selection::sealed_member(&selected, f)
                    || super::selection::inherited_object_member(&selected, f))
        })
        .map(|(i, _)| i)
        .collect();
    for &i in &sealed_members {
        selected.functions[i].is_virtual = false;
        selected.functions[i].is_override = false;
    }
    report["sealedMemberProjections"] = json!(sealed_members.iter().map(|i| json!({"compiledIndex":i,
        "policy":"verified sealed owner or inherited Object override with one loaded implementation; retain callvirt null checks and ordinary body"})).collect::<Vec<_>>());
    if reference_arena {
        super::reflection_arrays::bind(&mut selected, &mut report)?;
        super::function_invocation::bind(&mut selected, &mut report)?;
        super::reflection_snapshots::select_function_snapshots(&selected, &mut report)?;
    }
    super::enum_queries::bind(&mut selected, &source_metadata, &mut report)?;
    super::erased_values::bind(&mut selected, &mut report)?;
    super::union_objects::project(&mut selected, &mut report)?;
    super::boxing::project(&mut selected, &mut report)?;
    super::boxing::project_scalar_queries(&mut selected, &mut report)?;
    super::boxing::project_char_tests(&mut selected, &mut report)?;
    if reference_arena {
        super::reflection_metadata::bind_object_type(&mut selected, &mut report)?;
        let rows =
            super::reflection_metadata::bind_queries(&mut selected, &source_metadata, &report)?;
        report["nativeBindings"]
            .as_array_mut()
            .unwrap()
            .extend(rows);
    }
    let boxed_display = report["int32Boxes"]
        .as_array()
        .is_some_and(|r| !r.is_empty())
        && report["objectDisplayDispatch"]
            .as_array()
            .is_some_and(|r| r.iter().any(|row| row["kind"] == "ToString"));
    if boxed_display && !bind_int32_to_string {
        return Err("boxed Int32 display requires --bind-int32-to-string".into());
    }
    report["boxedInt32Display"] = json!(boxed_display);
    let display = report["objectDisplayDispatch"]
        .as_array()
        .is_some_and(|r| r.iter().any(|row| row["kind"] == "ToString"));
    let wide_display = display
        && report["int64Boxes"]
            .as_array()
            .is_some_and(|r| !r.is_empty());
    if wide_display && !bind_integer_text {
        return Err("boxed Int64 display requires --bind-integer-text".into());
    }
    report["boxedInt64Display"] = json!(wide_display);
    report["boxedBooleanDisplay"] = json!(
        display
            && report["booleanBoxes"]
                .as_array()
                .is_some_and(|r| !r.is_empty())
    );
    let system_type_names: std::collections::BTreeSet<_> = neoclr::library::system()
        .map_err(|e| e.to_string())?
        .types
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    let mut static_projections = vec![];
    for index in 0..selected.types.len() {
        let ty = &selected.types[index];
        // The supplied compatibility seed represents Console as an empty value
        // owner rather than the source library's static class. Keep its shape.
        let seed_console = ty.name == "System.Console"
            && !ty.is_reference_type
            && ty.representation == neoclr::metadata::Representation::Record
            && ty.fields.is_empty()
            && ty.base.is_none()
            && ty.implements.is_empty()
            && ty.generic_parameters.is_empty()
            && ty.generic_constraints.is_empty()
            && ty.enum_info.is_none()
            && ty.packing.is_none()
            && ty.minimum_size.is_none();
        if !(super::selection::static_owner(ty) || seed_console)
            || !system_type_names.contains(ty.name.as_str())
        {
            continue;
        }
        let source = selected.types[index].name.clone();
        let mut name = format!("$aot_StaticOwner_{index}");
        while selected.types.iter().any(|t| t.name == name) {
            name.push('_');
        }
        selected.types[index].name = name.clone();
        rename_nominal(&mut selected, &source, &name, root)?;
        static_projections.push(json!({"compiledIndex":index,"sourceName":source,"compiledName":name,"policy":"verified static/empty seed Console owner; private nominal name, original shape retained"}));
        for row in report["types"].as_array_mut().unwrap() {
            if row["compiledIndex"] == index {
                row["compiledName"] = json!(name);
            }
        }
    }
    report["staticOwnerProjections"] = json!(static_projections);
    // The backend re-verifies the private module with its bundled System context.
    // Give selected seed/library members private names so originals such as
    // System.Panic cannot collide with that context. Exact definition IDs still bind calls.
    let system_names: std::collections::BTreeSet<_> = neoclr::library::system()
        .map_err(|e| e.to_string())?
        .functions
        .iter()
        .map(|f| f.name.as_str())
        .collect();
    // An explicitly admitted service can also be declared independently by an
    // application and a provider without appearing in the bundled System seed
    // (for example the opt-in runtime-async adapter). After binding, its private
    // placeholder is no longer InternalCall, so flattened scopes need unique names.
    // Preserve both definitions and their original identities in the report; only
    // exact, already-admitted free service bodies receive this private projection.
    let admitted_services: std::collections::BTreeSet<_> = report["nativeBindings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row["compiledIndex"].as_u64().map(|i| i as usize))
        .filter(|i| selected.functions[*i].owner.is_none())
        .collect();
    let private_names: Vec<_> = selected
        .functions
        .iter()
        .enumerate()
        .map(|(i, f)| {
            // Owned members retain their owner-qualified identity. Closed owners
            // are distinct from bundled open generic owners; exact IDs bind calls.
            // Renaming one member independently violates the nominal member contract.
            if f.name != root
                && f.owner.is_none()
                && (system_names.contains(f.name.as_str()) || admitted_services.contains(&i))
            {
                let mut name = format!("$aot_linked_{i}");
                while selected
                    .functions
                    .iter()
                    .any(|candidate| candidate.name == name)
                {
                    name.push('_');
                }
                name
            } else {
                f.name.clone()
            }
        })
        .collect();
    for (i, f) in selected.functions.iter_mut().enumerate() {
        f.name = private_names[i].clone();
        for target in &mut f.interface_implementations {
            if let Some(id) = &target.definition {
                target.name = private_names[id.index as usize].clone();
            }
        }
        for op in &mut f.body {
            if let Op::Call(target)
            | Op::CallVirtual(target)
            | Op::Construct(target)
            | Op::BindFunction { target, .. } = op
                && let Some(id) = &target.definition
            {
                target.name = private_names[id.index as usize].clone();
            }
        }
    }
    for row in report["functions"].as_array_mut().unwrap() {
        let i = row["compiledIndex"].as_u64().unwrap() as usize;
        if row["name"] != private_names[i] {
            row["compiledName"] = json!(private_names[i]);
        }
    }
    report["loadSet"] = json!({"modules": inputs.iter().map(|m| json!({"name": m.name, "revision": m.revision})).collect::<Vec<_>>(),
        "validation": "all original bodies verified with runtime binder before private canonical projection",
        "runtimeContext": {"system": system.name, "revision": system.revision, "explicit": context.is_some(), "objectRoot": context.and_then(|c| c.object_root.as_ref()), "compileSystem": compile_system, "bindUserFault": bind_user_fault, "bindConsoleReadByte": bind_console_read_byte, "bindConsoleWriteLine": bind_console_write_line, "bindConsoleStreamOutput": bind_console_stream_output, "bindInt32ToString": bind_int32_to_string, "bindCryptography": bind_cryptography, "bindTls": bind_tls, "bindUtf8Text": bind_utf8_text, "bindPaths": bind_paths, "bindFileOutput": bind_file_output, "bindFileInput": bind_file_input, "bindCharacterText": bind_character_text, "bindSystemCulture": bind_system_culture, "bindEnvironmentPlatform": bind_environment_platform, "bindTimeZoneRules": bind_time_zone_rules, "bindIntegerText": bind_integer_text, "bindSocketListener": bind_socket_listener, "bindSocketAccept": bind_socket_accept, "bindTaskQueue": bind_task_queue, "bindSocketTransfer": bind_socket_transfer, "bindTimers": bind_timers, "bindFileWatch": bind_file_watch, "bindGCCollect": bind_gc_collect, "bindRuntimeAsync": bind_runtime_async, "bindStackTrace": bind_stack_trace, "bindScheduler": bind_scheduler, "bindSocketClient": bind_socket_client, "referenceArena": reference_arena, "scope": if compile_system { "explicit managed System body selection; native services still require bindings" } else { "validation only; System seed bodies are not compilation inputs" }},
        "limits": "up to 128 closed value/reference/interface shapes and 128 function clones; primitive static generic methods; explicit dependencies bounded by total type/method inventory; no dynamic loading"});
    Ok((selected, report))
}

// Rename only structural nominal types and their owned method spellings. Source
// strings, origins and definition identities remain intact for diagnostics/access.
pub(crate) fn rename_nominal(
    module: &mut neoclr::Module,
    old: &str,
    new: &str,
    root: &str,
) -> Result<(), Error> {
    fn rename(value: &mut Value, old: &str, new: &str, root: &str) {
        match value {
            Value::Object(object) => {
                if object.get("owner") == Some(&json!({"Named":old}))
                    && let Some(Value::String(member)) = object.get_mut("name")
                    && member != root
                    && let Some(suffix) = member.strip_prefix(&format!("{old}."))
                {
                    *member = format!("{new}.{suffix}");
                }
                if object.get("Named") == Some(&json!(old)) {
                    object.insert("Named".into(), json!(new));
                }
                for child in object.values_mut() {
                    rename(child, old, new, root);
                }
            }
            Value::Array(values) => {
                for child in values {
                    rename(child, old, new, root);
                }
            }
            _ => (),
        }
    }
    let mut encoded = serde_json::to_value(&*module)?;
    rename(&mut encoded, old, new, root);
    let mut rewritten = serde_json::from_value(encoded)?;
    neoclr::native_metadata::restore_interface_proofs(&mut rewritten, module, |ty| {
        let mut value = serde_json::to_value(ty).map_err(|e| e.to_string())?;
        rename(&mut value, old, new, root);
        serde_json::from_value(value).map_err(|e| e.to_string())
    })
    .map_err(|e| e.to_string())?;
    neoclr::native_metadata::restore_descriptor_table(&mut rewritten, module)
        .map_err(|e| e.to_string())?;
    *module = rewritten;
    Ok(())
}

#[cfg(test)]
mod host_root_tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn reachable_host_roots_match_full_selection_and_missing_overloads_require_expansion() {
        let input = neoclr::assemble(
            r#"
.module Roots
.function Read(Boolean) -> Int32
ldc.i4 1
ret
.end
.function Read(Int32) -> Int32
ldarg 0
ret
.end
.function Main() -> Int32
ldc.i4 42
call Read(Int32)
ret
.end
"#,
        )
        .unwrap();
        let mut processed = HashSet::new();
        let expand = |roots: &[usize], processed: &mut HashSet<usize>| {
            let (module, _) = crate::specialization::expand_tracking_methods(
                &input, &input, "Main", roots, processed,
            )
            .unwrap();
            crate::selection::select_inventory_with_host_roots(&module, "Main", true, roots, &[])
                .unwrap()
        };
        let (selected, mut report) = expand(&[], &mut processed);
        let roots = [2, 1, 2];
        let (expected, expected_report) = expand(&roots, &mut HashSet::new());
        assert!(reuse_selected_host_roots(&input, &processed, &mut report, &roots).unwrap());
        assert_eq!(report, expected_report);
        assert_eq!(
            serde_json::to_value(selected).unwrap(),
            serde_json::to_value(expected).unwrap()
        );

        // Either missing proof takes the full path, even if an overload with
        // the same name was kept. A failed attempt leaves the old report intact.
        for (visited, additional) in [(HashSet::from([1]), 2), (HashSet::from([0, 1, 2]), 0)] {
            assert!(
                !reuse_selected_host_roots(&input, &visited, &mut report, &[1, additional])
                    .unwrap()
            );
            assert_eq!(report, expected_report);
        }
        let (_, expanded_report) = expand(&[0], &mut processed);
        assert_eq!(expanded_report["hostRoots"][0]["sourceIndex"], 0);
        assert!(processed.contains(&0));

        let mut open = input.clone();
        open.functions[1].generic_parameters.push(Some("T".into()));
        let error = reuse_selected_host_roots(&open, &processed, &mut report, &[1]).unwrap_err();
        assert_eq!(
            error.to_string(),
            "host roots require closed nongeneric declarations"
        );
        assert_eq!(report, expected_report);
    }
}

#[cfg(test)]
mod variance_projection_tests {
    #[test]
    fn memory_view_element_survives_private_rename_but_not_serialization() {
        use neoclr::metadata::{MemoryViewKind, Type};
        let source = neoclr::assemble(".module System\n.type System.Memory<T>\n.memoryview memory\n.end\n.type class Element\n.end\n").unwrap();
        let mut target = source.clone();
        let element = Type::Named("Element".into());
        neoclr::native_metadata::retain_memory_view_shape(
            &mut target.types[0],
            &source,
            0,
            std::slice::from_ref(&element),
        )
        .unwrap();
        assert_eq!(
            neoclr::native_metadata::memory_view_element(&target.types[0]),
            Some(&element)
        );
        let encoded = serde_json::to_value(&target).unwrap();
        assert!(
            encoded["types"][0]
                .get("native_memory_view_element")
                .is_none()
        );
        let decoded: neoclr::Module = serde_json::from_value(encoded.clone()).unwrap();
        assert!(neoclr::native_metadata::memory_view_element(&decoded.types[0]).is_none());
        let mut forged = encoded;
        forged["types"][0]["native_memory_view_element"] = serde_json::json!("Int32");
        assert!(serde_json::from_value::<neoclr::Module>(forged).is_err());
        target.types[1].name = "PrivateElement".into();
        super::rename_nominal(&mut target, "Element", "PrivateElement", "Main").unwrap();
        assert_eq!(
            neoclr::native_metadata::memory_view_element(&target.types[0]),
            Some(&Type::Named("PrivateElement".into()))
        );
        assert!(
            neoclr::native_metadata::retain_memory_view_shape(
                &mut target.types[0],
                &source,
                0,
                &[]
            )
            .is_err()
        );
        target.types[0].memory_view = Some(MemoryViewKind::ReadOnlyMemory);
        assert!(
            neoclr::native_metadata::retain_memory_view_shape(
                &mut target.types[0],
                &source,
                0,
                std::slice::from_ref(&element)
            )
            .is_err()
        );
        let mut malformed = source.clone();
        malformed.types[0].is_reference_type = true;
        assert!(
            neoclr::native_metadata::retain_memory_view_shape(
                &mut target.types[0],
                &malformed,
                0,
                &[element]
            )
            .is_err()
        );
    }

    #[test]
    fn string_conformance_survives_private_projection() {
        let source = neoclr::assembler::read_modules(&[neoclr::assembler::ModuleInput::Source(".module TextVariance\n.type System.String\n.implements View\n.end\n.interface View\n.end\n.interface Producer<T>\n.variance out\n.end\n")], &neoclr::assemble(".module System").unwrap()).unwrap().remove(0);
        let mut target = source.clone();
        let parse = |s| neoclr::assembler::parse_type(s).unwrap();
        neoclr::native_metadata::retain_string_view(&mut target.types[1], &source, &parse("View"));
        target.types[0].implements.clear();
        let narrow = parse("Producer<String>");
        let wide = parse("Producer<View>");
        assert!(neoclr::native_metadata::assignable(&target, &narrow, &wide).unwrap());
        assert!(!neoclr::native_metadata::assignable(&target, &wide, &narrow).unwrap());
        let encoded = serde_json::to_value(&target).unwrap();
        assert!(encoded["types"][1].get("native_string_view").is_none());
        let decoded = serde_json::from_value(encoded.clone()).unwrap();
        assert!(!neoclr::native_metadata::assignable(&decoded, &narrow, &wide).unwrap());
        let mut forged = encoded;
        forged["types"][1]["native_string_view"] = serde_json::json!(true);
        assert!(serde_json::from_value::<neoclr::Module>(forged).is_err());
        target.types[1].name = "PrivateView".into();
        super::rename_nominal(&mut target, "View", "PrivateView", "Main").unwrap();
        assert!(
            neoclr::native_metadata::assignable(&target, &narrow, &parse("Producer<PrivateView>"))
                .unwrap()
        );
    }

    #[test]
    fn array_argument_variance_preserves_closed_nominal_conformance() {
        use neoclr::metadata::Type;
        let mut source = neoclr::assemble(".module ArrayVariance\n.type class Backing<T>\n.end\n.type class Element\n.end\n.interface View\n.end\n.interface Producer<T>\n.variance out\n.end\n").unwrap();
        source.assemblies[0].array_backing = source.types[0].definition.clone();
        let mut target = source.clone();
        neoclr::native_metadata::retain_array_shape(
            &mut target.types[0],
            &source,
            0,
            &[Type::Named("Element".into())],
        )
        .unwrap();
        target.types[0].generic_parameters.clear();
        target.types[0].implements = vec![Type::Named("View".into())];
        target.assemblies[0].array_backing = None;
        let parse = |s| neoclr::assembler::parse_type(s).unwrap();
        let wide = parse("Producer<View>");
        let narrow = parse("Producer<arrayref<Element>>");
        assert!(neoclr::native_metadata::assignable(&target, &narrow, &wide).unwrap());
        assert!(!neoclr::native_metadata::assignable(&target, &wide, &narrow).unwrap());
        assert!(
            !neoclr::native_metadata::assignable(
                &target,
                &parse("Producer<arrayref<Int32>>"),
                &wide
            )
            .unwrap()
        );
        let encoded = serde_json::to_value(&target).unwrap();
        assert!(encoded["types"][0].get("native_array_element").is_none());
        let decoded = serde_json::from_value(encoded.clone()).unwrap();
        assert!(!neoclr::native_metadata::assignable(&decoded, &narrow, &wide).unwrap());
        let mut forged = encoded;
        forged["types"][0]["native_array_element"] = serde_json::json!("Int32");
        assert!(serde_json::from_value::<neoclr::Module>(forged).is_err());
        target.types[1].name = "PrivateElement".into();
        super::rename_nominal(&mut target, "Element", "PrivateElement", "Main").unwrap();
        assert!(
            neoclr::native_metadata::assignable(
                &target,
                &parse("Producer<arrayref<PrivateElement>>"),
                &wide
            )
            .unwrap()
        );
        assert!(
            neoclr::native_metadata::retain_array_shape(&mut target.types[0], &source, 0, &[])
                .is_err()
        );
    }

    #[test]
    fn object_argument_variance_survives_private_root_renaming() {
        let mut source = neoclr::assemble(".module ObjectVariance\n.type class System.Object\n.end\n.interface View\n.end\n.interface Producer<T>\n.variance out\n.end\n").unwrap();
        let narrow = neoclr::assembler::parse_type("Producer<View>").unwrap();
        let wide = neoclr::assembler::parse_type("Producer<System.Object>").unwrap();
        assert!(neoclr::native_metadata::assignable(&source, &narrow, &wide).unwrap());
        neoclr::native_metadata::retain_object_reference_root(&mut source.types[0]).unwrap();
        source.types[0].name = "PrivateRoot".into();
        super::rename_nominal(&mut source, "System.Object", "PrivateRoot", "Main").unwrap();
        let wide = neoclr::assembler::parse_type("Producer<PrivateRoot>").unwrap();
        assert!(neoclr::native_metadata::assignable(&source, &narrow, &wide).unwrap());
        assert!(!neoclr::native_metadata::assignable(&source, &wide, &narrow).unwrap());
        let value = neoclr::assembler::parse_type("Producer<Int32>").unwrap();
        assert!(!neoclr::native_metadata::assignable(&source, &value, &wide).unwrap());
        let encoded = serde_json::to_value(&source).unwrap();
        assert!(encoded["types"][0].get("native_object_root").is_none());
        let decoded: neoclr::Module = serde_json::from_value(encoded.clone()).unwrap();
        assert!(!neoclr::native_metadata::assignable(&decoded, &narrow, &wide).unwrap());
        let mut forged = encoded;
        forged["types"][0]["native_object_root"] = serde_json::json!(true);
        assert!(serde_json::from_value::<neoclr::Module>(forged).is_err());
        assert!(
            neoclr::native_metadata::retain_object_reference_root(&mut source.types[1]).is_err()
        );
    }

    #[test]
    fn nominal_rename_preserves_native_variance_and_slot_identity() {
        let source = neoclr::assemble(include_str!(
            "../../../docs/validation/interface-variance/Main.neoil"
        ))
        .unwrap();
        let (mut selected, _) = crate::selection::prepare(&source, "Main").unwrap();
        // Even a rewrite unrelated to these interfaces used to discard all
        // private proof fields through the serialization round trip.
        super::rename_nominal(
            &mut selected,
            "UnrelatedStaticOwner",
            "PrivateStaticOwner",
            "Main",
        )
        .unwrap();
        let program = neoclr::LoadedProgram::new(&selected).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(neoclr::Limits::default()).unwrap().value,
            neoclr::Value::Int32(42)
        );
    }
}

#[cfg(test)]
pub(crate) mod descriptor_token_tests {
    use neoclr::metadata::{Instruction as Op, Type};

    pub(super) fn fixture() -> neoclr::Module {
        let source = neoclr::assemble(".module DescriptorTokens\n.entry Main\n.interface First<T>\n.end\n.interface Second<T>\n.end\n.type Plain\n.field Value Int32\n.end\n.function Main() -> Int32\nldc.i4 42\nret\n.end\n").unwrap();
        let mut target = source.clone();
        let a = neoclr::native_metadata::retain_definition_token(
            &mut target,
            &source,
            source.types[0].definition.as_ref().unwrap(),
            Some(0),
        )
        .unwrap();
        let same = neoclr::native_metadata::retain_definition_token(
            &mut target,
            &source,
            source.types[0].definition.as_ref().unwrap(),
            Some(0),
        )
        .unwrap();
        let other = neoclr::native_metadata::retain_definition_token(
            &mut target,
            &source,
            source.types[1].definition.as_ref().unwrap(),
            Some(0),
        )
        .unwrap();
        target.functions[0].body = vec![
            a.clone(),
            same,
            Op::Equal,
            Op::BranchFalse(14),
            a.clone(),
            other,
            Op::Equal,
            Op::BranchTrue(14),
            a,
            Op::LoadTypeToken(Type::from_name("Plain")),
            Op::Equal,
            Op::BranchTrue(14),
            Op::Int(42),
            Op::Return,
            Op::Int(1),
            Op::Return,
        ];
        let (mut selected, _) = crate::selection::prepare(&target, "Main").unwrap();
        assert!(
            !selected
                .types
                .iter()
                .any(|d| d.name == "First" || d.name == "Second")
        );
        super::rename_nominal(&mut selected, "Unrelated", "PrivateUnrelated", "Main").unwrap();
        selected
    }

    #[test]
    fn descriptor_tokens_survive_selection_rewrite_and_aot_emission() {
        let selected = fixture();
        let program = neoclr::LoadedProgram::new(&selected).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(neoclr::Limits::default()).unwrap().value,
            neoclr::Value::Int32(42)
        );
        assert!(
            !crate::compiler::compile(&selected, "Main", false, None)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn descriptor_tokens_keep_identity_in_native_execution() {
        assert_native_result(&fixture(), 42);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(crate) fn assert_native_result(input: &neoclr::Module, expected: i32) {
        use cranelift_codegen::{isa, settings, settings::Configurable};
        use cranelift_jit::{JITBuilder, JITModule};
        use cranelift_module::{FuncOrDataId, Module};
        struct Owner(Option<JITModule>);
        impl Drop for Owner {
            fn drop(&mut self) {
                if let Some(module) = self.0.take() {
                    // SAFETY: the generated function is only called synchronously below.
                    unsafe { module.free_memory() };
                }
            }
        }
        let mut flags = settings::builder();
        flags.set("is_pic", "false").unwrap();
        flags.set("use_colocated_libcalls", "false").unwrap();
        let isa = isa::lookup("aarch64-apple-darwin".parse().unwrap())
            .unwrap()
            .finish(settings::Flags::new(flags))
            .unwrap();
        let mut owner = Owner(Some(crate::jit_memory::new_module(JITBuilder::with_isa(
            isa,
            cranelift_module::default_libcall_names(),
        ))));
        let module = owner.0.as_mut().unwrap();
        crate::compiler::values::compile_into(
            input,
            "Main",
            None,
            crate::compiler::Target::MacosArm64,
            module,
            true,
        )
        .unwrap();
        module.finalize_definitions().unwrap();
        let Some(FuncOrDataId::Func(id)) = module.get_name("neoclr_entry_v2") else {
            panic!("missing entry")
        };
        // SAFETY: compile_into emits this exact ABI; the owner outlives the call.
        let entry: unsafe extern "C" fn(i32, *mut i32) -> i32 =
            unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        let mut value = 0;
        assert_eq!(unsafe { entry(0, &mut value) }, 0);
        assert_eq!(value, expected);
    }
}

#[cfg(test)]
mod inventory_bounds_tests {
    use super::*;

    #[test]
    fn library_growth_keeps_explicit_load_set_limits() {
        // Five current libraries plus the async delimiter consumer: 4112/666.
        assert!(check_inventory_size(4112, 666, false).is_ok());
        assert!(check_inventory_size(16384, 2048, true).is_ok());
        let methods = check_inventory_size(16385, 666, false)
            .unwrap_err()
            .to_string();
        assert!(methods.contains("16385/16384 methods"));
        let types = check_inventory_size(4112, 2049, true)
            .unwrap_err()
            .to_string();
        assert!(types.contains("including System"));
        assert!(types.contains("2049/2048 types"));
    }
}

// Validate and bind on a disposable copy: the final merged policy must bind the
// original reserved services exactly once. Accessor/constructor admission stays
// owned by the same binders as code generation, including source access checks.
fn retained_analysis_bodies(
    input: &neoclr::Module,
    source: &neoclr::Module,
    definitions: &[TypeDefId],
    methods: &[MemberId],
    policy: &Value,
) -> Result<Vec<usize>, Error> {
    let mut preview = input.clone();
    let mut retention =
        super::reflection_construction::bind(&mut preview, source, definitions, methods, policy)?;
    let mut roots = retained_parameterless_bodies(&retention, methods)?;
    roots.extend(super::reflection_properties::bind(
        &mut preview,
        source,
        definitions,
        methods,
        &mut retention,
    )?);
    roots.extend(super::reflection_constructors::bind(
        &mut preview,
        source,
        definitions,
        methods,
        &retention,
    )?);
    roots.sort_unstable();
    roots.dedup();
    Ok(roots)
}

fn retained_parameterless_bodies(
    retention: &Value,
    methods: &[MemberId],
) -> Result<Vec<usize>, Error> {
    retention["types"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["construct"] == true && r["checkStatus"] == 0)
        .map(|r| -> Result<usize, Error> {
            let id: MemberId = serde_json::from_value(r["constructor"].clone())?;
            methods
                .iter()
                .position(|m| *m == id)
                .ok_or_else(|| "missing retained constructor identity".into())
        })
        .collect()
}

#[cfg(test)]
mod explicit_retention_analysis_tests {
    use super::*;

    #[test]
    fn explicit_invocation_seeds_bodies_but_metadata_does_not() {
        let mut source = neoclr::assemble(".module Policy\n.type Item\n.end\n").unwrap();
        source.types[0].is_reference_type = true;
        let definition = source.types[0].definition.clone().unwrap();
        let method = MemberId {
            module: source.name.clone(),
            revision: source.revision.clone(),
            index: 0,
        };
        source.functions.push(
            serde_json::from_value(json!({
                "name":"Item..ctor", "owner":{"Named":"Item"}, "instance":true,
                "parameters":[], "returns":"Void", "no_result":true,
                "definition":method, "body":[Op::Return]
            }))
            .unwrap(),
        );
        let policy =
            json!({"schemaVersion":1,"types":[{"definition":definition,"construct":true}]});
        let definitions = [definition.clone()];
        let methods = [method];
        assert_eq!(
            retained_analysis_bodies(&source, &source, &definitions, &methods, &policy).unwrap(),
            vec![0]
        );
        let mut metadata = policy.clone();
        metadata["types"][0]["construct"] = json!(false);
        assert!(
            retained_analysis_bodies(&source, &source, &definitions, &methods, &metadata)
                .unwrap()
                .is_empty()
        );
        let methods_only = json!({"schemaVersion":8,"types":[],"moduleCatalogs":[],
            "moduleFunctions":[],"typeCatalogs":[],"methodTypes":[definition]});
        assert!(
            retained_analysis_bodies(&source, &source, &definitions, &methods, &methods_only)
                .unwrap()
                .is_empty()
        );
        // Access validation remains authoritative before a body becomes a seed.
        source.functions[0].visibility = neoclr::metadata::Visibility::Private;
        assert!(
            retained_analysis_bodies(&source, &source, &definitions, &methods, &policy)
                .unwrap()
                .is_empty()
        );
        let mut invalid = policy;
        invalid["types"][0]["construct"] = json!("true");
        assert!(
            retained_analysis_bodies(&source, &source, &definitions, &methods, &invalid).is_err()
        );
    }
}
