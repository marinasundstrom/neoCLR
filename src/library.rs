//! Bootstrap linking. System is compiled by the same assembler as application code.
use crate::{Fault, Module};
use std::sync::OnceLock;

/// Expanded System source, built from the same manifest used by the CLI.
pub fn system_source() -> &'static str {
    include_str!(concat!(env!("OUT_DIR"), "/System.neoil"))
}

pub fn system() -> Result<&'static Module, Fault> {
    static SYSTEM: OnceLock<Result<Module, Fault>> = OnceLock::new();
    SYSTEM
        .get_or_init(|| crate::assembler::parse_module(system_source()))
        .as_ref()
        .map_err(Clone::clone)
}

pub(crate) fn link(application: &Module, library: &Module) -> Result<Module, Fault> {
    link_modules(application, library, &[])
}

pub(crate) fn link_modules(
    application: &Module,
    library: &Module,
    dependencies: &[Module],
) -> Result<Module, Fault> {
    link_modules_with_object_root(application, library, dependencies, None)
}

pub(crate) fn link_modules_with_object_root(
    application: &Module,
    library: &Module,
    dependencies: &[Module],
    object_root: Option<&crate::metadata::TypeDefId>,
) -> Result<Module, Fault> {
    if library.name != "System" || !library.entry.is_empty() {
        return Err(Fault::new(
            "expected a System library module without an entry point",
        ));
    }
    if !matches!(library.format, 5 | 6) {
        return Err(Fault::new("unsupported module format (expected 5 or 6)"));
    }
    if object_root.is_some_and(|root| root.module == application.name) {
        return Err(Fault::new("runtime Object root must belong to a library"));
    }
    let mut library = library.clone();
    library.object_root = None;
    library.normalize_definition_ids()?;
    let library = if object_root.is_none() {
        let normalized = crate::scope::normalize_module(&library, &library)?;
        crate::vm::validate_linked(&normalized)?;
        crate::references::validate_list(&normalized, &[&normalized])?;
        normalized
    } else {
        library
    };
    let mut names = std::collections::HashSet::from([library.name.as_str()]);
    for (index, module) in std::iter::once(application).chain(dependencies).enumerate() {
        if module.name.is_empty() || !names.insert(module.name.as_str()) {
            return Err(Fault::new("empty or duplicate module name in load set"));
        }
        if !matches!(module.format, 5 | 6) {
            return Err(Fault::new("unsupported module format (expected 5 or 6)"));
        }
        if index > 0 && !module.entry.is_empty() {
            return Err(Fault::new(
                "dependency module must not declare an entry point",
            ));
        }
    }
    let supplied: Vec<_> = std::iter::once(application)
        .chain(std::iter::once(&library))
        .chain(dependencies)
        .collect();
    for module in std::iter::once(application).chain(dependencies) {
        crate::references::validate_list(module, &supplied)?;
    }
    if object_root.is_some() {
        crate::references::validate_list(&library, &supplied)?;
    }
    let mut linked = application.clone();
    linked.format = supplied
        .iter()
        .map(|module| module.format)
        .max()
        .unwrap_or(application.format);
    linked.object_root = object_root.cloned();
    linked.normalize_definition_ids()?;
    crate::metadata_origin::merge(&mut linked, &library)?;
    linked.types.extend(library.types.iter().cloned());
    linked.functions.extend(library.functions.iter().cloned());
    for dependency in dependencies {
        let mut dependency = dependency.clone();
        dependency.normalize_definition_ids()?;
        crate::metadata_origin::merge(&mut linked, &dependency)?;
        linked.types.extend(dependency.types);
        linked.functions.extend(dependency.functions);
    }
    resolve_primitive_references(&mut linked)?;
    let mut linked = crate::scope::normalize_module(&linked, &linked)?;
    bind_local_internal_references(&mut linked)?;
    crate::vm::validate_linked(&linked)?;
    bind_member_references(&mut linked)?;
    for source in std::iter::once(application)
        .chain(dependencies)
        .chain(object_root.map(|_| &library))
    {
        #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
        if let Some(mode) = std::env::var("NEOCLR_SOURCE_ROWS").ok().or_else(|| {
            std::env::var_os("NEOCLR_DEMAND_ASYNC_ENTRY").map(|_| String::from("borrow"))
        }) {
            crate::scope::validate_source_rows(&linked, source, &mode)?;
            continue;
        }
        let normalized = crate::scope::normalize_module(&linked, source)?;
        crate::references::validate_uses(&linked, &normalized)?;
    }
    Ok(linked)
}

