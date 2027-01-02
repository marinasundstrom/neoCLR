//! Small line-oriented assembler. The serialized output is the prototype metadata format.
use crate::{
    Fault, Module,
    metadata::{Field, Function, FunctionRef, Instruction, Representation, Type, TypeDef},
};
use std::collections::HashMap;

struct PendingFunction {
    function: Function,
    labels: HashMap<String, usize>,
    branches: Vec<(usize, Option<usize>, String, usize)>,
    inline_parameters: bool,
}

/// Assemble neoIL into a validated module. Errors include source line numbers.
pub fn assemble(source: &str) -> Result<Module, Fault> {
    let module = parse_module(source)?;
    crate::vm::validate(&module)?;
    Ok(module)
}

/// Assemble sources together with bundled System. The first source is the root;
/// remaining sources are library modules. Returns source artifacts in input order.
pub fn assemble_modules(sources: &[&str]) -> Result<Vec<Module>, Fault> {
    let inputs: Vec<_> = sources
        .iter()
        .map(|source| ModuleInput::Source(source))
        .collect();
    read_modules(&inputs, crate::library::system()?)
}

/// An explicitly classified source or serialized metadata artifact.
pub enum ModuleInput<'a> {
    Source(&'a str),
    Json(&'a str),
    /// PE metadata: recognized legacy #Neo or the bounded ordinary CLI profile.
    MetadataPe(&'a [u8]),
    /// Standalone NEOX native module, without a CLI reference projection.
    NativeEnvelope(&'a [u8]),
}

/// Parse and validate a mixed module set against a supplied System artifact.
/// First input is the root; remaining inputs are dependencies. Returned source
/// artifacts retain their identities and scopes, including absent legacy rows.
pub fn read_modules(inputs: &[ModuleInput<'_>], library: &Module) -> Result<Vec<Module>, Fault> {
    read_linked_modules(inputs, library, None).map(|(modules, _)| modules)
}

/// Parse a mixed load set with an explicitly selected Object root definition.
/// The selection is host configuration, not part of returned/serialized artifacts.
/// See `LoadedProgram::with_modules_and_object_root` for validation requirements.
pub fn read_modules_with_object_root(
    inputs: &[ModuleInput<'_>],
    library: &Module,
    object_root: &crate::metadata::TypeDefId,
) -> Result<Vec<Module>, Fault> {
    read_linked_modules(inputs, library, Some(object_root)).map(|(modules, _)| modules)
}

/// Read source artifacts in input order and prepare their validated execution snapshot.
/// The optional Object root is host configuration and does not change the artifacts.
pub fn read_linked_modules(
    inputs: &[ModuleInput<'_>],
    library: &Module,
    object_root: Option<&crate::metadata::TypeDefId>,
) -> Result<(Vec<Module>, crate::LoadedProgram), Fault> {
    if inputs.is_empty() {
        return Err(Fault::new("expected at least one module input"));
    }
    let pe_images = inputs
        .iter()
        .filter_map(|input| match input {
            ModuleInput::MetadataPe(image) => Some(*image),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut pe_modules = crate::metadata_container::decode_modules(&pe_images)?.into_iter();
    let parsed = inputs
        .iter()
        .map(|input| match input {
            ModuleInput::Source(source) => parse_parts(source),
            ModuleInput::MetadataPe(_) => {
                Ok((pe_modules.next().expect("one result per PE input"), vec![]))
            }
            ModuleInput::NativeEnvelope(image) => {
                crate::metadata_container::decode_envelope(image).map(|module| (module, vec![]))
            }
            ModuleInput::Json(json) => crate::decode_module(json).map(|module| (module, vec![])),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut context = library.clone();
    context.normalize_definition_ids()?;
    for (module, _) in &parsed {
        let mut normalized = module.clone();
        normalized.normalize_definition_ids()?;
        context.types.extend(normalized.types);
    }
    let mut modules = Vec::new();
    for (mut module, fixups) in parsed {
        resolve_fields(&mut module, &context, fixups)?;
        modules.push(module);
    }
    let program = match object_root {
        Some(root) => crate::LoadedProgram::with_modules_and_object_root(
            &modules[0],
            library,
            &modules[1..],
            root,
        ),
        None => crate::LoadedProgram::with_modules(&modules[0], library, &modules[1..]),
    }?;
    Ok((modules, program))
}

type FieldFixup = (usize, usize, Type, String, usize);

pub(crate) fn parse_module(source: &str) -> Result<Module, Fault> {
    let (mut module, fixups) = parse_parts(source)?;
    let context = module.clone();
    resolve_fields(&mut module, &context, fixups)?;
    Ok(module)
}

fn parse_parts(source: &str) -> Result<(Module, Vec<FieldFixup>), Fault> {
    let mut module = Module {
        native_descriptors: vec![],
        object_root: None,
        friend_access: Default::default(),
        assemblies: vec![],
        format: 5,
        name: String::new(),
        revision: None,
        references: None,
        entry: String::new(),
        types: vec![],
        functions: vec![],
    };
    let mut field_fixups: Vec<FieldFixup> = vec![];
    let mut function: Option<PendingFunction> = None;
    let mut typedef: Option<TypeDef> = None;
    let mut enclosing_types = Vec::new();
    let mut nesting_fixups = Vec::new();
    let mut property: Option<crate::metadata::Property> = None;
    for (index, raw) in source.lines().enumerate() {
        let line_number = index + 1;
        // Comments occupy their own lines, keeping quoted strings unambiguous.
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let (word, rest) = line
            .split_once(char::is_whitespace)
            .map_or((line, ""), |(a, b)| (a, b.trim()));
        let result = (|| -> Result<(), Fault> {
            if let Some(pending) = property.as_mut() {
                if word == ".end" {
                    if !rest.is_empty() {
                        return Err(Fault::new("unexpected property .end operand"));
                    }
                    typedef
                        .as_mut()
                        .ok_or_else(|| Fault::new("property requires type"))?
                        .properties
                        .push(property.take().unwrap());
                } else {
                    let slot = match word {
                        ".get" => &mut pending.getter,
                        ".set" => &mut pending.setter,
                        _ => return Err(Fault::new("expected .get, .set or .end in property")),
                    };
                    if slot.is_some() {
                        return Err(Fault::new("duplicate property accessor"));
                    }
                    *slot = Some(parse_function_ref(rest)?);
                    let def = typedef
                        .as_ref()
                        .ok_or_else(|| Fault::new("property requires type"))?;
                    pending.map_types(|ty| {
                        Ok(bind_type_parameters(ty.clone(), &def.generic_parameters))
                    })?;
                }
                return Ok(());
            }
            if word == ".end" {
                if !rest.is_empty() {
                    return Err(Fault::new(".end has no operand"));
                }
                if let Some(mut pending) = function.take() {
                    for (pc, slot, label, source_line) in pending.branches {
                        let target = *pending.labels.get(&label).ok_or_else(|| {
                            Fault::new(format!(
                                "undefined label {label} used on line {source_line}"
                            ))
                        })?;
                        match &mut pending.function.body[pc] {
                            Instruction::Branch(i)
                            | Instruction::BranchTrue(i)
                            | Instruction::BranchFalse(i)
                            | Instruction::BranchEqual(i)
                            | Instruction::BranchNotEqual(i)
                            | Instruction::BranchGreater(i)
                            | Instruction::BranchGreaterUnsigned(i)
                            | Instruction::BranchLess(i)
                            | Instruction::BranchLessUnsigned(i)
                            | Instruction::BranchGreaterEqual(i)
                            | Instruction::BranchGreaterEqualUnsigned(i)
                            | Instruction::BranchLessEqual(i)
                            | Instruction::BranchLessEqualUnsigned(i) => *i = target,
                            Instruction::Switch(targets) => {
                                targets[slot.ok_or_else(|| Fault::new("invalid switch fixup"))?] =
                                    target
                            }
                            _ => return Err(Fault::new("invalid branch fixup")),
                        }
                    }
                    let method_names = pending.function.generic_parameters.clone();
                    pending.function = pending
                        .function
                        .map_types(|ty| Ok(bind_parameters(ty.clone(), &method_names, true)))?;
                    if let Some(def) = &typedef {
                        let owner = pending.function.owner.clone();
                        pending.function = pending.function.map_types(|ty| {
                            Ok(bind_type_parameters(ty.clone(), &def.generic_parameters))
                        })?;
                        pending.function.owner = owner;
                    }
                    module.functions.push(pending.function);
                } else if let Some(def) = typedef.take() {
                    module.types.push(def);
                    typedef = enclosing_types.pop();
                } else {
                    return Err(Fault::new("unexpected .end"));
                }
                return Ok(());
            }
            if let (true, Some(def)) = (
                function.is_none() && word != ".method" && word != ".type" && word != ".interface",
                typedef.as_mut(),
            ) {
                if matches!(word, ".sealed" | ".closedhierarchy") {
                    if !rest.is_empty() {
                        return Err(Fault::new(
                            "type classification directive takes no arguments",
                        ));
                    }
                    let flag = if word == ".sealed" {
                        &mut def.is_sealed
                    } else {
                        &mut def.is_closed_hierarchy
                    };
                    if *flag {
                        return Err(Fault::new("duplicate type classification directive"));
                    }
                    *flag = true;
                    return Ok(());
                }
                if word == ".enum" {
                    if def.enum_info.is_some() || !matches!(rest, "Int32" | "Int32 flags") {
                        return Err(Fault::new("expected one .enum Int32 [flags] directive"));
                    }
                    def.enum_info = Some(crate::metadata::EnumInfo {
                        underlying: Type::Int32,
                        flags: rest.ends_with(" flags"),
                        members: vec![],
                    });
                    return Ok(());
                }
                if word == ".literal" {
                    let info = def
                        .enum_info
                        .as_mut()
                        .ok_or_else(|| Fault::new(".literal requires .enum"))?;
                    let (name, value) = rest
                        .split_once(char::is_whitespace)
                        .ok_or_else(|| Fault::new("expected .literal Name Int32-value"))?;
                    info.members.push(crate::metadata::EnumMember {
                        name: name.into(),
                        value: value
                            .trim()
                            .parse()
                            .map_err(|_| Fault::new("enum literal is outside Int32"))?,
                    });
                    return Ok(());
                }
                if word == ".property" {
                    let (kind, signature) =
                        rest.split_once(char::is_whitespace).ok_or_else(|| {
                            Fault::new("expected .property static/instance Name(...) -> Type")
                        })?;
                    if !matches!(kind, "static" | "instance") {
                        return Err(Fault::new("expected static or instance property"));
                    }
                    let (name, ty) = signature
                        .split_once("->")
                        .ok_or_else(|| Fault::new("expected property signature and return type"))?;
                    let target = parse_function_ref(name.trim())?;
                    if target.owner.is_some()
                        || target.instance
                        || target.definition.is_some()
                        || target.name.contains('.')
                    {
                        return Err(Fault::new("property name must be unqualified"));
                    }
                    let mut pending = crate::metadata::Property {
                        name: target.name,
                        instance: kind == "instance",
                        parameters: target.parameters,
                        ty: parse_type(ty)?,
                        getter: None,
                        setter: None,
                        init_only: false,
                    };
                    pending.map_types(|ty| {
                        Ok(bind_type_parameters(ty.clone(), &def.generic_parameters))
                    })?;
                    property = Some(pending);
                    return Ok(());
                }
                if word == ".constraint" {
                    let mut constraints = crate::constraints::parse(rest, &def.generic_parameters)?;
                    crate::constraints::map_types(&mut constraints, |ty| {
                        Ok(bind_type_parameters(ty.clone(), &def.generic_parameters))
                    })?;
                    def.generic_constraints.extend(constraints);
                    return Ok(());
                }
                if word == ".origin" {
                    if def.origin.is_some() {
                        return Err(Fault::new("duplicate .origin"));
                    }
                    def.origin = Some(
                        serde_json::from_str(rest)
                            .map_err(|e| Fault::new(format!("invalid .origin: {e}")))?,
                    );
                    return Ok(());
                }
                if word == ".custom" {
                    def.custom_attributes.push(parse_custom_attribute(rest)?);
                    return Ok(());
                }
                if word == ".memoryview" {
                    if def.memory_view.is_some() {
                        return Err(Fault::new("duplicate .memoryview"));
                    }
                    def.memory_view = Some(
                        serde_json::from_value(serde_json::Value::String(rest.into())).map_err(
                            |_| {
                                Fault::new(
                                    "expected slice, read_only_slice, memory or read_only_memory",
                                )
                            },
                        )?,
                    );
                    return Ok(());
                }
                if word == ".pack" {
                    if def.packing.is_some() {
                        return Err(Fault::new("duplicate .pack"));
                    }
                    def.packing = Some(
                        rest.parse()
                            .map_err(|_| Fault::new("expected unsigned packing size"))?,
                    );
                    return Ok(());
                }
                if word == ".size" {
                    if def.minimum_size.is_some() {
                        return Err(Fault::new("duplicate .size"));
                    }
                    def.minimum_size = Some(
                        rest.parse()
                            .map_err(|_| Fault::new("expected unsigned record size"))?,
                    );
                    return Ok(());
                }
                if word == ".extends" {
                    if def.base.is_some() {
                        return Err(Fault::new("duplicate base type"));
                    }
                    def.base = Some(bind_type_parameters(
                        parse_type(rest)?,
                        &def.generic_parameters,
                    ));
                    return Ok(());
                }
                if word == ".variance" {
                    if !def.generic_variance.is_empty() || rest.trim().is_empty() {
                        return Err(Fault::new("duplicate or empty .variance"));
                    }
                    def.generic_variance = rest
                        .split_whitespace()
                        .map(|word| match word {
                            "invariant" => Ok(crate::metadata::Variance::Invariant),
                            "out" => Ok(crate::metadata::Variance::Covariant),
                            "in" => Ok(crate::metadata::Variance::Contravariant),
                            _ => Err(Fault::new("expected invariant, out or in variance")),
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    return Ok(());
                }
                if word == ".implements" {
                    def.implements.push(bind_type_parameters(
                        parse_type(rest)?,
                        &def.generic_parameters,
                    ));
                    return Ok(());
                }
                if word != ".field" {
                    return Err(Fault::new(
                        "expected .type, .interface, .implements, .extends, .sealed, .closedhierarchy, .field, .property, .pack, .size, .custom, .method or .end",
                    ));
                }
                let (name, ty) = rest
                    .split_once(char::is_whitespace)
                    .ok_or_else(|| Fault::new("expected .field Name Type"))?;
                let (visibility, name, ty) = match name {
                    "public" | "internal" | "private" => {
                        let visibility = match name {
                            "internal" => crate::metadata::Visibility::Internal,
                            "private" => crate::metadata::Visibility::Private,
                            _ => crate::metadata::Visibility::Public,
                        };
                        let (name, ty) = ty
                            .trim()
                            .split_once(char::is_whitespace)
                            .ok_or_else(|| Fault::new("expected .field [visibility] Name Type"))?;
                        (visibility, name, ty)
                    }
                    _ => (crate::metadata::Visibility::Public, name, ty),
                };
                let (deferred, name, ty) = if name == "deferred" {
                    let (name, ty) =
                        ty.trim().split_once(char::is_whitespace).ok_or_else(|| {
                            Fault::new("expected .field [visibility] deferred Name Type")
                        })?;
                    (true, name, ty)
                } else {
                    (false, name, ty)
                };
                identifier(name)?;
                def.fields.push(Field {
                    deferred,
                    visibility,
                    name: name.into(),
                    ty: bind_type_parameters(parse_type(ty)?, &def.generic_parameters),
                });
                return Ok(());
            }
            if let Some(pending) = function.as_mut() {
                if word == ".sequence" {
                    let mut point: crate::metadata::SequencePoint = serde_json::from_str(rest)
                        .map_err(|e| Fault::new(format!("invalid sequence point: {e}")))?;
                    point.instruction = pending.function.body.len();
                    if pending
                        .function
                        .sequence_points
                        .last()
                        .is_some_and(|p| p.instruction == point.instruction)
                    {
                        pending.function.sequence_points.pop();
                    }
                    pending.function.sequence_points.push(point);
                    return Ok(());
                }
                if word == ".constraint" {
                    if !pending.function.body.is_empty() || !pending.labels.is_empty() {
                        return Err(Fault::new(
                            ".constraint must precede instructions and labels",
                        ));
                    }
                    pending
                        .function
                        .generic_constraints
                        .extend(crate::constraints::parse(
                            rest,
                            &pending.function.generic_parameters,
                        )?);
                    return Ok(());
                }
                if word == ".origin" {
                    if pending.function.origin.is_some()
                        || !pending.function.body.is_empty()
                        || !pending.labels.is_empty()
                    {
                        return Err(Fault::new("duplicate .origin or origin after instructions"));
                    }
                    pending.function.origin = Some(
                        serde_json::from_str(rest)
                            .map_err(|e| Fault::new(format!("invalid .origin: {e}")))?,
                    );
                    return Ok(());
                }
                if word == ".custom" {
                    if !pending.function.body.is_empty() || !pending.labels.is_empty() {
                        return Err(Fault::new(".custom must precede instructions and labels"));
                    }
                    pending
                        .function
                        .custom_attributes
                        .push(parse_custom_attribute(rest)?);
                } else if matches!(word, ".callback" | ".functionreturn") {
                    let import = pending.function.pinvoke.as_mut().ok_or_else(|| {
                        Fault::new("callable ABI directive requires a preceding .foreign")
                    })?;
                    if word == ".callback" {
                        let (index, json) = rest
                            .split_once(" = ")
                            .ok_or_else(|| Fault::new("expected .callback index = ABI JSON"))?;
                        let abi = serde_json::from_str(json)
                            .map_err(|e| Fault::new(format!("invalid callback ABI: {e}")))?;
                        if import
                            .callback_parameters
                            .insert(index.into(), abi)
                            .is_some()
                        {
                            return Err(Fault::new("duplicate callback ABI"));
                        }
                    } else {
                        let abi = serde_json::from_str(rest).map_err(|e| {
                            Fault::new(format!("invalid returned Function ABI: {e}"))
                        })?;
                        if import.function_return.replace(Box::new(abi)).is_some() {
                            return Err(Fault::new("duplicate returned Function ABI"));
                        }
                    }
                } else if matches!(word, ".foreign" | ".pinvoke") {
                    if pending.function.pinvoke.is_some()
                        || !pending.function.body.is_empty()
                        || !pending.labels.is_empty()
                    {
                        return Err(Fault::new(
                            "expected one native import directive before any body",
                        ));
                    }
                    let mut strings =
                        serde_json::Deserializer::from_str(rest).into_iter::<String>();
                    let library = strings
                        .next()
                        .ok_or_else(|| Fault::new("expected quoted native library"))?
                        .map_err(|_| Fault::new("expected quoted native library"))?;
                    let entry_point = strings
                        .next()
                        .ok_or_else(|| Fault::new("expected quoted native entry point"))?
                        .map_err(|_| Fault::new("expected quoted native entry point"))?;
                    let options: Vec<_> =
                        rest[strings.byte_offset()..].split_whitespace().collect();
                    let calling_convention = match options.first().copied() {
                        Some("cdecl") => crate::metadata::CallingConvention::Cdecl,
                        Some("system") => crate::metadata::CallingConvention::System,
                        _ => return Err(Fault::new("expected cdecl or system calling convention")),
                    };
                    let string_marshalling = match &options[1..] {
                        [] => None,
                        ["utf8"] => Some(crate::metadata::NativeStringMarshalling::Utf8),
                        ["utf16"] => Some(crate::metadata::NativeStringMarshalling::Utf16),
                        _ => return Err(Fault::new("expected optional utf8 or utf16")),
                    };
                    pending.function.pinvoke = Some(crate::metadata::NativeImport {
                        library,
                        entry_point,
                        calling_convention,
                        string_marshalling,
                        parameter_marshalling: Default::default(),
                        return_marshalling: None,
                        callback_parameters: Default::default(),
                        function_return: None,
                    });
                } else if word == ".override" {
                    if !pending.function.body.is_empty() || !pending.labels.is_empty() {
                        return Err(Fault::new(".override must precede instructions"));
                    }
                    pending
                        .function
                        .interface_implementations
                        .push(parse_function_ref(rest)?);
                } else if word == ".methodimpl" {
                    if pending.function.impl_flags != 0 {
                        return Err(Fault::new("expected one .methodimpl directive"));
                    }
                    if !pending.function.body.is_empty() || !pending.labels.is_empty() {
                        return Err(Fault::new(".methodimpl must precede any body"));
                    }
                    pending.function.impl_flags = match rest {
                        "InternalCall" => crate::metadata::INTERNAL_CALL,
                        "NoInlining" => crate::metadata::NO_INLINING,
                        "AggressiveInlining" => crate::metadata::AGGRESSIVE_INLINING,
                        "NoInlining|AggressiveInlining" | "AggressiveInlining|NoInlining" => {
                            crate::metadata::INLINING_FLAGS
                        }
                        _ => return Err(Fault::new("unsupported method implementation flags")),
                    };
                } else if word == ".param" || word == ".local" {
                    if !pending.function.body.is_empty() || !pending.labels.is_empty() {
                        return Err(Fault::new(
                            "parameters and locals must precede instructions",
                        ));
                    }
                    if word == ".param" && pending.inline_parameters {
                        return Err(Fault::new(
                            "inline parameters cannot be combined with .param",
                        ));
                    }
                    let (name, ty) = parse_slot(rest)?;
                    if word == ".param" {
                        pending.function.parameters.push(ty);
                        pending.function.parameter_names.push(name);
                    } else {
                        pending.function.locals.push(ty);
                        pending.function.local_names.push(name);
                    }
                } else if let Some(label) = line.strip_suffix(':') {
                    identifier(label)?;
                    if pending
                        .labels
                        .insert(label.into(), pending.function.body.len())
                        .is_some()
                    {
                        return Err(Fault::new("duplicate label"));
                    }
                } else {
                    if let Some(instruction) =
                        parse_compact_instruction(word, rest, &pending.function)?
                    {
                        pending.function.body.push(instruction);
                        return Ok(());
                    }
                    let pc = pending.function.body.len();
                    let argument = match word {
                        "unaligned." => Some(serde_json::json!(
                            rest.parse::<u8>()
                                .map_err(|_| Fault::new("expected unaligned. 1, 2, or 4"))?
                        )),
                        "ldc.i4" => Some(serde_json::json!(
                            rest.parse::<i32>()
                                .map_err(|_| Fault::new("expected Int32 literal"))?
                        )),
                        "ldc.i8" => Some(serde_json::json!(
                            rest.parse::<i64>()
                                .map_err(|_| Fault::new("expected Int64 literal"))?
                        )),
                        "ldc.r4" => Some(serde_json::json!({"bits":
                            rest.parse::<f32>().map_err(|_| Fault::new("expected Float32 literal"))?.to_bits()
                        })),
                        "ldc.r8" => Some(serde_json::json!({"bits":
                            rest.parse::<f64>().map_err(|_| Fault::new("expected Float64 literal"))?.to_bits()
                        })),
                        "ldc.bool" => Some(serde_json::json!(
                            rest.parse::<bool>()
                                .map_err(|_| Fault::new("expected true or false"))?
                        )),
                        "ldstr" | "fault" => Some(serde_json::json!(
                            serde_json::from_str::<String>(rest)
                                .map_err(|_| Fault::new("expected JSON-quoted string"))?
                        )),
                        "ldarg" | "ldarga" | "starg" | "ldloc" | "ldloca" | "stloc"
                        | "local.reset" => Some(serde_json::json!(resolve_slot(
                            &pending.function,
                            word,
                            rest
                        )?)),
                        "ldfld" | "stfld" | "ldflda" => {
                            let index = if let Ok(index) = rest.parse::<usize>() {
                                index
                            } else {
                                let (owner, field) = rest.split_once("::").ok_or_else(|| {
                                    Fault::new("expected field index or Type::Field")
                                })?;
                                let owner = bind_type_parameters(
                                    bind_parameters(
                                        parse_type(owner)?,
                                        &pending.function.generic_parameters,
                                        true,
                                    ),
                                    &typedef
                                        .as_ref()
                                        .map(|d| d.generic_parameters.clone())
                                        .unwrap_or_default(),
                                );
                                let field = field.trim();
                                identifier(field)?;
                                field_fixups.push((
                                    module.functions.len(),
                                    pc,
                                    owner,
                                    field.into(),
                                    line_number,
                                ));
                                0
                            };
                            Some(serde_json::json!(index))
                        }
                        "br" | "brtrue" | "brfalse" | "beq" | "bne.un" | "bgt" | "bgt.un"
                        | "blt" | "blt.un" | "bge" | "bge.un" | "ble" | "ble.un" => {
                            identifier(rest)?;
                            pending.branches.push((pc, None, rest.into(), line_number));
                            Some(serde_json::json!(0))
                        }
                        "switch" => {
                            let labels = rest
                                .strip_prefix('(')
                                .and_then(|s| s.strip_suffix(')'))
                                .ok_or_else(|| {
                                Fault::new("expected switch (Label, Label, ...)")
                            })?;
                            let mut targets = vec![];
                            if !labels.trim().is_empty() {
                                for label in labels.split(',') {
                                    let label = label.trim();
                                    identifier(label)?;
                                    pending.branches.push((
                                        pc,
                                        Some(targets.len()),
                                        label.into(),
                                        line_number,
                                    ));
                                    targets.push(0usize);
                                }
                            }
                            Some(serde_json::json!(targets))
                        }
                        "callself" => {
                            let (ty, target) = rest.split_once(" = ").ok_or_else(|| {
                                Fault::new("expected callself Type = Target(...)")
                            })?;
                            let (borrowed, ty) = ty
                                .trim()
                                .strip_prefix("borrow ")
                                .map_or((false, ty.trim()), |ty| (true, ty));
                            Some(
                                serde_json::json!({"borrowed": borrowed, "self_type": parse_type(ty)?, "target": parse_function_ref(target.trim())?}),
                            )
                        }
                        "function.bind.native" => {
                            let (ty, abi) = rest.split_once(" = ").ok_or_else(|| {
                                Fault::new("expected function.bind.native Type = ABI JSON")
                            })?;
                            let abi: crate::metadata::NativeAbi =
                                serde_json::from_str(abi).map_err(|e| Fault::new(e.to_string()))?;
                            Some(
                                serde_json::json!({"function_type": parse_type(ty.trim())?, "abi": abi}),
                            )
                        }
                        "function.bind" => {
                            let (ty, target) = rest.split_once(" = ").ok_or_else(|| {
                                Fault::new("expected function.bind Type = Target(...)")
                            })?;
                            Some(
                                serde_json::json!({"function_type": parse_type(ty.trim())?, "target": parse_function_ref(target.trim())?}),
                            )
                        }
                        "call" | "callvirt" | "newobj.ctor" => Some(
                            serde_json::to_value(parse_function_ref(rest)?)
                                .map_err(|e| Fault::new(e.to_string()))?,
                        ),
                        "newobj" if rest.contains('(') => Some(
                            serde_json::to_value(parse_function_ref(rest)?)
                                .map_err(|e| Fault::new(e.to_string()))?,
                        ),
                        "newobj" => Some(
                            serde_json::to_value(parse_type(rest)?)
                                .map_err(|e| Fault::new(e.to_string()))?,
                        ),
                        "sizeof" | "alignof" | "heap.alloc" | "ptr.null" | "ptr.cast"
                        | "ptr.fromint" | "ldobj" | "stobj" | "cpobj" | "initobj" | "box"
                        | "value.pack" | "value.is" | "value.unpack" | "ldtoken" | "castclass"
                        | "isinst" | "unbox.any" | "interface.borrow" | "newarr" | "array.new"
                        | "array.alloc" | "array.reserve" | "array.create" | "ldelem"
                        | "stelem" | "ldelema" => Some(
                            serde_json::to_value(parse_type(rest)?)
                                .map_err(|e| Fault::new(e.to_string()))?,
                        ),
                        _ => {
                            if !rest.is_empty() {
                                return Err(Fault::new("unexpected instruction operand"));
                            }
                            None
                        }
                    };
                    let opcode = if word == "newobj" && rest.contains('(') {
                        "newobj.ctor"
                    } else {
                        word
                    };
                    let mut json = serde_json::json!({"op": opcode});
                    if let Some(argument) = argument {
                        json["arg"] = argument;
                    }
                    pending.function.body.push(
                        serde_json::from_value(json)
                            .map_err(|e| Fault::new(format!("invalid instruction: {e}")))?,
                    );
                }
                return Ok(());
            }
            match word {
                ".assembly" => {
                    module.assemblies.push(
                        serde_json::from_str(rest)
                            .map_err(|e| Fault::new(format!("invalid .assembly: {e}")))?,
                    );
                }
                ".module" => {
                    identifier(rest)?;
                    if !module.name.is_empty() {
                        return Err(Fault::new("duplicate .module"));
                    }
                    module.name = rest.into();
                }
                ".entry" => {
                    identifier(rest)?;
                    if !module.entry.is_empty() {
                        return Err(Fault::new("duplicate .entry"));
                    }
                    module.entry = rest.into();
                }
                ".references" => {
                    if module.references.is_some() {
                        return Err(Fault::new("duplicate .references"));
                    }
                    let names = rest
                        .strip_prefix('(')
                        .and_then(|s| s.strip_suffix(')'))
                        .ok_or_else(|| Fault::new("expected .references (Module, ...)"))?;
                    let mut references = Vec::new();
                    if !names.trim().is_empty() {
                        for name in names.split(',') {
                            references.push(parse_module_reference(name.trim())?);
                        }
                    }
                    module.references = Some(references);
                }
                ".revision" => {
                    if module.revision.is_some() || !crate::metadata::valid_revision(rest) {
                        return Err(Fault::new("invalid or duplicate .revision"));
                    }
                    module.revision = Some(rest.into());
                }
                ".type" | ".interface" => {
                    let (visibility, rest) = match rest.split_once(char::is_whitespace) {
                        Some(("public", rest)) => {
                            (crate::metadata::Visibility::Public, rest.trim())
                        }
                        Some(("internal", rest)) => {
                            (crate::metadata::Visibility::Internal, rest.trim())
                        }
                        Some(("private", rest)) => {
                            (crate::metadata::Visibility::Private, rest.trim())
                        }
                        _ => (crate::metadata::Visibility::Public, rest),
                    };
                    let (is_reference_type, rest) = if word == ".type" {
                        rest.strip_prefix("class ")
                            .map_or((false, rest), |rest| (true, rest.trim()))
                    } else {
                        (false, rest)
                    };
                    let (is_abstract, rest) = rest
                        .strip_prefix("abstract ")
                        .map_or((false, rest), |rest| (true, rest.trim()));
                    let (mut name, generic_parameters) = parse_type_declaration(rest)?;
                    if let Some(parent) = typedef.take() {
                        if name.contains('.') {
                            return Err(Fault::new(
                                "nested type declaration requires a simple name",
                            ));
                        }
                        if enclosing_types.len() >= 31 {
                            return Err(Fault::new("type ownership nesting exceeds 32"));
                        }
                        name = format!("{}.{}", parent.name, name);
                        nesting_fixups.push((
                            name.clone(),
                            generic_parameters.len(),
                            parent.name.clone(),
                            parent.generic_parameters.len(),
                        ));
                        enclosing_types.push(parent);
                    }
                    let ty = Type::from_name(&name);
                    typedef = Some(TypeDef {
                        memory_view: None,
                        before_field_init: false,
                        native_interface: None,
                        native_object_root: false,
                        native_array_element: None,
                        #[cfg(feature = "native-metadata")]
                        native_memory_view_element: None,
                        native_string_view: false,
                        native_access_definition: None,
                        static_fields: vec![],
                        literal_fields: vec![],
                        primitive_reference: false,
                        is_reference_type,
                        enum_info: None,
                        visibility,
                        definition: None,
                        declaring_type: None,
                        custom_attributes: vec![],
                        origin: None,
                        name: ty.definition_name().unwrap_or(&name).into(),
                        generic_parameters,
                        associated_type: None,
                        associated_types: Vec::new(),
                        callable_signature: None,
                        generic_variance: vec![],
                        generic_constraints: vec![],
                        fields: vec![],
                        implements: vec![],
                        base: None,
                        is_abstract,
                        is_sealed: false,
                        is_closed_hierarchy: false,
                        properties: vec![],
                        packing: None,
                        minimum_size: None,
                        representation: if word == ".interface" {
                            Representation::Interface
                        } else if ty.is_primitive() {
                            Representation::Runtime
                        } else {
                            Representation::Record
                        },
                    });
                }
                ".function" | ".method" => {
                    let (visibility, rest) = match rest.split_once(char::is_whitespace) {
                        Some(("public", rest)) => {
                            (crate::metadata::Visibility::Public, rest.trim())
                        }
                        Some(("internal", rest)) => {
                            (crate::metadata::Visibility::Internal, rest.trim())
                        }
                        Some(("protected", rest)) => {
                            (crate::metadata::Visibility::Protected, rest.trim())
                        }
                        Some(("private", rest)) => {
                            (crate::metadata::Visibility::Private, rest.trim())
                        }
                        _ => (crate::metadata::Visibility::Public, rest),
                    };
                    let (owner, instance, declaration) = if word == ".method" {
                        let def = typedef
                            .as_ref()
                            .ok_or_else(|| Fault::new(".method requires an enclosing .type"))?;
                        let (kind, signature) =
                            rest.split_once(char::is_whitespace).ok_or_else(|| {
                                Fault::new("expected .method static/instance Name(...) -> Type")
                            })?;
                        if kind != "static" && kind != "instance" {
                            return Err(Fault::new("expected static or instance method"));
                        }
                        (Some(def.open_type()), kind == "instance", signature.trim())
                    } else {
                        (None, false, rest)
                    };
                    let (is_abstract, declaration) = declaration
                        .strip_prefix("abstract ")
                        .map_or((false, declaration), |rest| (true, rest.trim()));
                    let (is_virtual, is_override, declaration) =
                        if let Some(rest) = declaration.strip_prefix("virtual ") {
                            (true, false, rest.trim())
                        } else if let Some(rest) = declaration.strip_prefix("override ") {
                            (true, true, rest.trim())
                        } else {
                            (false, false, declaration)
                        };
                    let (receiver_readonly, declaration) =
                        match declaration.strip_prefix("readonly ") {
                            Some(rest) => (true, rest.trim()),
                            None => (false, declaration),
                        };
                    let (receiver_byref, declaration) = match declaration.strip_prefix("byref ") {
                        Some(rest) => (true, rest.trim()),
                        None => (false, declaration),
                    };
                    let (name, result) = declaration
                        .split_once("->")
                        .ok_or_else(|| Fault::new("expected .function Name -> Type"))?;
                    let inline_parameters = name.contains('(');
                    let (
                        target,
                        parameter_names,
                        out_parameters,
                        out_when_true,
                        readonly_parameters,
                    ) = if inline_parameters {
                        parse_callable(name.trim(), true)?
                    } else {
                        identifier(name.trim())?;
                        (
                            FunctionRef {
                                import: None,
                                definition: None,
                                name: name.trim().into(),
                                generic_arguments: vec![],
                                parameters: vec![],
                                owner: None,
                                instance: false,
                            },
                            vec![],
                            vec![],
                            vec![],
                            vec![],
                        )
                    };
                    if target.owner.is_some() || target.instance {
                        return Err(Fault::new(
                            "declaration names must not contain an owner or instance prefix",
                        ));
                    }
                    if owner.is_some()
                        && target.name.contains('.')
                        && target.name != ".ctor"
                        && visibility != crate::metadata::Visibility::Private
                    {
                        return Err(Fault::new(
                            "method name must be unqualified within its type",
                        ));
                    }
                    let name = match &owner {
                        Some(ty) => format!(
                            "{}.{}",
                            ty.definition_name()
                                .ok_or_else(|| Fault::new("invalid method owner"))?,
                            target.name
                        ),
                        None => target.name,
                    };
                    function = Some(PendingFunction {
                        function: Function {
                            native_interface_slot: None,
                            function_type: None,
                            boxed_arguments: None,
                            value_default_slot: None,
                            projects_callable_binding: false,
                            namespace: String::new(),
                            sequence_points: vec![],
                            visibility,
                            definition: None,
                            custom_attributes: vec![],
                            origin: None,
                            name,
                            owner,
                            instance,
                            parameters: target.parameters,
                            parameter_names,
                            parameter_defaults: vec![],
                            out_parameters,
                            out_when_true,
                            readonly_parameters,
                            receiver_byref,
                            receiver_readonly,
                            is_virtual: is_virtual || is_abstract,
                            is_override,
                            interface_implementations: vec![],
                            generic_constraints: vec![],
                            generic_parameters: target
                                .generic_arguments
                                .iter()
                                .enumerate()
                                .map(|(index, ty)| match ty {
                                    Type::Named(name)
                                        if crate::metadata::valid_source_slot_name(name) =>
                                    {
                                        Ok(Some(name.clone()))
                                    }
                                    Type::MethodTypeParameter(i) if *i as usize == index => {
                                        Ok(None)
                                    }
                                    _ => Err(Fault::new(
                                        "expected method type parameter name or !!index",
                                    )),
                                })
                                .collect::<Result<_, _>>()?,
                            generic_arguments: vec![],
                            is_abstract,
                            no_result: matches!(result.trim(), "void" | "System.Void"),
                            returns: parse_type(result)?,
                            locals: vec![],
                            local_names: vec![],
                            body: vec![],
                            impl_flags: 0,
                            pinvoke: None,
                        },
                        labels: HashMap::new(),
                        branches: vec![],
                        inline_parameters,
                    });
                }
                _ => return Err(Fault::new("expected .module, .entry, .type or .function")),
            }
            Ok(())
        })();
        result.map_err(|error| Fault::new(format!("line {line_number}: {}", error.message)))?;
    }
    if function.is_some() || typedef.is_some() {
        return Err(Fault::new("missing .end"));
    }
    if module.name.is_empty() {
        return Err(Fault::new(".module is required"));
    }
    module.normalize_definition_ids()?;
    for (child, arity, parent, parent_arity) in nesting_fixups {
        let owner = module
            .types
            .iter()
            .find(|def| def.name == parent && def.generic_parameters.len() == parent_arity)
            .and_then(|def| def.definition.clone())
            .ok_or_else(|| Fault::new("missing nested type owner"))?;
        for def in &mut module.types {
            if def.name == child && def.generic_parameters.len() == arity {
                def.declaring_type = Some(owner.clone());
            }
        }
    }
    crate::metadata_origin::validate(&module)?;
    Ok((module, field_fixups))
}

fn resolve_fields(
    module: &mut Module,
    context: &Module,
    field_fixups: Vec<FieldFixup>,
) -> Result<(), Fault> {
    let context = crate::scope::normalize_module(context, context)?;
    // Resolve after all declarations, including other modules in a source group.
    for (function, pc, owner, name, line) in field_fixups {
        let owner = crate::scope::normalize_type(&context, &owner)?;
        // Field instructions retain only the resolved index, so validate source
        // parameter references here before that owner spelling is erased.
        let type_arity = module.functions[function]
            .owner
            .as_ref()
            .and_then(|t| context.type_definition(t))
            .map_or(0, |d| d.generic_parameters.len());
        let type_parameters = vec![Type::Void; type_arity];
        let method_parameters =
            vec![Type::Void; module.functions[function].generic_parameters.len()];
        owner.substitute_parameters(Some(&type_parameters), Some(&method_parameters))?;
        // Field fixups need layout, not full interface validation: standalone source
        // has not been linked with System yet. Complete signature checks follow linking.
        crate::constraints::check_known_type(&context, &owner, 0)?;
        let fields = (if matches!(owner, Type::Tuple(_)) {
            crate::vm::record_fields(&context, &owner, 0)
        } else {
            crate::inheritance::fields(&context, &owner)
        })
        .map_err(|e| {
            Fault::new(format!(
                "line {line}: invalid field owner {owner:?}: {}",
                e.message
            ))
        })?;
        for field in &fields {
            crate::constraints::check_known_type(&context, &field.ty, 0)?;
        }
        let index = fields
            .iter()
            .position(|field| field.name == name)
            .ok_or_else(|| {
                Fault::new(format!("line {line}: unknown field {name:?} on {owner:?}"))
            })?;
        crate::references::check_type(&context, module, &owner)?;
        match &mut module.functions[function].body[pc] {
            Instruction::Field(slot)
            | Instruction::SetField(slot)
            | Instruction::FieldAddress(slot) => *slot = index,
            _ => return Err(Fault::new("invalid field fixup")),
        }
    }
    Ok(())
}

fn identifier(text: &str) -> Result<(), Fault> {
    if text.is_empty()
        || !text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'))
    {
        Err(Fault::new(format!("invalid identifier {text:?}")))
    } else {
        Ok(())
    }
}

fn parse_module_reference(text: &str) -> Result<crate::metadata::ModuleReference, Fault> {
    if let Some((name, revision)) = text.split_once('#') {
        identifier(name)?;
        if !crate::metadata::valid_revision(revision) {
            return Err(Fault::new("invalid module revision"));
        }
        Ok(crate::metadata::ModuleReference::Exact {
            name: name.into(),
            revision: revision.into(),
        })
    } else {
        identifier(text)?;
        Ok(text.into())
    }
}

pub fn parse_type(text: &str) -> Result<Type, Fault> {
    fn parse(text: &str, depth: usize) -> Result<Type, Fault> {
        if depth > 32 {
            return Err(Fault::new("type nesting exceeds 32"));
        }
        let text = text.trim();
        if text == "noresult" || text.starts_with("noresult ") {
            return Err(Fault::new("obsolete noresult spelling; use void"));
        }
        if let Some(element) = text
            .strip_prefix("arrayref<")
            .and_then(|t| t.strip_suffix('>'))
        {
            return Ok(Type::ArrayRef(Box::new(parse(element, depth + 1)?)));
        }
        if let Some(element) = text.strip_suffix("[]") {
            return Ok(Type::Array(Box::new(parse(element, depth + 1)?)));
        }
        if let Some(rest) = text.strip_prefix("readonly ") {
            return match parse(rest, depth + 1)? {
                Type::ByRef(target) => Ok(Type::ReadOnlyByRef(target)),
                _ => Err(Fault::new("readonly type requires a managed reference")),
            };
        }
        if let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
            if !inner.trim().starts_with("readonly ") {
                return Err(Fault::new("type grouping requires a readonly signature"));
            }
            return parse(inner, depth + 1);
        }
        if let Some(index) = text.strip_prefix("!!") {
            if !text.ends_with('*') && !text.ends_with('&') && !text.ends_with("[]") {
                return Ok(Type::MethodTypeParameter(
                    index
                        .parse()
                        .map_err(|_| Fault::new("expected method parameter index !!0"))?,
                ));
            }
        }
        if let Some(index) = text.strip_prefix('!') {
            // Pointer suffixes are parsed first below; !0* is not a bare index.
            if !text.ends_with('*') && !text.ends_with('&') && !text.ends_with("[]") {
                return Ok(Type::TypeParameter(
                    index
                        .parse()
                        .map_err(|_| Fault::new("expected type parameter index !0"))?,
                ));
            }
        }
        if let Some(element) = text.strip_suffix('&') {
            return Ok(Type::ByRef(Box::new(parse(element, depth + 1)?)));
        }
        if let Some(element) = text.strip_suffix('*') {
            return Ok(Type::Ptr(Box::new(parse(element, depth + 1)?)));
        }
        if let Some(scoped) = text.strip_prefix('[') {
            let (module, rest) = scoped
                .split_once(']')
                .ok_or_else(|| Fault::new("unclosed module scope"))?;
            identifier(module)?;
            let (name, arguments) = match parse(rest, depth + 1)? {
                Type::Constructed {
                    definition,
                    arguments,
                } => (definition, arguments),
                ty => (
                    ty.definition_name()
                        .ok_or_else(|| Fault::new("module scope requires a named type definition"))?
                        .to_owned(),
                    vec![],
                ),
            };
            return Ok(Type::Scoped {
                module: module.into(),
                name,
                arguments,
            });
        }
        if let Some((name, args)) = text.split_once('<') {
            let args = args
                .strip_suffix('>')
                .ok_or_else(|| Fault::new("unclosed generic type"))?;
            let mut nesting = 0i32;
            let mut start = 0;
            let mut parts = vec![];
            for (index, character) in args.char_indices() {
                match character {
                    '<' => nesting += 1,
                    '>' => nesting -= 1,
                    ',' if nesting == 0 => {
                        parts.push(&args[start..index]);
                        start = index + 1;
                    }
                    _ => (),
                }
                if nesting < 0 {
                    return Err(Fault::new("unbalanced generic type"));
                }
            }
            if nesting != 0 {
                return Err(Fault::new("unbalanced generic type"));
            }
            parts.push(&args[start..]);
            return match (name.trim(), parts.as_slice()) {
                ("tuple", parts) => {
                    if parts.is_empty() || parts.len() > 256 {
                        return Err(Fault::new("tuple signature requires one to 256 elements"));
                    }
                    Ok(Type::Tuple(
                        parts
                            .iter()
                            .map(|p| parse(p, depth + 1))
                            .collect::<Result<Vec<_>, _>>()?
                            .into(),
                    ))
                }
                ("union" | "intersection", parts) => {
                    let parts = parts
                        .iter()
                        .map(|p| parse(p, depth + 1))
                        .collect::<Result<Vec<_>, _>>()?;
                    let ty = if name.trim() == "union" {
                        Type::Union(parts)
                    } else {
                        Type::Intersection(parts)
                    };
                    crate::compositions::check_shape(&ty)?;
                    Ok(ty)
                }
                ("fn", parts) => {
                    let (result, parameters) = parts
                        .split_last()
                        .ok_or_else(|| Fault::new("Function requires a result type"))?;
                    let mut shape = crate::metadata::FunctionType {
                        parameters: vec![],
                        returns: parse(result, depth + 1)?,
                        no_result: matches!(result.trim(), "void" | "System.Void"),
                        out_parameters: vec![],
                        out_when_true: vec![],
                    };
                    for (i, part) in parameters.iter().enumerate() {
                        let part = part.trim();
                        let part = if let Some(rest) = part.strip_prefix("out ") {
                            shape.out_parameters.push(i);
                            rest
                        } else if let Some(rest) = part.strip_prefix("outtrue ") {
                            shape.out_when_true.push(i);
                            rest
                        } else {
                            part
                        };
                        shape.parameters.push(parse(part, depth + 1)?);
                    }
                    shape.validate()?;
                    Ok(Type::Function(Box::new(shape)))
                }
                ("InterfaceRef", [t]) => Ok(Type::InterfaceRef(Box::new(parse(t, depth + 1)?))),
                ("Ptr", [t]) => Ok(Type::Ptr(Box::new(parse(t, depth + 1)?))),
                ("Ref" | "Ptr" | "InterfaceRef", _) => {
                    Err(Fault::new("incorrect built-in generic arity"))
                }
                _ => {
                    identifier(name.trim())?;
                    Ok(Type::Constructed {
                        definition: name.trim().into(),
                        arguments: parts
                            .iter()
                            .map(|part| parse(part, depth + 1))
                            .collect::<Result<_, _>>()?,
                    })
                }
            };
        }
        identifier(text)?;
        Ok(Type::from_name(text))
    }
    parse(text, 0)
}

/// Parse an explicit call signature, including nested constructed parameter types.
pub fn parse_function_ref(text: &str) -> Result<FunctionRef, Fault> {
    parse_callable(text, false).map(|(target, _, _, _, _)| target)
}

fn parse_method_name(text: &str) -> Result<(String, Vec<Type>), Fault> {
    if text.contains('<') {
        match parse_type(text)? {
            Type::Constructed {
                definition,
                arguments,
            } => Ok((definition, arguments)),
            _ => Err(Fault::new("expected generic method name")),
        }
    } else {
        identifier(text)?;
        Ok((text.to_owned(), vec![]))
    }
}

type Callable = (
    FunctionRef,
    Vec<Option<String>>,
    Vec<usize>,
    Vec<usize>,
    Vec<usize>,
);
fn parse_callable(text: &str, named: bool) -> Result<Callable, Fault> {
    let (text, definition) = if !named {
        if let Some((signature, identity)) = text.rsplit_once('@') {
            let (module, index) = identity
                .trim()
                .split_once(':')
                .ok_or_else(|| Fault::new("expected @ Module:index"))?;
            let module = parse_module_reference(module.trim())?;
            let index = index
                .trim()
                .parse::<u32>()
                .map_err(|_| Fault::new("expected unsigned definition index"))?;
            (
                signature.trim(),
                Some(crate::metadata::MemberId {
                    module: module.name().into(),
                    revision: module.revision().map(str::to_owned),
                    index,
                }),
            )
        } else {
            (text, None)
        }
    } else {
        (text, None)
    };
    let (name, parameters) = text.trim().split_once('(').ok_or_else(|| {
        Fault::new("call requires an explicit signature: Name(Type, ...) or Name()")
    })?;
    let (instance, name) = match name.trim().strip_prefix("instance ") {
        Some(name) => (true, name.trim()),
        None => (false, name.trim()),
    };
    let (owner, name, generic_arguments) = if let Some((owner, member)) = name.split_once("::") {
        let (member, generic_arguments) = parse_method_name(member.trim())?;
        if member.trim().contains('.') && !matches!(member.trim(), ".ctor" | ".cctor") {
            return Err(Fault::new("expected an unqualified member name"));
        }
        let owner = parse_type(owner)?;
        let full_name = format!(
            "{}.{}",
            match &owner {
                Type::Constructed { definition, .. } => definition.as_str(),
                Type::Scoped { name, .. } => name.as_str(),
                Type::Function(_) => "$Function",
                _ => owner
                    .definition_name()
                    .ok_or_else(|| Fault::new("invalid method owner"))?,
            },
            member.trim()
        );
        (Some(owner), full_name, generic_arguments)
    } else {
        let (name, generic_arguments) = parse_method_name(name)?;
        (None, name, generic_arguments)
    };
    let parameters = parameters
        .strip_suffix(')')
        .ok_or_else(|| Fault::new("unclosed call signature"))?;
    let mut types = vec![];
    let mut names = vec![];
    let mut out_parameters = vec![];
    let mut out_when_true = vec![];
    let mut readonly_parameters = vec![];
    let mut parameter = |text: &str| -> Result<(), Fault> {
        let text = if named {
            if let Some(rest) = text.trim().strip_prefix("readonly ") {
                readonly_parameters.push(types.len());
                rest.trim()
            } else if let Some(rest) = text.trim().strip_prefix("out(true) ") {
                out_when_true.push(types.len());
                rest.trim()
            } else if let Some(rest) = text.trim().strip_prefix("out ") {
                out_parameters.push(types.len());
                rest.trim()
            } else {
                text
            }
        } else {
            text
        };
        let (name, ty) = if named {
            parse_slot(text)?
        } else {
            (None, parse_type(text)?)
        };
        names.push(name);
        types.push(ty);
        Ok(())
    };
    if !parameters.trim().is_empty() {
        let mut nesting = 0i32;
        let mut start = 0;
        for (index, character) in parameters.char_indices() {
            match character {
                '<' => nesting += 1,
                '>' => nesting -= 1,
                ',' if nesting == 0 => {
                    parameter(&parameters[start..index])?;
                    start = index + 1;
                }
                _ => (),
            }
            if nesting < 0 {
                return Err(Fault::new("unbalanced call parameter type"));
            }
        }
        if nesting != 0 {
            return Err(Fault::new("unbalanced call parameter type"));
        }
        parameter(&parameters[start..])?;
    }
    Ok((
        FunctionRef {
            import: None,
            definition,
            name,
            owner,
            instance,
            generic_arguments,
            parameters: types,
        },
        names,
        out_parameters,
        out_when_true,
        readonly_parameters,
    ))
}

fn parse_slot(text: &str) -> Result<(Option<String>, Type), Fault> {
    let text = text.trim();
    // Try the complete type first: whitespace inside generic arguments and
    // between pointer suffixes does not introduce a name.
    if let Ok(ty) = parse_type(text) {
        return Ok((None, ty));
    }
    let (ty, name) = text
        .rsplit_once(char::is_whitespace)
        .ok_or_else(|| Fault::new("expected Type or Type name"))?;
    if !crate::metadata::valid_source_slot_name(name) {
        return Err(Fault::new("invalid parameter/local name"));
    }
    Ok((Some(name.into()), parse_type(ty)?))
}

fn resolve_slot(function: &Function, op: &str, operand: &str) -> Result<usize, Fault> {
    if let Ok(index) = operand.parse::<usize>() {
        return Ok(index);
    }
    if matches!(op, "ldarg" | "ldarga" | "starg") && function.instance && operand == "this" {
        return Ok(0);
    }
    let (names, offset) = if matches!(op, "ldarg" | "ldarga" | "starg") {
        (&function.parameter_names, usize::from(function.instance))
    } else {
        (&function.local_names, 0)
    };
    names
        .iter()
        .position(|name| name.as_deref() == Some(operand))
        .map(|index| index + offset)
        .ok_or_else(|| {
            Fault::new(format!(
                "unknown {} name {operand:?}",
                if matches!(op, "ldarg" | "ldarga" | "starg") {
                    "parameter"
                } else {
                    "local"
                }
            ))
        })
}

/// Compact source spellings normalize to one canonical metadata instruction.
fn parse_compact_instruction(
    word: &str,
    operand: &str,
    function: &Function,
) -> Result<Option<Instruction>, Fault> {
    if word == "ldreceiver" {
        let words = operand.split_whitespace().collect::<Vec<_>>();
        if !(words.len() == 2 || words.len() == 3 && words[2] == "readonly") {
            return Err(Fault::new("expected ldreceiver arg|local slot [readonly]"));
        }
        let argument = match words[0] {
            "arg" => true,
            "local" => false,
            _ => return Err(Fault::new("receiver source must be arg or local")),
        };
        return Ok(Some(Instruction::Receiver {
            argument,
            index: resolve_slot(function, if argument { "ldarg" } else { "ldloc" }, words[1])?,
            readonly_value: words.len() == 3,
        }));
    }
    if word == "ldc.i4.s" {
        let value = operand
            .parse::<i8>()
            .map_err(|_| Fault::new("ldc.i4.s requires a signed 8-bit literal"))?;
        return Ok(Some(Instruction::Int(value as i32)));
    }
    if let Some(suffix) = word.strip_prefix("ldc.i4.") {
        let value = match suffix {
            "m1" => -1,
            "0" => 0,
            "1" => 1,
            "2" => 2,
            "3" => 3,
            "4" => 4,
            "5" => 5,
            "6" => 6,
            "7" => 7,
            "8" => 8,
            _ => return Err(Fault::new("invalid compact Int32 opcode")),
        };
        if !operand.is_empty() {
            return Err(Fault::new("compact constant has no operand"));
        }
        return Ok(Some(Instruction::Int(value)));
    }
    for base in ["ldarg", "starg", "ldloc", "stloc"] {
        let Some(suffix) = word.strip_prefix(base).and_then(|s| s.strip_prefix('.')) else {
            continue;
        };
        let index = if suffix == "s" {
            let index = resolve_slot(function, base, operand)?;
            if index > u8::MAX as usize {
                return Err(Fault::new("short slot index exceeds 255"));
            }
            index
        } else {
            if base == "starg" || !matches!(suffix, "0" | "1" | "2" | "3") {
                return Err(Fault::new("invalid compact slot opcode"));
            }
            if !operand.is_empty() {
                return Err(Fault::new("compact slot opcode has no operand"));
            }
            suffix.parse::<usize>().unwrap()
        };
        return Ok(Some(match base {
            "ldarg" => Instruction::Arg(index),
            "starg" => Instruction::StoreArg(index),
            "ldloc" => Instruction::Load(index),
            "stloc" => Instruction::Store(index),
            _ => unreachable!(),
        }));
    }
    Ok(None)
}

fn parse_type_declaration(text: &str) -> Result<(String, Vec<Option<String>>), Fault> {
    let Some((name, parameters)) = text.split_once('<') else {
        identifier(text)?;
        return Ok((text.into(), vec![]));
    };
    let name = name.trim();
    identifier(name)?;
    let parameters = parameters
        .strip_suffix('>')
        .ok_or_else(|| Fault::new("unclosed type parameters"))?;
    let mut names = vec![];
    for parameter in parameters.split(',') {
        if names.len() > u16::MAX as usize {
            return Err(Fault::new("too many type parameters"));
        }
        let parameter = parameter.trim();
        if parameter == format!("!{}", names.len()) {
            names.push(None);
        } else if crate::metadata::valid_source_slot_name(parameter) {
            names.push(Some(parameter.into()));
        } else {
            return Err(Fault::new("expected type parameter name or its index"));
        }
    }
    Ok((name.into(), names))
}

fn bind_type_parameters(ty: Type, names: &[Option<String>]) -> Type {
    bind_parameters(ty, names, false)
}
pub(crate) fn bind_parameters(ty: Type, names: &[Option<String>], method: bool) -> Type {
    match ty {
        Type::Union(parts) => Type::Union(
            parts
                .into_iter()
                .map(|t| bind_parameters(t, names, method))
                .collect(),
        ),
        Type::Intersection(parts) => Type::Intersection(
            parts
                .into_iter()
                .map(|t| bind_parameters(t, names, method))
                .collect(),
        ),
        Type::Tuple(parts) => Type::Tuple(
            parts
                .map_types(|t| Ok(bind_parameters(t.clone(), names, method)))
                .expect("valid tuple names"),
        ),
        Type::Function(mut shape) => {
            shape.parameters = shape
                .parameters
                .into_iter()
                .map(|ty| bind_parameters(ty, names, method))
                .collect();
            shape.returns = bind_parameters(shape.returns, names, method);
            Type::Function(shape)
        }
        Type::Scoped {
            module,
            name,
            arguments,
        } => Type::Scoped {
            module,
            name,
            arguments: arguments
                .into_iter()
                .map(|t| bind_parameters(t, names, method))
                .collect(),
        },
        Type::Named(name) => names
            .iter()
            .position(|n| n.as_deref() == Some(&name))
            .map_or(Type::Named(name), |index| {
                if method {
                    Type::MethodTypeParameter(index as u16)
                } else {
                    Type::TypeParameter(index as u16)
                }
            }),
        Type::Constructed {
            definition,
            arguments,
        } => Type::Constructed {
            definition,
            arguments: arguments
                .into_iter()
                .map(|t| bind_parameters(t, names, method))
                .collect(),
        },
        Type::InterfaceRef(t) => Type::InterfaceRef(Box::new(bind_parameters(*t, names, method))),
        Type::ReadOnlyByRef(t) => Type::ReadOnlyByRef(Box::new(bind_parameters(*t, names, method))),
        Type::ByRef(t) => Type::ByRef(Box::new(bind_parameters(*t, names, method))),
        Type::Array(t) => Type::Array(Box::new(bind_parameters(*t, names, method))),
        Type::ArrayRef(t) => Type::ArrayRef(Box::new(bind_parameters(*t, names, method))),
        Type::Ptr(t) => Type::Ptr(Box::new(bind_parameters(*t, names, method))),
        other => other,
    }
}

fn parse_custom_attribute(text: &str) -> Result<crate::metadata::CustomAttribute, Fault> {
    let (target_token, text) = if let Some(rest) = text.strip_prefix("token ") {
        let (token, rest) = rest
            .split_once(' ')
            .ok_or_else(|| Fault::new("missing attribute target"))?;
        (
            Some(
                token
                    .parse::<u32>()
                    .map_err(|_| Fault::new("invalid attribute target token"))?,
            ),
            rest,
        )
    } else {
        (None, text)
    };
    #[derive(serde::Deserialize, Default)]
    #[serde(deny_unknown_fields)]
    struct Data {
        #[serde(default)]
        arguments: Vec<crate::metadata::AttributeArgument>,
        #[serde(default)]
        named_arguments: Vec<crate::metadata::CustomAttributeNamedArgument>,
    }
    let (constructor, data) = match text.split_once(" = ") {
        Some((constructor, payload)) => {
            let value: serde_json::Value = serde_json::from_str(payload)
                .map_err(|e| Fault::new(format!("invalid attribute arguments: {e}")))?;
            let data = if value.is_array() {
                Data {
                    arguments: serde_json::from_value(value)
                        .map_err(|e| Fault::new(format!("invalid attribute arguments: {e}")))?,
                    ..Data::default()
                }
            } else {
                serde_json::from_value(value)
                    .map_err(|e| Fault::new(format!("invalid attribute arguments: {e}")))?
            };
            (constructor, data)
        }
        None => (text, Data::default()),
    };
    Ok(crate::metadata::CustomAttribute {
        constructor: parse_function_ref(constructor)?,
        arguments: data.arguments,
        named_arguments: data.named_arguments,
        target_token,
    })
}