// Establish local runtime-service identities before whole-load-set validation.
// All declarations still pass the normal signature/native-registry/access checks.
fn bind_local_internal_references(module: &mut Module) -> Result<(), Fault> {
    let local_services: std::collections::HashSet<_> = module
        .functions
        .iter()
        .filter(|function| function.is_internal_call())
        .filter_map(|function| {
            function
                .definition
                .as_ref()
                .map(|id| (id.module.as_str(), function.name.as_str()))
        })
        .collect();
    let mut bindings = Vec::new();
    for (index, function) in module.functions.iter().enumerate() {
        let source = function
            .definition
            .as_ref()
            .map_or(module.name.as_str(), |id| id.module.as_str());
        for (pc, instruction) in function.body.iter().enumerate() {
            if let crate::metadata::Instruction::Call(target)
            | crate::metadata::Instruction::CallVirtual(target)
            | crate::metadata::Instruction::BindFunction { target, .. } = instruction
            {
                if target.definition.is_none()
                    && local_services.contains(&(source, target.name.as_str()))
                {
                    bindings.push((
                        index,
                        pc,
                        crate::vm::resolve_from(module, target, source)?.definition,
                    ));
                }
            }
        }
    }
    for (index, pc, identity) in bindings {
        if let crate::metadata::Instruction::Call(target)
        | crate::metadata::Instruction::CallVirtual(target)
        | crate::metadata::Instruction::BindFunction { target, .. } =
            &mut module.functions[index].body[pc]
        {
            target.definition = identity;
        }
    }
    Ok(())
}

// Bind symbolic references while their declaring generic context is still open.
// Specialization later substitutes signatures, but preserves the selected definition.
pub(crate) fn bind_member_references(module: &mut Module) -> Result<(), Fault> {
    let mut properties = Vec::new();
    for (index, definition) in module.types.iter().enumerate() {
        for (row, property) in definition.properties.iter().enumerate() {
            let mut property = property.clone();
            for accessor in property.getter.iter_mut().chain(property.setter.iter_mut()) {
                accessor.definition = crate::vm::resolve(module, accessor)?.definition;
            }
            properties.push((index, row, property));
        }
    }
    for (index, row, property) in properties {
        module.types[index].properties[row] = property;
    }
    // A reference includes the declaring owner, overload, generic arguments and import
    // identity. Resolve each distinct use in this immutable snapshot once, including
    // the original substitution, interop and constraint checks.
    let calls = module.with_metadata_lookups(|module| -> Result<Vec<_>, Fault> {
        let mut identities = std::collections::HashMap::new();
        let mut calls = Vec::new();
        for (function, definition) in module.functions.iter().enumerate() {
            for (pc, op) in definition.body.iter().enumerate() {
                if let crate::metadata::Instruction::Call(target)
                | crate::metadata::Instruction::CallVirtual(target)
                | crate::metadata::Instruction::Construct(target)
                | crate::metadata::Instruction::CallSelf { target, .. }
                | crate::metadata::Instruction::BindFunction { target, .. } = op
                {
                    let identity = match identities.entry(target) {
                        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            entry.insert(crate::vm::resolve(module, target)?.definition)
                        }
                    };
                    calls.push((function, pc, identity.clone()));
                }
            }
        }
        Ok(calls)
    })?;
    for (function, pc, identity) in calls {
        if let crate::metadata::Instruction::Call(target)
        | crate::metadata::Instruction::CallVirtual(target)
        | crate::metadata::Instruction::Construct(target)
        | crate::metadata::Instruction::CallSelf { target, .. }
        | crate::metadata::Instruction::BindFunction { target, .. } =
            &mut module.functions[function].body[pc]
        {
            target.definition = identity;
        }
    }
    Ok(())
}

#[cfg(test)]
mod scoped_service_result_tests {
    use crate::{
        Limits, LoadedProgram, Value,
        assembler::{ModuleInput, read_modules},
    };

    fn load(
        no_result: bool,
        ordinary: bool,
        wrong_return: bool,
    ) -> Result<LoadedProgram, crate::Fault> {
        let system = crate::assembler::parse_module(".module System\n.references ()\n")?;
        let name = if ordinary {
            "Service"
        } else {
            "neoCLR.Runtime.WriteLine"
        };
        let implementation = if ordinary {
            ".local Void unit\nldloca unit\ninitobj Void\nldloc unit\nret"
        } else {
            ".methodimpl InternalCall"
        };
        let a = format!(
            ".module A\n.references ()\n.function {name}(String text) -> Void\n{implementation}\n.end\n.function A.Emit() -> Void\nldstr \"value\"\ncall {name}(String)\nret\n.end\n"
        );
        let result = if wrong_return {
            "Int32"
        } else if no_result {
            "void"
        } else {
            "Void"
        };
        let b = format!(
            ".module B\n.references ()\n.function {name}(String text) -> {result}\n{implementation}\n.end\n.function B.Emit() -> {result}\nldstr \"control\"\ncall {name}(String)\nret\n.end\n"
        );
        let pop = if no_result { "" } else { "pop" };
        let app = format!(
            ".module App\n.references (A,B)\n.entry Main\n.function Main() -> Int32\ncall A.Emit()\npop\ncall B.Emit()\n{pop}\nldc.i4 42\nret\n.end\n"
        );
        let modules = read_modules(
            &[
                ModuleInput::Source(&app),
                ModuleInput::Source(&a),
                ModuleInput::Source(&b),
            ],
            &system,
        )?;
        let images = modules
            .iter()
            .map(crate::metadata_container::write_module)
            .collect::<Result<Vec<_>, _>>()?;
        let inputs = images
            .iter()
            .map(|image| ModuleInput::NativeEnvelope(image))
            .collect::<Vec<_>>();
        let modules = read_modules(&inputs, &system)?;
        LoadedProgram::with_modules(&modules[0], &system, &modules[1..])
    }

    #[test]
    fn cached_call_does_not_mask_a_different_definition_identity() {
        use crate::metadata::Instruction;

        let mut module = crate::assembler::parse_module(
            ".module Scope\n.function F() -> Int32\nldc.i4 1\nret\n.end\n\
             .function Caller() -> Int32\ncall F()\npop\ncall F()\nret\n.end",
        )
        .unwrap();
        module.normalize_definition_ids().unwrap();
        let caller = &mut module.functions[1];
        let Instruction::Call(second) = &mut caller.body[2] else {
            panic!("expected second call")
        };
        second.definition = caller.definition.clone();
        let error = super::bind_member_references(&mut module).unwrap_err();
        assert!(error.message.contains("unknown function overload F"));
    }

    #[test]
    fn separate_service_declarations_preserve_value_and_no_result_stacks() {
        for no_result in [false, true] {
            let execution = load(no_result, false, false)
                .unwrap()
                .run(Limits::default())
                .unwrap();
            assert_eq!(execution.value, Value::Int32(42));
            assert_eq!(execution.output, ["value", "control"]);
            assert_eq!(execution.stdout, b"value\ncontrol\n");
            assert!(execution.stderr.is_empty());
        }
    }

    #[test]
    fn result_abi_allowance_does_not_admit_ordinary_or_wrong_result_declarations() {
        for ordinary in [false, true] {
            let error = load(true, ordinary, !ordinary).err().unwrap();
            assert!(
                error.message.contains("conflicting function signature"),
                "{error}"
            );
        }
        let system = crate::assembler::parse_module(".module System\n.references ()\n").unwrap();
        let duplicate = ".module Duplicate\n.references ()\n.function neoCLR.Runtime.WriteLine(String text) -> Void\n.methodimpl InternalCall\n.end\n.function neoCLR.Runtime.WriteLine(String text) -> void\n.methodimpl InternalCall\n.end\n";
        let error = read_modules(&[ModuleInput::Source(duplicate)], &system)
            .err()
            .unwrap();
        assert!(
            error
                .message
                .contains("duplicate internal-call declaration in one module"),
            "{error}"
        );
    }
}

// Bootstrap storage declarations are not implementations. Never choose between
// competing executable owners: the usual duplicate-definition check still applies.
fn resolve_primitive_references(module: &mut Module) -> Result<(), Fault> {
    for reference in module.types.iter().filter(|t| t.primitive_reference) {
        let ty = crate::metadata::Type::from_name(&reference.name);
        if reference.representation != crate::metadata::Representation::Runtime
            || !ty.is_primitive()
            || ty == crate::metadata::Type::Char
            || !reference.fields.is_empty()
            || !reference.static_fields.is_empty()
            || !reference.implements.is_empty()
            || !reference.properties.is_empty()
            || !reference.generic_parameters.is_empty()
            || !reference.generic_constraints.is_empty()
            || !reference.generic_variance.is_empty()
            || reference.declaring_type.is_some()
            || reference.enum_info.is_some()
            || reference.packing.is_some()
            || reference.minimum_size.is_some()
            || reference.is_abstract
            || reference.is_closed_hierarchy
            || module.functions.iter().any(|f| {
                f.owner.as_ref() == Some(&ty)
                    && f.definition.as_ref().map(|d| &d.module)
                        == reference.definition.as_ref().map(|d| &d.module)
            })
        {
            return Err(Fault::new("invalid primitive reference declaration"));
        }
        if module
            .types
            .iter()
            .filter(|t| !t.primitive_reference && t.name == reference.name)
            .count()
            != 1
        {
            return Err(Fault::new(format!(
                "primitive reference {} requires exactly one implementation",
                reference.name
            )));
        }
    }
    module.types.retain(|t| !t.primitive_reference);
    Ok(())
}

#[cfg(test)]
mod primitive_reference_tests {
    use super::*;
    use crate::metadata::{Module, TypeDef};

    fn declaration(reference: bool) -> TypeDef {
        serde_json::from_value(serde_json::json!({
            "name": "System.String", "representation": "Runtime", "fields": [],
            "is_reference_type": true, "primitive_reference": reference
        }))
        .unwrap()
    }

    #[test]
    fn primitive_references_require_one_executable_owner_and_preserve_inputs() {
        let mut module: Module =
            crate::assembler::parse_module(".module Test\n.references ()\n").unwrap();
        module.types = vec![declaration(true)];
        assert!(resolve_primitive_references(&mut module).is_err());
        module.types.push(declaration(false));
        module.types.push(declaration(false));
        assert!(resolve_primitive_references(&mut module).is_err());
        module.types.pop();
        let original = module.clone();
        resolve_primitive_references(&mut module).unwrap();
        assert_eq!(module.types.len(), 1);
        assert!(!module.types[0].primitive_reference);
        assert!(original.types[0].primitive_reference);
    }

    #[test]
    fn primitive_reference_cannot_hide_invalid_storage_contract() {
        let mut module = crate::assembler::parse_module(".module Test\n.references ()\n").unwrap();
        let valid = declaration(true);
        for case in 0..6 {
            let mut reference = valid.clone();
            match case {
                0 => reference.name = "System.Character".into(),
                1 => reference.packing = Some(8),
                2 => reference.minimum_size = Some(8),
                3 => reference.is_abstract = true,
                4 => reference.implements.push(crate::metadata::Type::String),
                _ => reference.generic_parameters.push(Some("T".into())),
            }
            module.types = vec![reference, declaration(false)];
            assert!(resolve_primitive_references(&mut module).is_err());
        }
    }
}
