use crate::{
    ExecutionOptions, Fault, Module, Value,
    metadata::{FunctionRef, Instruction as Op, Representation, Type},
};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub instructions: usize,
    pub frames: usize,
    pub stack: usize,
    /// Maximum simultaneously live managed heap objects, checked after collection.
    pub heap_objects: usize,
    /// Logical array payload budget across active frames and managed heap.
    pub array_elements: usize,
    pub array_bytes: usize,
    pub pointer_bytes: usize,
    pub pointer_allocations: usize,
    /// Per-worker successful result and captured output UTF-8 bytes; each line costs one extra byte.
    /// Excludes inputs, interpreter temporaries, diagnostics and allocator overhead.
    pub worker_result_bytes: usize,
    /// Maximum distinct Strings strongly retained by this execution's intern pool.
    pub intern_entries: usize,
    /// Maximum unique UTF-8 payload bytes in the intern pool, excluding allocation overhead.
    pub intern_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            instructions: 100_000,
            frames: 256,
            stack: 4096,
            heap_objects: 4096,
            array_elements: 65_536,
            array_bytes: 16 * 1024 * 1024,
            pointer_bytes: 16 * 1024 * 1024,
            pointer_allocations: 4096,
            worker_result_bytes: 1024 * 1024,
            intern_entries: 4096,
            intern_bytes: 1024 * 1024,
        }
    }
}

#[derive(Debug)]
pub struct Execution {
    pub value: Value,
    /// Captured lines when no host console is supplied; empty with live console I/O.
    pub output: Vec<String>,
    /// Exact stdout/stderr captured without a host console, including byte writes.
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// Objects reachable from the returned value; identities may contain gaps.
    pub heap: crate::ManagedHeap,
    pub memory: crate::memory::PointerHeap,
    /// Retains libraries for the lifetime of returned native addresses.
    pub native_libraries: Option<crate::interop::NativeLibraries>,
}

pub(crate) fn resolve(
    module: &Module,
    target: &FunctionRef,
) -> Result<crate::metadata::Function, Fault> {
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    let _scope = crate::framework_facts::allocation_scope(3);

    Ok(resolve_view::<false>(module, target)?.into_owned())
}

type MethodView<'a> = std::borrow::Cow<'a, crate::metadata::Function>;

/// Resolve an effective declaration for inspection. Candidate selection and
/// error-producing substitutions take the same path as executable resolution.
pub(crate) fn resolve_declaration<'m>(
    module: &'m Module,
    target: &FunctionRef,
) -> Result<MethodView<'m>, Fault> {
    resolve_view::<true>(module, target)
}

fn resolve_view<'m, const BORROW: bool>(
    module: &'m Module,
    target: &FunctionRef,
) -> Result<MethodView<'m>, Fault> {
    if let Some(owner @ Type::Function(_)) = &target.owner {
        let contract = if target.name == "$Function.get_Function" {
            crate::function_objects::function_getter(module, owner)?
        } else if let Some(name @ ("ToString" | "Equals" | "GetHashCode")) =
            target.name.strip_prefix("$Function.")
        {
            crate::function_objects::object_contract(module, owner, name)?
        } else {
            crate::function_objects::contract(module, owner)?
        };
        if target.name != contract.name
            || !target.instance
            || target.definition.is_some()
            || !target.generic_arguments.is_empty()
            || target.parameters != contract.parameters
        {
            return Err(Fault::new("invalid Function member reference"));
        }
        return Ok(MethodView::Owned(contract));
    }
    if let Some(indexes) = crate::runtime_lookup::functions(module, &target.name) {
        resolve_candidates::<BORROW>(module, target, indexes.iter().copied())
    } else {
        resolve_candidates::<BORROW>(module, target, 0..module.functions.len())
    }
}

pub(crate) fn resolve_from(
    module: &Module,
    target: &FunctionRef,
    source_module: &str,
) -> Result<crate::metadata::Function, Fault> {
    Ok(resolve_from_view::<false>(module, target, source_module)?.into_owned())
}

fn resolve_from_view<'m, const BORROW: bool>(
    module: &'m Module,
    target: &FunctionRef,
    source_module: &str,
) -> Result<MethodView<'m>, Fault> {
    if target.definition.is_none() {
        let local: Vec<_> = module
            .functions
            .iter()
            .enumerate()
            .filter_map(|(index, function)| {
                (function.is_internal_call()
                    && function.name == target.name
                    && function
                        .definition
                        .as_ref()
                        .is_some_and(|id| id.module == source_module))
                .then_some(index)
            })
            .collect();
        if !local.is_empty() {
            return resolve_candidates::<BORROW>(module, target, local.into_iter());
        }
    }
    resolve_view::<BORROW>(module, target)
}

pub(crate) enum ReferenceOrigin<'m> {
    Definition(std::borrow::Cow<'m, crate::metadata::MemberId>),
    Function(Type),
}

pub(crate) fn reference_origin<'m>(
    module: &'m Module,
    target: &FunctionRef,
    source: &str,
) -> Result<ReferenceOrigin<'m>, Fault> {
    #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
    let method = {
        use crate::framework_facts::{IdentityPolicy, identity_policy};
        let policy = identity_policy();
        let result = match policy {
            IdentityPolicy::Full => resolve_from_view::<false>(module, target, source),
            IdentityPolicy::Project | IdentityPolicy::Audit => {
                resolve_from_view::<true>(module, target, source)
            }
        };
        if matches!(policy, IdentityPolicy::Audit) {
            let full = resolve_from_view::<false>(module, target, source);
            let identity = |f: &MethodView<'_>| (f.definition.clone(), f.owner.clone());
            assert_eq!(full.as_ref().map(identity), result.as_ref().map(identity));
        }
        crate::framework_facts::identity_result(match &result {
            Ok(MethodView::Borrowed(_)) => 0,
            Ok(MethodView::Owned(_)) => 1,
            Err(_) => 2,
        });
        result?
    };
    #[cfg(not(all(feature = "experimental-framework-facts", target_os = "macos")))]
    let method = resolve_from_view::<false>(module, target, source)?;
    let id = match method {
        MethodView::Borrowed(row) => {
            if let Some(owner @ Type::Function(_)) = &row.owner {
                return Ok(ReferenceOrigin::Function(owner.clone()));
            }
            row.definition.as_ref().map(std::borrow::Cow::Borrowed)
        }
        MethodView::Owned(row) => {
            if let Some(owner @ Type::Function(_)) = row.owner {
                return Ok(ReferenceOrigin::Function(owner));
            }
            row.definition.map(std::borrow::Cow::Owned)
        }
    };
    id.map(ReferenceOrigin::Definition)
        .ok_or_else(|| Fault::new("missing function identity"))
}

// Sufficient condition for the empty method substitution to preserve the
// operand. Defer transformations and possible errors to the existing mapper.
fn unchanged_operand(ty: &Type, depth: usize) -> bool {
    if depth > 32 {
        return false;
    }
    match ty {
        Type::FunctionReturn(_) | Type::MethodTypeParameter(_) => false,
        Type::Tuple(_) => false, // Tuple reconstruction also validates element names.
        Type::Union(parts)
        | Type::Intersection(parts)
        | Type::Constructed {
            arguments: parts, ..
        }
        | Type::Scoped {
            arguments: parts, ..
        } => parts.iter().all(|t| unchanged_operand(t, depth + 1)),
        Type::Array(t)
        | Type::ArrayRef(t)
        | Type::ByRef(t)
        | Type::ReadOnlyByRef(t)
        | Type::Ptr(t)
        | Type::InterfaceRef(t) => unchanged_operand(t, depth + 1),
        Type::Function(shape) => shape
            .parameters
            .iter()
            .chain(std::iter::once(&shape.returns))
            .all(|t| unchanged_operand(t, depth + 1)),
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
        | Type::SelfType => true,
    }
}

fn resolve_candidates<'m, const BORROW: bool>(
    module: &'m Module,
    target: &FunctionRef,
    indexes: impl Iterator<Item = usize>,
) -> Result<MethodView<'m>, Fault> {
    if target
        .generic_arguments
        .iter()
        .any(|ty| crate::memory_view_contract::contains_borrowed(module, ty))
    {
        return Err(Fault::new(
            "borrowed memory views require an unsupported generic anti-constraint",
        ));
    }
    let mut found = None;
    for index in indexes {
        let definition = &module.functions[index];
        // Reject unrelated definitions before copying their identity strings.
        if definition.name != target.name
            || definition.instance != target.instance
            || definition.generic_parameters.len() != target.generic_arguments.len()
        {
            continue;
        }
        let identity = definition
            .definition
            .clone()
            .unwrap_or_else(|| crate::metadata::MemberId {
                module: module.name.clone(),
                revision: module.revision.clone(),
                index: index as u32,
            });
        if target
            .definition
            .as_ref()
            .is_some_and(|wanted| wanted != &identity)
        {
            continue;
        }
        if let Some(import) = &target.import {
            if target.instance && target.owner.is_none() {
                return Err(Fault::new("instance imports require a nominal owner"));
            }
            if identity.module != import.module
                || identity.revision.as_deref() != Some(import.revision.as_str())
                || definition.owner.is_some() != target.owner.is_some()
                || definition.namespace != import.namespace
            {
                continue;
            }
        }
        let arity = definition
            .owner
            .as_ref()
            .and_then(|o| module.type_definition(o))
            .map_or(0, |d| d.generic_parameters.len());
        let mut candidate = if arity > 0 {
            let Some(owner) = &target.owner else {
                continue;
            };
            let arguments = owner.generic_arguments();
            if definition.owner.as_ref().and_then(Type::definition_name) != owner.definition_name()
                || arguments.len() != arity
            {
                continue;
            }
            let mut instantiated = definition.map_types(|ty| {
                ty.substitute_parameters(Some(arguments), Some(&target.generic_arguments))
            })?;
            instantiated.owner = target.owner.clone();
            MethodView::Owned(instantiated)
        } else {
            if target
                .owner
                .as_ref()
                .is_some_and(|owner| definition.owner.as_ref() != Some(owner))
            {
                continue;
            }
            let mut can_borrow = BORROW
                && target.generic_arguments.is_empty()
                && definition.definition.is_some()
                && definition.generic_arguments.is_empty()
                && definition.function_type.is_none()
                && definition.boxed_arguments.is_none();
            if can_borrow {
                definition.visit_type_uses(|ty, _| {
                    can_borrow &= unchanged_operand(ty, 0);
                    Ok(())
                })?;
            }
            if can_borrow {
                MethodView::Borrowed(definition)
            } else {
                MethodView::Owned(
                    definition.map_types(|ty| {
                        ty.substitute_method_parameters(&target.generic_arguments)
                    })?,
                )
            }
        };
        if !target.generic_arguments.is_empty() {
            // Callers may still be symbolic; validate structural constraints after
            // substitution without capturing their independent parameter namespace.
            candidate = MethodView::Owned(candidate.map_types(|ty| {
                check_type_context(
                    ty,
                    module,
                    SignatureContext {
                        types: 65536,
                        methods: 65536,
                        allow_self: true,
                    },
                    0,
                )?;
                Ok(ty.clone())
            })?);
        }
        if let MethodView::Owned(method) = &mut candidate {
            crate::function_interop::lower(module, method)?;
        }
        // An imported method on a closed generic owner has a substituted return
        // contract. Compare after owner substitution, retaining exact identity checks above.
        if target.import.as_ref().is_some_and(|import| {
            candidate.returns != import.returns
                || candidate.no_result != import.no_result.unwrap_or(import.returns == Type::Void)
        }) {
            continue;
        }
        if let MethodView::Owned(method) = &mut candidate {
            method.generic_arguments = target.generic_arguments.clone();
            method.definition = Some(identity);
        }
        if candidate.parameters == target.parameters {
            crate::constraints::check(
                module,
                &candidate.generic_constraints,
                &target.generic_arguments,
            )?;
            if let Some(owner) = &target.owner {
                crate::constraints::check_known_type(module, owner, 0)?;
            }
            if found.is_some() {
                return Err(Fault::new(
                    "ambiguous function overload after type substitution",
                ));
            }
            found = Some(candidate);
        }
    }
    #[cfg(feature = "experimental-entry-tier")]
    if let Some(MethodView::Owned(method)) = &found {
        crate::entry_tier::materialized(method, "resolve");
    }
    found.ok_or_else(|| {
        Fault::new(format!(
            "unknown function overload {}({:?})",
            target.name, target.parameters
        ))
    })
}

#[derive(Clone, Copy)]
pub(crate) struct SignatureContext {
    pub types: usize,
    pub methods: usize,
    pub allow_self: bool,
}
impl From<usize> for SignatureContext {
    fn from(types: usize) -> Self {
        Self {
            types,
            methods: 0,
            allow_self: false,
        }
    }
}

pub(crate) fn record_fields(
    module: &Module,
    ty: &Type,
    arity: impl Into<SignatureContext>,
) -> Result<Vec<crate::metadata::Field>, Fault> {
    let arity = arity.into();
    let nominal = module.array_nominal(ty);
    let ty = nominal.as_ref().unwrap_or(ty);
    check_type_context(ty, module, arity, 0)?;
    if let Type::Tuple(elements) = ty {
        return Ok(elements
            .iter()
            .enumerate()
            .map(|(index, ty)| crate::metadata::Field {
                name: elements
                    .element_name(index)
                    .expect("valid tuple element index"),
                ty: ty.clone(),
                visibility: crate::metadata::Visibility::Public,
                deferred: false,
            })
            .collect());
    }
    let (name, arguments): (&str, &[Type]) = match ty {
        Type::Named(name) => (name, &[]),
        Type::Constructed {
            definition,
            arguments,
        } => (definition, arguments),
        _ => return Err(Fault::new("expected record type reference")),
    };
    module
        .types
        .iter()
        .find(|d| {
            d.name == name
                && d.generic_parameters.len() == arguments.len()
                && d.representation == Representation::Record
                && d.memory_view.is_none()
        })
        .ok_or_else(|| Fault::new(format!("expected record definition for {ty:?}")))?;
    let fields = crate::inheritance::fields(module, ty)?;
    for field in &fields {
        crate::constraints::check_known_type(module, &field.ty, 0)?;
    }
    Ok(fields)
}

pub(crate) fn resolve_constructor(
    module: &Module,
    target: &FunctionRef,
) -> Result<crate::metadata::Function, Fault> {
    let function = resolve(module, target)?;
    check_resolved_constructor(module, target, &function)?;
    Ok(function)
}

fn check_resolved_constructor(
    module: &Module,
    target: &FunctionRef,
    function: &crate::metadata::Function,
) -> Result<(), Fault> {
    check_constructor_body(module, target, function)?;
    crate::inheritance::require_concrete(module, target.owner.as_ref().unwrap())
}

fn check_constructor_body(
    module: &Module,
    target: &FunctionRef,
    function: &crate::metadata::Function,
) -> Result<(), Fault> {
    let owner = target
        .owner
        .as_ref()
        .ok_or_else(|| Fault::new("constructor requires an explicit owner"))?;
    let name = match owner {
        Type::Constructed { definition, .. } => definition.as_str(),
        _ => owner
            .definition_name()
            .ok_or_else(|| Fault::new("constructor requires a record owner"))?,
    };
    if !target.instance
        || function.name != format!("{name}..ctor")
        || function.returns != Type::Void
        || function.is_internal_call()
        || function.pinvoke.is_some()
        || !module.type_definition(owner).is_some_and(|d| {
            d.representation == Representation::Record
                || *owner == Type::String
                    && d.representation == Representation::Runtime
                    && !function.receiver_byref
        })
    {
        return Err(Fault::new(
            "newobj constructor requires an instance IL .ctor returning Void on a record or runtime String",
        ));
    }
    Ok(())
}

pub(crate) fn validate(module: &Module) -> Result<(), Fault> {
    if module.name == "System" {
        crate::references::validate_list(module, &[module])?;
        if !module.entry.is_empty() {
            return Err(Fault::new(
                "System is reserved for the runtime library without an entry point",
            ));
        }
        let mut normalized = module.clone();
        normalized.normalize_definition_ids()?;
        let normalized = crate::scope::normalize_module(&normalized, &normalized)?;
        validate_linked(&normalized)
    } else {
        crate::library::link(module, crate::library::system()?).map(|_| ())
    }
}

pub(crate) fn validate_linked(module: &Module) -> Result<(), Fault> {
    crate::runtime_lookup::with_module(module, || validate_linked_indexed(module))
}

fn validate_linked_indexed(module: &Module) -> Result<(), Fault> {
    crate::memory_view_contract::validate(module)?;
    crate::type_initialization::validate(module)?;
    crate::compositions::validate_surface(module)?;
    crate::metadata_origin::validate(module)?;
    crate::object_root::validate(module)?;
    if module.name.is_empty() {
        return Err(Fault::new("module name must not be empty"));
    }
    if !matches!(module.format, 5 | 6) {
        return Err(Fault::new("unsupported module format (expected 5 or 6)"));
    }
    for def in &module.types {
        crate::enums::validate(module, def)?;
        if def
            .base
            .as_ref()
            .and_then(|base| module.type_definition(base))
            .is_some_and(|base| base.enum_info.is_some())
        {
            return Err(Fault::new("cannot inherit from an enum"));
        }
    }
    // Validate ownership before any traversal by access checking or execution.
    for def in &module.types {
        let mut current = def;
        let mut seen = HashSet::new();
        while let Some(owner) = &current.declaring_type {
            if !seen.insert(owner) || seen.len() > 32 {
                return Err(Fault::new("cyclic or excessive type ownership nesting"));
            }
            let parent = module
                .types
                .iter()
                .find(|candidate| candidate.definition.as_ref() == Some(owner))
                .ok_or_else(|| Fault::new("missing nested type owner"))?;
            if current
                .definition
                .as_ref()
                .is_none_or(|id| id.module != owner.module || id.revision != owner.revision)
            {
                return Err(Fault::new(
                    "nested type owner must belong to the same module and revision",
                ));
            }
            let prefix = format!("{}.", parent.name);
            // CLI-qualified nested names retain enclosing arities. Ownership is
            // still established by the exact same-module definition identity.
            let generic_prefix = format!("{}`{}.", parent.name, parent.generic_parameters.len());
            let child_name = current.name.strip_prefix(&prefix).or_else(|| {
                (!parent.generic_parameters.is_empty())
                    .then(|| current.name.strip_prefix(&generic_prefix))
                    .flatten()
            });
            if child_name.is_none_or(|name| name.is_empty() || name.contains('.')) {
                return Err(Fault::new(
                    "nested type name must qualify its immediate owner",
                ));
            }
            current = parent;
        }
    }
    let mut names = HashSet::new();
    let mut type_identities = HashSet::new();
    for def in &module.types {
        if !matches!(
            def.visibility,
            crate::metadata::Visibility::Public | crate::metadata::Visibility::Internal
        ) {
            return Err(Fault::new(
                "types currently support public or internal visibility",
            ));
        }
        if def
            .definition
            .as_ref()
            .is_some_and(|id| !type_identities.insert(id))
        {
            return Err(Fault::new("duplicate type definition identity"));
        }
        if def.name.is_empty() || !names.insert((&def.name, def.generic_parameters.len())) {
            return Err(Fault::new(format!(
                "empty or duplicate type name: {} (arity {}, identity {:?})",
                def.name,
                def.generic_parameters.len(),
                def.definition
            )));
        }
        if def.is_reference_type
            && def.name == "System.Array"
            && def.generic_parameters.len() == 1
            && !module
                .array_backing()
                .is_some_and(|backing| std::ptr::eq(backing, def))
            && (!def.fields.is_empty()
                || def.base.is_some()
                || def.is_abstract
                || !def.generic_constraints.is_empty()
                || def
                    .definition
                    .as_ref()
                    .is_some_and(|id| id.module != "System"))
        {
            return Err(Fault::new(
                "managed System.Array<T> requires the intrinsic System array shape",
            ));
        }
        if def.primitive_reference {
            return Err(Fault::new(
                "primitive reference requires load-set resolution",
            ));
        }
        let ty = Type::from_name(&def.name);
        if ty.definition_name() != Some(def.name.as_str()) {
            return Err(Fault::new("type definitions must use canonical names"));
        }
        if (def.representation == Representation::Runtime) != ty.is_primitive() {
            return Err(Fault::new(
                "runtime representation is reserved for canonical primitive types",
            ));
        }
        if def.representation == Representation::Runtime && !def.fields.is_empty() {
            return Err(Fault::new(
                "runtime primitive types cannot declare record fields",
            ));
        }
        crate::constraints::validate(&def.generic_constraints, def.generic_parameters.len())?;
        if def.generic_parameters.len() > u16::MAX as usize + 1 {
            return Err(Fault::new("too many type parameters"));
        }
        let mut parameter_names = HashSet::new();
        for name in def.generic_parameters.iter().flatten() {
            if !crate::metadata_origin::text(name)
                || Type::from_name(name).is_primitive()
                || !parameter_names.insert(name)
            {
                return Err(Fault::new("invalid or duplicate type parameter name"));
            }
        }
        if !def.generic_parameters.is_empty()
            && (!matches!(
                def.representation,
                Representation::Record | Representation::Interface
            ) || matches!(
                def.name.as_str(),
                "Optional" | "Result" | "Ref" | "Ptr" | "InterfaceRef"
            ))
        {
            return Err(Fault::new(
                "reserved type cannot declare generic parameters",
            ));
        }
        if def.packing.is_some() || def.minimum_size.is_some() {
            if def.representation != Representation::Record {
                return Err(Fault::new("runtime types cannot override layout"));
            }
            if def.generic_parameters.is_empty() {
                crate::memory::layout(module, &ty)?;
            } else if def
                .packing
                .is_some_and(|p| !matches!(p, 0 | 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128))
                || def.minimum_size.is_some_and(|s| s > i32::MAX as u32)
            {
                return Err(Fault::new("invalid generic record layout controls"));
            }
        }
        crate::constraints::validate_bounds(module, &def.generic_constraints)?;
        for bound in crate::constraints::bounds(&def.generic_constraints) {
            check_type_context(bound, module, def.generic_parameters.len(), 0)?;
        }
        if let Some(base) = &def.base {
            check_type_context(base, module, def.generic_parameters.len(), 0)?;
        }
        for interface in &def.implements {
            check_type_context(
                interface,
                module,
                SignatureContext {
                    types: def.generic_parameters.len(),
                    methods: 0,
                    allow_self: def.representation == Representation::Interface,
                },
                0,
            )?;
        }
        let mut static_names = HashSet::new();
        if def.static_fields.len() > 256 {
            return Err(Fault::new("too many static fields"));
        }
        for field in &def.static_fields {
            if field.name.is_empty()
                || !static_names.insert(&field.name)
                || matches!(
                    field.ty,
                    Type::ByRef(_) | Type::ReadOnlyByRef(_) | Type::Void | Type::SelfType
                )
            {
                return Err(Fault::new("invalid static field declaration"));
            }
            crate::constraints::validate_function_returns(
                &field.ty,
                &def.generic_constraints,
                &[],
            )?;
            check_type_context(&field.ty, module, def.generic_parameters.len(), 0)?;
        }
        let mut fields = HashSet::new();
        for field in &def.fields {
            if field.visibility == crate::metadata::Visibility::Protected {
                return Err(Fault::new("protected fields are not supported yet"));
            }
            if field.deferred && !def.is_reference_type {
                return Err(Fault::new("deferred fields require a reference type"));
            }
            if field.name.is_empty() || !fields.insert(&field.name) {
                return Err(Fault::new("empty or duplicate field name"));
            }
            check_type_context(&field.ty, module, def.generic_parameters.len(), 0)?;
        }
    }
    let mut identities = HashSet::new();
    let mut access_signatures = std::collections::HashMap::new();
    let mut internal_signatures = HashSet::new();
    let mut signatures = HashSet::new();
    let free_signatures: HashSet<_> = module
        .functions
        .iter()
        .filter(|function| function.owner.is_none())
        .map(|function| {
            (
                &function.name,
                &function.parameters,
                function.instance,
                function.generic_parameters.len(),
            )
        })
        .collect();
    for function in &module.functions {
        let owner_constraints = function
            .owner
            .as_ref()
            .and_then(|owner| module.type_definition(owner))
            .map(|owner| owner.generic_constraints.as_slice())
            .unwrap_or(&[]);
        function.visit_type_uses(|ty, _| {
            crate::constraints::validate_function_returns(
                ty,
                owner_constraints,
                &function.generic_constraints,
            )
        })?;
        if let Some(object) = &function.boxed_arguments {
            if function.function_type.is_none()
                || object != &Type::Named("System.Object".into())
                || !module.is_object_reference_type(object)
            {
                return Err(Fault::new(
                    "boxed argument adapter requires a function signature and System.Object",
                ));
            }
        }
        if let Some(signature) = &function.function_type {
            if module.format != 6 {
                return Err(Fault::new("dependent method signatures require format 6"));
            }
            let constrained = match signature {
                Type::TypeParameter(index) => function
                    .owner
                    .as_ref()
                    .and_then(|owner| module.type_definition(owner))
                    .is_some_and(|owner| {
                        owner.generic_constraints.iter().any(|c| {
                            c.parameter == *index
                                && c.kind == crate::metadata::ConstraintKind::FunctionType
                        })
                    }),
                Type::MethodTypeParameter(index) => function.generic_constraints.iter().any(|c| {
                    c.parameter == *index && c.kind == crate::metadata::ConstraintKind::FunctionType
                }),
                Type::Function(shape) => {
                    shape.validate()?;
                    shape.parameters == function.parameters
                        && shape.returns == function.returns
                        && shape.no_result == function.no_result
                        && shape.out_parameters == function.out_parameters
                        && shape.out_when_true == function.out_when_true
                }
                _ => false,
            };
            if !constrained {
                return Err(Fault::new(
                    "invalid method function type or missing function constraint",
                ));
            }
            if matches!(
                signature,
                Type::TypeParameter(_) | Type::MethodTypeParameter(_)
            ) && ((if let Some(object) = &function.boxed_arguments {
                function.parameters != [Type::ArrayRef(Box::new(object.clone()))]
                    || function.returns != *object
                    || function.no_result
            } else {
                !function.parameters.is_empty()
                    || function.returns != Type::Void
                    || !function.no_result
            }) || !function.parameter_names.is_empty()
                || !function.out_parameters.is_empty()
                || !function.readonly_parameters.is_empty())
            {
                return Err(Fault::new(
                    "dependent method signature has conflicting explicit parameters",
                ));
            }
        }
        if function
            .definition
            .as_ref()
            .is_some_and(|identity| !identities.insert(identity))
        {
            return Err(Fault::new("duplicate function definition identity"));
        }
        if function.is_internal_call()
            && !internal_signatures.insert((
                function.definition.as_ref().map(|id| &id.module),
                &function.owner,
                &function.name,
                &function.parameters,
                function.instance,
                function.generic_parameters.len(),
            ))
        {
            return Err(Fault::new(
                "duplicate internal-call declaration in one module",
            ));
        }
        let parameters_without_access: Vec<_> = function
            .parameters
            .iter()
            .map(|ty| match ty {
                Type::ReadOnlyByRef(target) => Type::ByRef(target.clone()),
                other => other.clone(),
            })
            .collect();
        if let Some(previous) = access_signatures.insert(
            (
                &function.owner,
                &function.name,
                function.instance,
                function.generic_parameters.len(),
                parameters_without_access,
            ),
            function,
        ) {
            // Separate assemblies may declare the same runtime service. Keep their
            // definition identities; do not merge declarations or relax overloads.
            // Registered Void services may explicitly admit both a unit value and
            // a no-result call ABI. Each scoped call keeps its declaring contract.
            if previous.is_internal_call()
                && function.is_internal_call()
                && previous.parameters == function.parameters
                && previous.returns == function.returns
                && (previous.no_result == function.no_result
                    || (previous.returns == Type::Void
                        && crate::native::bind_in(module, previous).is_ok()
                        && crate::native::bind_in(module, function).is_ok()))
                && previous
                    .definition
                    .as_ref()
                    .zip(function.definition.as_ref())
                    .is_some_and(|(left, right)| left.module != right.module)
            {
                continue;
            }
            return Err(Fault::new(format!(
                "conflicting function signature: {} ({:?}) [{:?} versus {:?}]; returns {:?}/{:?}, no-result {}/{}",
                function.name,
                function.parameters,
                previous.definition,
                function.definition,
                previous.returns,
                function.returns,
                previous.no_result,
                function.no_result
            )));
        }
        if function.name.is_empty()
            || (function.owner.is_some()
                && free_signatures.contains(&(
                    &function.name,
                    &function.parameters,
                    function.instance,
                    function.generic_parameters.len(),
                )))
            || !signatures.insert((
                &function.owner,
                &function.name,
                &function.parameters,
                function.instance,
                function.generic_parameters.len(),
            ))
        {
            return Err(Fault::new(
                "empty name, duplicate or reserved function signature",
            ));
        }
    }
    for definition in &module.types {
        let intrinsic_string_root =
            crate::inheritance::has_intrinsic_string_root(module, definition);
        if !intrinsic_string_root
            && !crate::inheritance::has_value_type_root(module, definition)
            && definition
                .base
                .as_ref()
                .is_some_and(|base| module.is_reference_type(base) != definition.is_reference_type)
        {
            return Err(Fault::new(
                "base and derived types must have the same storage category",
            ));
        }
        if definition.is_reference_type
            && (definition.representation != Representation::Record
                || definition.enum_info.is_some())
        {
            return Err(Fault::new("class semantics require record definitions"));
        }
    }
    for function in &module.functions {
        let class_owner = function
            .owner
            .as_ref()
            .is_some_and(|owner| module.is_reference_type(owner));
        if class_owner
            && (function.receiver_byref
                || function.receiver_readonly
                || function.is_internal_call()
                || function.pinvoke.is_some() && function.instance)
        {
            return Err(Fault::new("class methods require ordinary IL receivers"));
        }
        if class_owner
            && function.name.ends_with("..ctor")
            && (!function.instance
                || !function.no_result
                || !function.generic_parameters.is_empty())
        {
            return Err(Fault::new(
                "class constructors require instance no-result signatures",
            ));
        }
        let nominal_interface_contract = crate::interfaces::is_contract(module, function)
            && !function.receiver_byref
            && !function.receiver_readonly;
        let value_receiver = function.instance
            && function.receiver_byref
            && function
                .owner
                .as_ref()
                .is_some_and(|owner| !module.is_reference_type(owner));
        let string_constructor = function.owner == Some(Type::String)
            && function.name == "System.String..ctor"
            && function.instance
            && !function.receiver_byref;
        if function.no_result
            && (function.returns != Type::Void
                || (function.instance
                    && !class_owner
                    && !value_receiver
                    && !string_constructor
                    && !nominal_interface_contract)
                || (function.is_virtual
                    && !nominal_interface_contract
                    && !class_owner
                    && !value_receiver)
                || (function.is_override && !class_owner && !value_receiver)
                || (function.is_abstract && !nominal_interface_contract && !class_owner)
                || (!value_receiver
                    && !class_owner
                    && !function.interface_implementations.is_empty()))
        {
            return Err(Fault::new(
                "no-result methods require Void metadata and static, class or by-reference value receivers",
            ));
        }
        if !function.namespace.is_empty()
            && (function.owner.is_some()
                || function.namespace.len() > 4096
                || function.namespace.chars().any(char::is_control)
                || function
                    .namespace
                    .split('.')
                    .any(|part| part.trim().is_empty()))
        {
            return Err(Fault::new("invalid ownerless function namespace"));
        }
        crate::metadata::validate_slot_names(
            &function.parameter_names,
            function.parameters.len(),
            function.instance,
        )?;
        crate::metadata::validate_slot_names(&function.local_names, function.locals.len(), false)?;
        crate::parameter_defaults::validate(module, function)?;
        let mut previous = None;
        for point in &function.sequence_points {
            if point.instruction >= function.body.len()
                || point.line == 0
                || point.column == 0
                || point.document.is_empty()
                || point.document.len() > 4096
                || point.document.chars().any(char::is_control)
                || previous.is_some_and(|pc| pc >= point.instruction)
            {
                return Err(Fault::new("invalid source sequence point"));
            }
            previous = Some(point.instruction);
        }

        if function.visibility == crate::metadata::Visibility::Protected
            && !(function.instance && function.owner.is_some() && function.name.ends_with("..ctor"))
        {
            return Err(Fault::new(
                "protected visibility currently requires an instance constructor",
            ));
        }
        if function.instance && function.owner.is_none() {
            return Err(Fault::new("instance method requires a declaring type"));
        }
        if function.visibility == crate::metadata::Visibility::Private && function.owner.is_none() {
            return Err(Fault::new(
                "private requires a declaring type; use internal for a module function",
            ));
        }
        let arity = function
            .owner
            .as_ref()
            .and_then(|owner| module.type_definition(owner))
            .map_or(0, |d| d.generic_parameters.len());
        let context = SignatureContext {
            types: arity,
            methods: function.generic_parameters.len(),
            allow_self: false,
        };
        let check = |ty: &Type| check_type_context(ty, module, context, 0);
        crate::constraints::validate(
            &function.generic_constraints,
            function.generic_parameters.len(),
        )?;
        crate::constraints::validate_bounds(module, &function.generic_constraints)?;
        for bound in crate::constraints::bounds(&function.generic_constraints) {
            check(bound)?;
        }
        if !function.generic_parameters.is_empty() {
            let mut names = HashSet::new();
            if function.generic_parameters.len() > 1024
                || (nominal_interface_contract
                    && (!function.instance
                        || !function.body.is_empty()
                        || !function.generic_constraints.is_empty()))
                || (function.instance
                    && !class_owner
                    && !value_receiver
                    && !nominal_interface_contract)
                || (function.is_virtual && !nominal_interface_contract)
                || (function.is_abstract && !nominal_interface_contract)
                || (function.is_internal_call()
                    && !matches!(
                        crate::native::bind_in(module, function)?,
                        crate::native::Binding::GenericDefaultTaskQueue
                            | crate::native::Binding::GenericCurrentTaskQueue
                            | crate::native::Binding::GenericRegisterTaskQueue
                            | crate::native::Binding::MemoryView(_)
                    ))
                || function.pinvoke.is_some()
                || !function.interface_implementations.is_empty()
            {
                return Err(Fault::new(
                    "generic methods require nonvirtual class/value bodies or unconstrained bodyless instance interface contracts",
                ));
            }
            for name in function.generic_parameters.iter().flatten() {
                if !crate::metadata_origin::text(name)
                    || Type::from_name(name).is_primitive()
                    || !names.insert(name)
                {
                    return Err(Fault::new("invalid or duplicate method type parameter"));
                }
            }
        }
        if let Some(owner) = &function.owner {
            if arity == 0 {
                check_type(owner, module)?;
            }
            let def = module
                .type_definition(owner)
                .ok_or_else(|| Fault::new("method owner has no type definition"))?;
            if owner != &def.open_type() {
                return Err(Fault::new("method owner must be its open type definition"));
            }
            if matches!((&def.definition, &function.definition), (Some(ty), Some(method)) if ty.module != method.module)
            {
                return Err(Fault::new(
                    "method and declaring type must belong to the same module",
                ));
            }
            let prefix = format!("{}.", def.name);
            let member = function
                .name
                .strip_prefix(&prefix)
                .ok_or_else(|| Fault::new("method name does not match its declaring type"))?;
            if member.is_empty()
                || (member.contains('.')
                    && !matches!(member, ".ctor" | ".cctor")
                    && function.interface_implementations.is_empty())
            {
                return Err(Fault::new("invalid member name"));
            }
            if member == ".ctor" && (!function.instance || function.returns != Type::Void) {
                return Err(Fault::new(
                    ".ctor requires an instance method returning Void",
                ));
            }
        }
        if (function.is_internal_call() || function.pinvoke.is_some())
            && function
                .parameters
                .iter()
                .chain([&function.returns])
                .any(crate::slots::contains)
            && !(function.is_internal_call()
                && matches!(
                    crate::native::bind_in(module, function)?,
                    crate::native::Binding::MemoryView(_)
                ))
        {
            return Err(Fault::new(
                "managed references cannot cross native helper boundaries",
            ));
        }
        if function.receiver_byref
            && (!function.instance || function.is_internal_call() || function.pinvoke.is_some())
        {
            return Err(Fault::new("byref receiver requires an IL instance method"));
        }
        if function.receiver_readonly && function.name.ends_with("..ctor") {
            return Err(Fault::new("constructor receiver must be writable"));
        }
        if function.receiver_readonly && !function.receiver_byref {
            return Err(Fault::new("readonly receiver requires a byref receiver"));
        }
        let mut readonly_parameters = HashSet::new();
        for index in &function.readonly_parameters {
            if !readonly_parameters.insert(*index)
                || !matches!(function.parameters.get(*index), Some(Type::ByRef(_)))
                || function.out_parameters.contains(index)
                || function.out_when_true.contains(index)
                || (function.is_internal_call()
                    && !matches!(
                        crate::native::bind_in(module, function)?,
                        crate::native::Binding::MemoryView(_)
                    ))
                || function.pinvoke.is_some()
            {
                return Err(Fault::new("invalid readonly parameter contract"));
            }
        }
        let mut out_parameters = HashSet::new();
        if !function.out_when_true.is_empty() && function.returns != Type::Boolean {
            return Err(Fault::new("conditional output requires a Boolean return"));
        }
        for index in function
            .out_parameters
            .iter()
            .chain(&function.out_when_true)
        {
            if !out_parameters.insert(*index)
                || !matches!(function.parameters.get(*index), Some(Type::ByRef(_)))
            {
                return Err(Fault::new(
                    "out contract requires a unique byref parameter index",
                ));
            }
        }
        for ty in function
            .parameters
            .iter()
            .chain(&function.locals)
            .chain([&function.returns])
        {
            let self_contract = crate::interfaces::is_contract(module, function)
                && crate::interfaces::is_bodyless(module, function)
                && function.interface_implementations.is_empty();
            check_type_context(
                ty,
                module,
                SignatureContext {
                    allow_self: self_contract,
                    ..context
                },
                0,
            )?;
        }
        for target in &function.interface_implementations {
            if let Some(owner) = &target.owner {
                check(owner)?;
            }
            for ty in &target.parameters {
                check_type_context(
                    ty,
                    module,
                    SignatureContext {
                        allow_self: true,
                        ..context
                    },
                    0,
                )?;
            }
            for ty in &target.generic_arguments {
                check(ty)?;
            }
            let contract = resolve(module, target)?;
            crate::access::check_call(module, Some(function), &contract)?;
        }
        if arity > 0
            && (function.pinvoke.is_some()
                || function.impl_flags & !crate::metadata::INLINING_FLAGS != 0)
        {
            return Err(Fault::new("generic owners require IL methods"));
        }
        if crate::function_objects::is_contract(module, function) {
            return Err(Fault::new(
                "Function Invoke is synthesized from its shape; artifacts cannot redefine it",
            ));
        }
        if crate::interfaces::is_contract(module, function) {
            crate::interfaces::validate_contract(function)?;
            if crate::interfaces::is_bodyless(module, function) {
                continue;
            }
        }
        if function.is_abstract {
            continue;
        }
        if function.pinvoke.is_some() {
            crate::interop::validate(function)?;
            continue;
        }
        match function.impl_flags {
            crate::metadata::INTERNAL_CALL => {
                if !function.body.is_empty() || !function.locals.is_empty() {
                    return Err(Fault::new(
                        "InternalCall must not have an IL body or locals",
                    ));
                }
                crate::native::bind_in(module, function)?;
                continue;
            }
            flags if flags & !crate::metadata::INLINING_FLAGS == 0 => (),
            _ => return Err(Fault::new("unsupported method implementation flags")),
        }
        if function.body.is_empty() {
            return Err(Fault::new("empty function body"));
        }
        let valid_target = |index: usize| {
            index < function.body.len()
                && (index == 0 || !matches!(function.body[index - 1], Op::Unaligned(_)))
        };
        for (pc, op) in function.body.iter().enumerate() {
            match op {
                Op::StaticField { owner, index } | Op::SetStaticField { owner, index } => {
                    check(owner)?;
                    crate::access::static_field(
                        module,
                        function,
                        owner,
                        *index,
                        matches!(op, Op::SetStaticField { .. }),
                    )?;
                }
                Op::Unaligned(alignment) => {
                    if !matches!(alignment, 1 | 2 | 4) {
                        return Err(Fault::new("unaligned. requires alignment 1, 2, or 4"));
                    }
                    if !function.body.get(pc + 1).is_some_and(Op::accepts_unaligned) {
                        return Err(Fault::new(
                            "unaligned. must immediately precede a supported memory access",
                        ));
                    }
                }
                Op::Branch(i)
                | Op::BranchTrue(i)
                | Op::BranchFalse(i)
                | Op::BranchEqual(i)
                | Op::BranchNotEqual(i)
                | Op::BranchGreater(i)
                | Op::BranchGreaterUnsigned(i)
                | Op::BranchLess(i)
                | Op::BranchLessUnsigned(i)
                | Op::BranchGreaterEqual(i)
                | Op::BranchGreaterEqualUnsigned(i)
                | Op::BranchLessEqual(i)
                | Op::BranchLessEqualUnsigned(i)
                    if !valid_target(*i) =>
                {
                    return Err(Fault::new(
                        "branch outside function or into prefixed instruction",
                    ));
                }
                Op::Switch(targets) if targets.iter().any(|i| !valid_target(*i)) => {
                    return Err(Fault::new(
                        "switch target outside function or into prefixed instruction",
                    ));
                }
                Op::Receiver {
                    argument: true,
                    index: 0,
                    ..
                } if function.instance && function.name.ends_with("..ctor") => {
                    return Err(Fault::new("cannot adapt a constructor receiver binding"));
                }
                Op::Receiver {
                    argument, index, ..
                } if *index
                    >= if *argument {
                        function.argument_types().len()
                    } else {
                        function.locals.len()
                    } =>
                {
                    return Err(Fault::new("receiver index outside signature"));
                }
                Op::Arg(i) | Op::StoreArg(i) | Op::ArgumentAddress(i)
                    if *i >= function.argument_types().len() =>
                {
                    return Err(Fault::new("argument index outside signature"));
                }
                Op::Load(i) | Op::Store(i) | Op::ResetLocal(i) | Op::LocalAddress(i)
                    if *i >= function.locals.len() =>
                {
                    return Err(Fault::new("local index outside signature"));
                }
                Op::LocalAddress(i)
                    if matches!(
                        &function.locals[*i],
                        Type::ByRef(_) | Type::ReadOnlyByRef(_)
                    ) =>
                {
                    return Err(Fault::new(
                        "cannot take the address of a managed reference local",
                    ));
                }
                Op::ArgumentAddress(i) | Op::StoreArg(i)
                    if matches!(
                        &function.argument_types()[*i],
                        Type::ByRef(_) | Type::ReadOnlyByRef(_)
                    ) =>
                {
                    return Err(Fault::new(
                        "cannot rebind or take the address of a managed reference parameter",
                    ));
                }
                Op::BindNativeFunction { function_type, abi } => {
                    check(function_type)?;
                    crate::interop::indirect_contract(module, function_type, abi)?;
                }
                Op::BindFunction {
                    function_type,
                    target,
                } => {
                    check(function_type)?;
                    if let Some(owner) = &target.owner {
                        check(owner)?;
                    }
                    for ty in target.parameters.iter().chain(&target.generic_arguments) {
                        check(ty)?;
                    }
                    crate::function_objects::validate_binding(
                        module,
                        function,
                        function_type,
                        target,
                    )?;
                }
                Op::CallSelf {
                    self_type,
                    target,
                    borrowed,
                } => {
                    check(self_type)?;
                    if let Some(owner) = &target.owner {
                        check(owner)?;
                    }
                    for ty in &target.parameters {
                        check_type_context(
                            ty,
                            module,
                            SignatureContext {
                                allow_self: true,
                                ..context
                            },
                            0,
                        )?;
                    }
                    for ty in &target.generic_arguments {
                        check(ty)?;
                    }
                    crate::self_types::signature(module, function, self_type, target, *borrowed)?;
                    crate::access::check_call(module, Some(function), &resolve(module, target)?)?;
                }
                Op::Call(target) | Op::CallVirtual(target) | Op::Construct(target) => {
                    if let Some(owner) = &target.owner {
                        check(owner)?;
                    }
                    for ty in target.parameters.iter().chain(&target.generic_arguments) {
                        check(ty)?;
                    }
                    let callee = resolve(module, target)?;
                    if crate::self_types::signature_has_self(&callee) {
                        return Err(Fault::new(
                            "Self contract requires callself with an implementing type",
                        ));
                    }
                    if !matches!(op, Op::Construct(_))
                        && callee.name.ends_with("..ctor")
                        && callee
                            .owner
                            .as_ref()
                            .is_some_and(|owner| module.is_reference_type(owner))
                    {
                        let caller_owner = function.owner.as_ref();
                        if !matches!(op, Op::Call(_))
                            || !function.instance
                            || !function.name.ends_with("..ctor")
                            || caller_owner.is_none()
                            || !(caller_owner == callee.owner.as_ref()
                                || crate::inheritance::base(module, caller_owner.unwrap())?
                                    .as_ref()
                                    == callee.owner.as_ref())
                        {
                            return Err(Fault::new(
                                "class constructor calls require this or direct-base chaining",
                            ));
                        }
                    }
                    if callee.is_abstract && !matches!(op, Op::CallVirtual(_)) {
                        return Err(Fault::new("abstract methods require virtual dispatch"));
                    }
                    let interface_call = crate::interfaces::is_contract(module, &callee)
                        && !crate::interfaces::is_helper(&callee);
                    let ordinary_class_instance = callee.instance
                        && !callee.receiver_byref
                        && callee.owner.as_ref().is_some_and(|owner| {
                            module.is_reference_type(owner) || owner == &Type::String
                        });
                    let supports_virtual_call = (interface_call
                        || callee.is_virtual
                        || ordinary_class_instance
                        || crate::function_objects::is_contract(module, &callee))
                        && !(crate::interfaces::is_contract(module, &callee)
                            && crate::interfaces::is_helper(&callee));
                    if (interface_call
                        && (!matches!(op, Op::CallVirtual(_))
                            || !callee.interface_implementations.is_empty()))
                        || (matches!(op, Op::CallVirtual(_)) && !supports_virtual_call)
                    {
                        return Err(Fault::new(
                            "callvirt requires an ordinary class instance, Function Invoke, interface declaration or virtual record method",
                        ));
                    }
                    if matches!(op, Op::Construct(_)) {
                        check_resolved_constructor(module, target, &callee)?;
                    }
                    crate::access::check_call(module, Some(function), &callee)?;
                }
                Op::ReserveArray(ty)
                | Op::AllocateArray(ty)
                | Op::NewValueArray(ty)
                | Op::NewArray(ty)
                | Op::CreateArray(ty)
                | Op::ArrayElement(ty)
                | Op::StoreArrayElement(ty)
                | Op::ArrayAddress(ty) => {
                    if crate::compositions::contains(ty)
                        && matches!(
                            op,
                            Op::NewArray(_)
                                | Op::ReserveArray(_)
                                | Op::ArrayElement(_)
                                | Op::StoreArrayElement(_)
                        )
                    {
                        check(&Type::ArrayRef(Box::new(ty.clone())))?;
                    } else {
                        check(&Type::Array(Box::new(ty.clone())))?;
                    }
                    if matches!(op, Op::ArrayAddress(_))
                        && matches!(ty, Type::ByRef(_) | Type::ReadOnlyByRef(_))
                    {
                        return Err(Fault::new("nested managed references are not supported"));
                    }
                    if matches!(op, Op::NewArray(_) | Op::NewValueArray(_))
                        && check_type(ty, module).is_ok()
                    {
                        crate::initialization::default_value(module, ty)?;
                    }
                }
                Op::New(ty) => {
                    if crate::memory_view_contract::kind(module, ty).is_some() {
                        return Err(Fault::new("opaque memory views require a runtime factory"));
                    }
                    if module
                        .array_backing()
                        .zip(module.type_definition(ty))
                        .is_some_and(|(a, b)| std::ptr::eq(a, b))
                    {
                        return Err(Fault::new(
                            "nominal array backing requires vector allocation",
                        ));
                    }
                    record_fields(module, ty, context)?;
                    crate::access::check_construction(module, function, ty)?;
                }
                Op::SizeOf(ty) | Op::AlignOf(ty) | Op::Allocate(ty) | Op::CopyObject(ty) => {
                    check(ty)?;
                    if check_type(ty, module).is_ok() {
                        crate::memory::layout(module, ty)?;
                    }
                }
                Op::InitializeObject(ty) => {
                    check(ty)?;
                    if check_type(ty, module).is_ok() {
                        crate::initialization::default_value(module, ty)?;
                    }
                }
                Op::LoadObject(ty) | Op::StoreObject(ty) => {
                    check(ty)?;
                    if matches!(ty, Type::ByRef(_) | Type::ReadOnlyByRef(_)) {
                        return Err(Fault::new("managed references cannot be indirectly stored"));
                    }
                }
                Op::BoxValue(ty) | Op::UnboxAny(ty) => {
                    check(ty)?;
                    if crate::memory_view_contract::contains_borrowed(module, ty) {
                        return Err(Fault::new("borrowed memory views cannot be boxed"));
                    }
                    if matches!(ty, Type::ByRef(_) | Type::ReadOnlyByRef(_) | Type::Ptr(_)) {
                        return Err(Fault::new(
                            "box/unbox.any cannot use pointer or byref types",
                        ));
                    }
                    if !module.is_reference_type(&Type::Named("System.Object".into())) {
                        return Err(Fault::new("box requires a System.Object class declaration"));
                    }
                }
                Op::IsInstance(ty) if !module.is_object_reference_type(ty) => {
                    check(ty)?;
                    if matches!(ty, Type::ByRef(_) | Type::ReadOnlyByRef(_) | Type::Ptr(_)) {
                        return Err(Fault::new(
                            "isinst requires a boxable value or reference type",
                        ));
                    }
                }
                Op::IsInstance(ty) | Op::CastClass(ty) => {
                    check(ty)?;
                    if !matches!(
                        ty,
                        Type::ArrayRef(_)
                            | Type::String
                            | Type::Function(_)
                            | Type::Union(_)
                            | Type::Intersection(_)
                    ) && crate::interfaces::interface_definition(module, ty).is_err()
                    {
                        crate::inheritance::lineage(module, ty)?;
                    }
                }
                Op::BorrowInterface(ty) => {
                    check(ty)?;
                    crate::interfaces::interface_definition(module, ty)?;
                }
                Op::LoadMetadataToken(index) => {
                    crate::type_identity::retained_descriptor(module, *index)?;
                }
                Op::LoadTypeToken(ty)
                    if matches!(ty, Type::Named(_))
                        && module.types.iter().any(|d| {
                            Some(d.name.as_str()) == ty.definition_name()
                                && !d.generic_parameters.is_empty()
                        }) =>
                {
                    crate::type_identity::describe_token(module, ty)?;
                }
                Op::LoadTypeToken(ty)
                | Op::PackValue(ty)
                | Op::IsValue(ty)
                | Op::UnpackValue(ty)
                | Op::NullPointer(ty)
                | Op::PointerCast(ty)
                | Op::PointerFromInt(ty) => check(ty)?,
                _ => (),
            }
        }
    }
    for definition in &module.types {
        let arity = definition.generic_parameters.len();
        let owner = definition.open_type();
        let mut signatures = HashSet::new();
        for property in &definition.properties {
            // Explicit interface properties retain their qualified CLI metadata name.
            // Properties are descriptive associations; accessor identities are checked below.
            let qualified_name = property.name.len() <= 1024
                && property
                    .name
                    .rsplit_once('.')
                    .is_some_and(|(scope, member)| {
                        crate::metadata_origin::text(scope) && crate::metadata_origin::text(member)
                    });
            if !(!property.name.contains('.') && crate::metadata_origin::text(&property.name)
                || qualified_name)
                || !signatures.insert((&property.name, property.instance, &property.parameters))
            {
                return Err(Fault::new("invalid or duplicate property signature"));
            }
            let property_context = SignatureContext {
                types: arity,
                methods: 0,
                allow_self: definition.representation == Representation::Interface,
            };
            check_type_context(&property.ty, module, property_context, 0)?;
            for parameter in &property.parameters {
                check_type_context(parameter, module, property_context, 0)?;
            }
            if property.getter.is_none() && property.setter.is_none() {
                return Err(Fault::new("property requires an accessor"));
            }
            if property.init_only && (!property.instance || property.setter.is_none()) {
                return Err(Fault::new("init requires an instance setter"));
            }
            for (target, setter) in property
                .getter
                .iter()
                .map(|t| (t, false))
                .chain(property.setter.iter().map(|t| (t, true)))
            {
                if target.owner.as_ref() != Some(&owner) || target.instance != property.instance {
                    return Err(Fault::new(
                        "property accessor owner or instance kind mismatch",
                    ));
                }
                let mut parameters = property.parameters.clone();
                if setter {
                    parameters.push(property.ty.clone());
                }
                if target.parameters != parameters {
                    return Err(Fault::new("property accessor parameter mismatch"));
                }
                let accessor = resolve(module, target)?;
                if accessor.returns
                    != if setter {
                        Type::Void
                    } else {
                        property.ty.clone()
                    }
                {
                    return Err(Fault::new("property accessor return type mismatch"));
                }
                if definition
                    .definition
                    .as_ref()
                    .zip(accessor.definition.as_ref())
                    .is_some_and(|(ty, method)| {
                        ty.module != method.module || ty.revision != method.revision
                    })
                {
                    return Err(Fault::new(
                        "property accessor must belong to the declaring module",
                    ));
                }
            }
        }
    }
    for assembly in &module.assemblies {
        for (name, attributes) in &assembly.module_custom_attributes {
            if !assembly.modules.contains(name) || attributes.len() > 256 {
                return Err(Fault::new(
                    "invalid physical module attribute owner or count",
                ));
            }
            for attribute in attributes {
                if attribute.target_token.is_some() {
                    return Err(Fault::new("module attribute cannot target a member token"));
                }
                validate_attribute(module, attribute)?;
            }
        }
        if assembly.custom_attributes.len() > 256 {
            return Err(Fault::new("too many assembly attributes"));
        }
        for attribute in &assembly.custom_attributes {
            if attribute.target_token.is_some() {
                return Err(Fault::new(
                    "assembly attribute cannot target a member token",
                ));
            }
            validate_attribute(module, attribute)?;
        }
    }
    for (attributes, origin) in module
        .types
        .iter()
        .map(|d| (&d.custom_attributes, &d.origin))
        .chain(
            module
                .functions
                .iter()
                .map(|f| (&f.custom_attributes, &f.origin)),
        )
    {
        for attribute in attributes {
            if let Some(token) = attribute.target_token {
                let origin = origin
                    .as_ref()
                    .ok_or_else(|| Fault::new("attribute target requires source origin"))?;
                if token == 0
                    || !origin
                        .field_tokens
                        .iter()
                        .chain(&origin.property_tokens)
                        .chain(&origin.parameter_tokens)
                        .chain(&origin.return_token)
                        .chain(&origin.generic_parameter_tokens)
                        .any(|t| *t == token)
                {
                    return Err(Fault::new(
                        "attribute target is not a member of its source definition",
                    ));
                }
            }
            validate_attribute(module, attribute)?;
        }
    }
    crate::access::validate_types(module)?;
    crate::inheritance::validate(module)?;
    crate::variance::validate(module)?;
    crate::interfaces::validate(module)?;
    if !module.entry.is_empty() {
        let mut candidates = module.functions.iter().filter(|f| {
            f.name == module.entry
                && f.generic_parameters.is_empty()
                && entry_parameters(&f.parameters)
                && !f.is_internal_call()
                && f.pinvoke.is_none()
                && !f.instance
                && f.owner
                    .as_ref()
                    .and_then(|o| module.type_definition(o))
                    .is_none_or(|d| d.generic_parameters.is_empty())
        });
        let entry = candidates.next().ok_or_else(|| {
            Fault::new("entry function with no parameters or one String array not found")
        })?;
        if candidates.next().is_some() {
            return Err(Fault::new("ambiguous entry function"));
        }
        crate::access::check_entry(module, entry)?;
    }
    Ok(())
}

pub(crate) fn check_type(ty: &Type, module: &Module) -> Result<(), Fault> {
    check_type_context(ty, module, 0, 0)
}

pub(crate) fn check_type_context(
    ty: &Type,
    module: &Module,
    arity: impl Into<SignatureContext>,
    depth: usize,
) -> Result<(), Fault> {
    let arity = arity.into();
    check_type_context_seen(
        ty,
        module,
        arity,
        depth,
        &mut std::collections::HashSet::new(),
    )
}

fn check_type_context_seen(
    ty: &Type,
    module: &Module,
    arity: SignatureContext,
    depth: usize,
    seen: &mut std::collections::HashSet<Type>,
) -> Result<(), Fault> {
    if depth > 32 {
        return Err(Fault::new("type nesting exceeds 32"));
    }
    crate::memory_view_contract::signature(module, ty)?;
    if !crate::compositions::is_compound(ty)
        && !matches!(
            ty,
            Type::Constructed { .. } | Type::ArrayRef(_) | Type::Function(_)
        )
        && !matches!(ty, Type::ByRef(target) | Type::ReadOnlyByRef(target) if crate::compositions::is_compound(target) || matches!(target.as_ref(), Type::Constructed { .. }))
        && crate::compositions::contains(ty)
    {
        return Err(Fault::new(
            "compound wrappers require constructed reference classes or reference arrays",
        ));
    }
    if !seen.insert(ty.clone()) {
        return Ok(());
    }
    let mut nested = |ty: &Type| check_type_context_seen(ty, module, arity, depth + 1, seen);
    match ty {
        Type::Tuple(parts) => {
            if parts.is_empty() || parts.len() > 256 {
                return Err(Fault::new("tuple signature requires one to 256 elements"));
            }
            for part in parts {
                if crate::constraints::symbolic(part)
                    || matches!(part, Type::Void | Type::Value | Type::RuntimeTypeHandle)
                    || !(part.is_primitive()
                        || matches!(
                            part,
                            Type::Tuple(_) | Type::Named(_) | Type::Constructed { .. }
                        ))
                {
                    return Err(Fault::new(
                        "tuple elements require closed scalar, nominal or tuple types",
                    ));
                }
                nested(part)?;
            }
            Ok(())
        }
        Type::Union(_) | Type::Intersection(_) => {
            crate::compositions::validate_in_context(module, ty, arity)
        }
        Type::FunctionReturn(operand) => {
            if module.format < 6 {
                return Err(Fault::new("return-type projection requires format 6"));
            }
            Type::function_return(operand.as_ref().clone())?;
            nested(operand)
        }
        Type::Function(shape) => {
            shape.validate()?;
            for parameter in &shape.parameters {
                nested(parameter)?;
            }
            nested(&shape.returns)
        }
        Type::SelfType if !arity.allow_self => {
            Err(Fault::new("Self requires an interface contract signature"))
        }
        Type::Scoped { .. } => Err(Fault::new("unresolved scoped type signature")),
        Type::TypeParameter(index) if *index as usize >= arity.types => {
            Err(Fault::new("type parameter outside declaring context"))
        }
        Type::MethodTypeParameter(index) if *index as usize >= arity.methods => Err(Fault::new(
            "method type parameter outside declaring context",
        )),
        Type::Named(name) => {
            if Type::from_name(name).is_primitive() {
                return Err(Fault::new(
                    "primitive type requires canonical primitive signature encoding",
                ));
            }
            module
                .type_definition(ty)
                .ok_or_else(|| Fault::new(format!("unknown type {name}")))?;
            Ok(())
        }
        Type::Constructed {
            definition,
            arguments,
        } => {
            let def = module
                .type_definition(ty)
                .ok_or_else(|| Fault::new(format!("unknown generic type {definition}")))?;
            if def.generic_parameters.is_empty() || def.generic_parameters.len() != arguments.len()
            {
                return Err(Fault::new("generic type argument count mismatch"));
            }
            if crate::compositions::contains(ty) {
                crate::compositions::check_shape(ty)?;
                if !matches!(
                    def.representation,
                    Representation::Interface | Representation::Record
                ) {
                    return Err(Fault::new(
                        "composition arguments require a record or interface wrapper",
                    ));
                }
                // Validate storage after substitution too: a declaration's T[] or T&
                // must not bypass the current compound value-array/byref restrictions.
                for field in &def.fields {
                    let storage = field.ty.substitute_type_parameters(arguments)?;
                    if matches!(&storage, Type::ByRef(t) | Type::ReadOnlyByRef(t) if crate::compositions::contains(t))
                    {
                        return Err(Fault::new(
                            "compound managed-reference fields are not supported",
                        ));
                    }
                    nested(&storage)?;
                }
            }
            for argument in arguments {
                nested(argument)?;
            }
            crate::constraints::check_type_arguments(module, &def.generic_constraints, arguments)?;
            for inherited in def.base.iter().chain(&def.implements) {
                nested(&inherited.substitute_type_parameters(arguments)?)?;
            }
            Ok(())
        }
        Type::Array(t) | Type::ArrayRef(t) => nested(t),
        Type::InterfaceRef(t) => {
            nested(t)?;
            crate::interfaces::interface_definition(module, t)?;
            Ok(())
        }
        Type::ByRef(t) | Type::ReadOnlyByRef(t) => {
            if matches!(t.as_ref(), Type::ByRef(_) | Type::ReadOnlyByRef(_)) {
                return Err(Fault::new("nested managed references are not supported"));
            }
            nested(t)
        }
        Type::Ptr(t) => {
            if crate::slots::contains(t) {
                return Err(Fault::new(
                    "managed references cannot be stored in pointer or owner types",
                ));
            }
            nested(t)
        }
        _ => Ok(()),
    }
}

fn restrict_reference_arguments(
    function: &crate::metadata::Function,
    args: &mut [Value],
) -> Result<(), Fault> {
    let offset = args.len().saturating_sub(function.parameters.len());
    for (index, value) in args.iter_mut().enumerate() {
        let reference = match value {
            Value::SlotReference(reference)
            | Value::SlotInterface {
                receiver: reference,
                ..
            } => reference,
            _ => continue,
        };
        if (index == 0 && function.receiver_readonly)
            || (index >= offset
                && (function.readonly_parameters.contains(&(index - offset))
                    || matches!(
                        function.parameters.get(index - offset),
                        Some(Type::ReadOnlyByRef(_))
                    )))
        {
            reference.assigned()?;
            reference.restrict_readonly();
        } else {
            reference.require_writable()?;
        }
    }
    Ok(())
}

// Interface variance changes the caller's view, not the String's UTF-8 owner.
// Match ordinary castclass materialization and its heap budget at call boundaries.
fn variant_reference_view(
    value: Value,
    module: &Module,
    target: &Type,
    heap: &mut crate::shared_heap::Access<'_>,
    limits: &Limits,
) -> Result<Value, Fault> {
    if matches!(value, Value::String(_))
        && *target != Type::String
        && module.reference_assignable(&Type::String, target)
    {
        if heap.len() >= limits.heap_objects {
            return Err(Fault::coded(
                crate::FaultCode::HeapLimitExceeded,
                "heap object limit exceeded",
            ));
        }
        let index = heap.allocate(value)?;
        return Ok(Value::ObjectReference(crate::value::ObjectReference {
            reference: heap.address(index)?,
            view: Some(target.clone()),
        }));
    }
    value.for_storage_in(module, target)
}

struct Frame {
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    warm_row: Option<std::sync::Arc<crate::warm_profile::Row>>,
    #[cfg(feature = "experimental-entry-tier")]
    native_body: Option<Option<std::rc::Rc<dyn crate::entry_tier::Body>>>,
    initializing_type: Option<Type>,
    // Caller-visible reference result for variant interface dispatch.
    return_view: Option<Type>,
    queue_callback: bool,
    runtime_callback: bool,
    // Travels with this frame when its activation is parked or restored.
    entry_drain_wait: bool,
    entry_drain_no_result: bool,
    async_result: Option<i64>,
    async_owner: Option<Value>,
    permit: Option<crate::invocation_budget::FramePermit>,
    function: std::rc::Rc<crate::metadata::Function>,
    pc: usize,
    trace_pc: usize,
    args: Vec<crate::slots::Cell>,
    slot_arrays_dirty: std::sync::Arc<std::sync::atomic::AtomicBool>,
    slot_array_usage: std::cell::Cell<Option<crate::arrays::Usage>>,
    constructing: bool,
    construction_object: Option<crate::value::ObjectReference>,
    construction_receiver: Option<crate::SlotReference>,
    construction_storage: Option<crate::slots::Cell>,
    constructor_chained: bool,
    locals: Vec<crate::slots::Cell>,
    stack: EvaluationStack,
    allocations: Vec<crate::memory::Pointer>,
    outputs: Vec<(crate::SlotReference, bool)>,
}

enum FrameService<'a> {
    Instruction(&'a Op),
    #[cfg(feature = "experimental-entry-tier")]
    Bound(&'a crate::entry_tier::BoundCall),
    #[cfg(feature = "experimental-entry-tier")]
    PopCondition,
}

fn branch_condition(frame: &mut Frame) -> Result<bool, Fault> {
    Ok(match frame.pop()? {
        Value::Int32(value) => value != 0,
        Value::Int64(value) => value != 0,
        Value::IntPtr(value) => value != 0,
        Value::UIntPtr(value) => value != 0,
        // A condition tests the address, not pointee validity or lifetime.
        Value::Pointer(pointer) => pointer.address != 0,
        Value::SlotReference(reference)
        | Value::SlotInterface {
            receiver: reference,
            ..
        } => {
            reference.assigned()?;
            true
        }

        _ => {
            return Err(Fault::new(
                "conditional branch requires integer, pointer, or managed reference",
            ));
        }
    })
}

/// Extract only a scalar. Checked field projection borrows a plain value record;
/// managed object views, byrefs, array-bearing records and stores use VM services.
#[cfg(feature = "experimental-entry-tier")]
fn scalar_operand(
    frame: &Frame,
    module: &Module,
    source: crate::entry_tier::ScalarInput,
    field: Option<usize>,
) -> Option<i32> {
    use crate::entry_tier::ScalarInput::*;
    let read = |value: &Value| {
        let value = if let Some(index) = field {
            let Value::Object { ty, fields } = value else {
                return None;
            };
            if !fields
                .iter()
                .all(|v| matches!(v, Value::Int32(_) | Value::Boolean(_)))
            {
                return None;
            }
            crate::access::check_field(module, &frame.function, ty, index).ok()?;
            fields.get(index)?
        } else {
            value
        };
        match value {
            Value::Int32(n) => Some(*n),
            Value::Boolean(v) => Some(i32::from(*v)),
            _ => None,
        }
    };
    match source {
        Stack => read(frame.stack.last()?),
        Constant(n) => field.is_none().then_some(n),
        Argument(i) => read(frame.args.get(i)?.borrow().inspect()?),
        Local(i) => read(frame.locals.get(i)?.borrow().inspect()?),
    }
}

// The evaluation stack carries CLI categories, not declared storage types.
#[derive(Debug, Default)]
struct EvaluationStack(Vec<Value>);
impl EvaluationStack {
    fn push(&mut self, value: Value) {
        self.0.push(value.on_stack());
    }
}
impl std::ops::Deref for EvaluationStack {
    type Target = Vec<Value>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for EvaluationStack {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

// Short-lived frames commonly allocate space for four values on their first push.
// Cache only empty, small buffers; live and parked frames own their entire stack.
#[derive(Default)]
struct EvaluationStackPool {
    free: Vec<EvaluationStack>,
}

impl EvaluationStackPool {
    fn admit(&mut self, stack: &mut EvaluationStack) {
        if stack.capacity() == 0 {
            if let Some(empty) = self.free.pop() {
                *stack = empty;
            }
        }
    }

    fn recycle(&mut self, stack: EvaluationStack) {
        if stack.is_empty() && (1..=4).contains(&stack.capacity()) && self.free.len() < 8 {
            self.free.push(stack);
        }
    }
}

impl Frame {
    fn new(
        function: impl Into<std::rc::Rc<crate::metadata::Function>>,
        args: Vec<Value>,
    ) -> Result<Self, Fault> {
        Self::with_slots(function, args, &mut crate::slots::FrameSlotPool::default())
    }

    fn with_slots(
        function: impl Into<std::rc::Rc<crate::metadata::Function>>,
        mut args: Vec<Value>,
        slots: &mut crate::slots::FrameSlotPool,
    ) -> Result<Self, Fault> {
        Self::from_operands(function.into(), &mut args, 0, slots)
    }

    fn from_operands(
        function: std::rc::Rc<crate::metadata::Function>,
        operands: &mut Vec<Value>,
        start: usize,
        slots: &mut crate::slots::FrameSlotPool,
    ) -> Result<Self, Fault> {
        #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
        let _scope = crate::framework_facts::allocation_subscope(0, 5);
        let args = &mut operands[start..];
        if function.is_abstract {
            return Err(Fault::new("cannot invoke an abstract method body"));
        }
        if function.receiver_byref
            && function.name.ends_with("..ctor")
            && args.len() != function.parameters.len()
        {
            return Err(Fault::new(
                "managed constructor requires newobj or constructor chaining",
            ));
        }
        restrict_reference_arguments(&function, args)?;
        let offset = args.len().saturating_sub(function.parameters.len());
        let mut outputs = vec![];
        for (index, arg) in args.iter_mut().enumerate() {
            if let Value::SlotInterface { receiver, .. } = arg {
                if index >= offset
                    && (function.out_parameters.contains(&(index - offset))
                        || function.out_when_true.contains(&(index - offset)))
                {
                    return Err(Fault::new(
                        "an interface view is not an output storage slot",
                    ));
                }
                receiver.assigned()?;
            }
            if let Value::SlotReference(reference) = arg {
                if index >= offset
                    && (function.out_parameters.contains(&(index - offset))
                        || function.out_when_true.contains(&(index - offset)))
                {
                    *reference = reference.output()?;
                    outputs.push((
                        reference.clone(),
                        function.out_when_true.contains(&(index - offset)),
                    ));
                } else {
                    reference.assigned()?;
                }
            }
        }
        let slot_arrays_dirty = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let mut tracked_slot = |ty, value| {
            let cell = slots.take(ty, value);
            cell.borrow_mut()
                .track_array_usage(slot_arrays_dirty.clone());
            cell
        };
        let locals = function
            .locals
            .iter()
            .map(|ty| tracked_slot(ty.clone(), None))
            .collect();
        Ok(Self {
            #[cfg(feature = "experimental-entry-tier")]
            native_body: None,
            #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
            warm_row: None,
            initializing_type: None,
            return_view: None,
            function,
            pc: 0,
            trace_pc: 0,
            args: operands
                .drain(start..)
                .map(|v| tracked_slot(v.ty(), Some(v)))
                .collect(),
            slot_arrays_dirty,
            slot_array_usage: std::cell::Cell::new(None),
            permit: None,
            queue_callback: false,
            runtime_callback: false,
            entry_drain_wait: false,
            entry_drain_no_result: false,
            async_result: None,
            async_owner: None,
            constructing: false,
            construction_object: None,
            construction_receiver: None,
            construction_storage: None,
            constructor_chained: false,
            locals,
            stack: EvaluationStack::default(),
            allocations: vec![],
            outputs,
        })
    }
    fn check_reference_return(&self, value: &Value) -> Result<(), Fault> {
        value.check_frame_return(|reference| {
            self.args
                .iter()
                .chain(&self.locals)
                .chain(self.construction_storage.iter())
                .any(|cell| reference.addresses(cell))
        })
    }

    fn pop(&mut self) -> Result<Value, Fault> {
        self.stack
            .pop()
            .ok_or_else(|| Fault::new("evaluation stack underflow"))
    }
    fn pointer(&mut self) -> Result<crate::memory::Pointer, Fault> {
        match self.pop()? {
            Value::Pointer(p) => Ok(p),
            _ => Err(Fault::new("expected Ptr")),
        }
    }
    fn args(&mut self, module: &Module, types: &[Type]) -> Result<Vec<Value>, Fault> {
        let start = self.prepare_args(module, types)?;
        Ok(self.stack.split_off(start))
    }

    // Convert in declaration order. The caller retains its prefix; consumers
    // either drain the converted suffix into frame slots or take ownership.
    fn prepare_args(&mut self, module: &Module, types: &[Type]) -> Result<usize, Fault> {
        let start = self
            .stack
            .len()
            .checked_sub(types.len())
            .ok_or_else(|| Fault::new("not enough arguments"))?;
        for (operand, ty) in self.stack[start..].iter_mut().zip(types) {
            let value = std::mem::replace(operand, Value::Void);
            match value.for_storage_in(module, ty) {
                Ok(value) => *operand = value,
                Err(error) => {
                    self.stack.truncate(start);
                    return Err(error);
                }
            }
        }
        Ok(start)
    }
}

// Stored and returned references must be readable. Uninitialized capabilities
// remain confined to direct output-argument paths in this implementation slice.
fn assigned_reference(value: &Value) -> Result<(), Fault> {
    match value {
        Value::MemoryView(view) => view.assigned(),
        Value::ObjectReference(object) => object.reference.assigned(),
        Value::SlotReference(reference) => reference.assigned(),
        Value::SlotInterface { receiver, .. } => receiver.assigned(),
        _ => Ok(()),
    }
}

fn expect(value: &Value, ty: &Type) -> Result<(), Fault> {
    if value.ty() == *ty {
        Ok(())
    } else {
        Err(Fault::new(format!("expected {ty:?}, got {:?}", value.ty())))
    }
}

pub fn run(module: &Module, options: impl Into<ExecutionOptions>) -> Result<Execution, Fault> {
    run_with_library(module, crate::library::system()?, options)
}

/// Execute against an explicitly compiled System library artifact.
pub fn run_with_library(
    module: &Module,
    library: &Module,
    options: impl Into<ExecutionOptions>,
) -> Result<Execution, Fault> {
    if module.entry.is_empty() {
        return Err(Fault::new(
            "cannot execute a library without an entry point",
        ));
    }
    crate::LoadedProgram::with_library(module, library)?.run(options)
}

/// Execute a trusted module with native imports enabled.
///
/// # Safety
/// Every executed native declaration must match its exported C ABI signature.
/// Native code and library initializers/destructors must uphold pointer validity,
/// allocation lifetimes, and Rust's memory safety requirements. Guest metadata alone
/// cannot establish these guarantees. The caller must trust the code being executed.
/// Native code must finish all callback uses on the calling thread before returning;
/// it must not retain, free or return call-scoped callback entry pointers. Returned
/// native callables and their external state must remain valid while wrappers live.
pub unsafe fn run_with_native(
    module: &Module,
    library: &Module,
    options: impl Into<ExecutionOptions>,
) -> Result<Execution, Fault> {
    if module.entry.is_empty() {
        return Err(Fault::new(
            "cannot execute a library without an entry point",
        ));
    }
    // SAFETY: the caller accepts the same native-code contract as LoadedProgram.
    unsafe { crate::LoadedProgram::with_library(module, library)?.run_with_native(options) }
}

pub(crate) fn entry_parameters(parameters: &[Type]) -> bool {
    parameters.is_empty()
        || matches!(parameters, [Type::ArrayRef(element)] if **element == Type::String)
}

pub(crate) fn interpret(
    module: &Module,
    options: ExecutionOptions,
    native_libraries: Option<crate::interop::NativeLibraries>,
) -> Result<Execution, Fault> {
    let entry = module
        .functions
        .iter()
        .position(|f| {
            f.name == module.entry
                && f.generic_parameters.is_empty()
                && entry_parameters(&f.parameters)
                && !f.instance
        })
        .ok_or_else(|| Fault::new("missing entry"))?;
    crate::access::check_entry(module, &module.functions[entry])?;
    interpret_function_core(
        module,
        module.functions[entry].clone(),
        vec![],
        options,
        native_libraries,
        !module.functions[entry].parameters.is_empty(),
    )
}

pub(crate) fn interpret_function(
    module: &Module,
    function: crate::metadata::Function,
    arguments: Vec<Value>,
    options: ExecutionOptions,
    native_libraries: Option<crate::interop::NativeLibraries>,
) -> Result<Execution, Fault> {
    interpret_function_core(
        module,
        function,
        arguments,
        options,
        native_libraries,
        false,
    )
}

fn interpret_function_core(
    module: &Module,
    function: crate::metadata::Function,
    arguments: Vec<Value>,
    options: ExecutionOptions,
    native_libraries: Option<crate::interop::NativeLibraries>,
    entry_arguments: bool,
) -> Result<Execution, Fault> {
    let debugger = options.debugger.clone();
    if let Some(debugger) = &debugger {
        debugger.begin()?;
    }
    let result = (|| {
        let initial_fault = |fault: Fault| {
            fault.with_stack_trace(crate::StackTrace::capture(std::iter::once((&function, 0))))
        };
        options
            .check_cancellation(&function.name, 0)
            .map_err(initial_fault)?;
        let limits = options.limits;
        if limits.frames == 0 {
            return Err(initial_fault(Fault::coded(
                crate::FaultCode::StackOverflow,
                "frame limit exceeded",
            )));
        }
        let mut frames = vec![Frame::new(function, arguments)?];
        let result = interpret_frames(
            module,
            &mut frames,
            options,
            native_libraries,
            entry_arguments,
        );
        result.map_err(|fault: Fault| {
            fault.with_stack_trace(crate::StackTrace::capture(
                frames
                    .iter()
                    .rev()
                    .map(|frame| (frame.function.as_ref(), frame.trace_pc)),
            ))
        })
    })();
    if let (Some(debugger), Err(fault)) = (&debugger, &result) {
        if debugger.snapshot().revision == 0 {
            debugger.finish(Default::default(), Some(fault));
        }
    }
    result
}

fn interpret_frames(
    module: &Module,
    frames: &mut Vec<Frame>,
    options: ExecutionOptions,
    mut native_libraries: Option<crate::interop::NativeLibraries>,
    entry_arguments: bool,
) -> Result<Execution, Fault> {
    let owner = crate::shared_heap::Owner::with_collector(
        options.limits.frames.saturating_add(1),
        options.garbage_collector,
    );
    let mut participant = owner.participant()?;
    let mut output = vec![];
    let mut console_bytes = [Vec::new(), Vec::new()];
    let invocation = crate::invocation::Invocation::with_cancellation(
        options.limits,
        options.cancellation.clone().unwrap_or_default(),
    );
    let mut state = InstructionState::with_invocation(invocation);
    if entry_arguments {
        // ExecutionOptions retains argv[0] for Environment; Main receives only user arguments.
        let payload = Value::Array {
            element: Type::String,
            elements: options
                .arguments
                .iter()
                .skip(1)
                .map(|text| Value::String(text.clone().into()))
                .collect(),
        };
        let value = crate::arrays::string_snapshot(
            Value::Erased(Box::new(payload)),
            &mut participant.enter(),
            &options.limits,
        )?;
        frames[0]
            .args
            .push(crate::slots::Slot::cell(value.ty(), Some(value)));
        state.arrays_used = true;
    }
    let work_scope = crate::invocation_work::Scope(state.invocation.clone());
    let mut memory = state.invocation.memory.clone();
    let libraries = state.invocation.native_libraries.clone();
    *libraries.lock().expect("native library lock poisoned") = native_libraries.take();
    let result = drive_instructions(
        module,
        frames,
        &options,
        &mut native_libraries,
        &mut participant,
        &mut memory,
        &mut output,
        &mut console_bytes,
        &mut state,
    );
    // Stop/join shared jobs before releasing services or exporting either heap.
    let stopped = state.invocation.shutdown();
    state
        .invocation
        .work
        .drain_output(&mut output, &mut console_bytes);
    let result = result.and_then(|value| stopped.map(|_| value));
    drop(work_scope);
    // Source teardown may join host workers; never hold the managed graph gate.
    drop(state);
    let mut heap = participant.enter();
    if let Ok(value) = &result {
        let mut roots = Vec::new();
        crate::gc::trace(value, &mut roots);
        heap.collect(roots, crate::CollectionReason::ExecutionCompleted)?;
    }
    if let Some(debugger) = &options.debugger {
        let mut snapshot = debug_snapshot(module, frames, &heap, &memory, &output, result.is_err());
        if let Ok(value) = &result {
            snapshot.result = Some(debug_value(module, frames, value, 0, &mut 2048));
        }
        debugger.finish(snapshot, result.as_ref().err());
    }
    drop(heap);
    drop(participant);
    let heap = owner.into_heap()?;
    let memory = memory.into_heap()?;
    let native_libraries = std::sync::Arc::try_unwrap(libraries)
        .map_err(|_| Fault::new("native libraries still have active contexts"))?
        .into_inner()
        .map_err(|_| Fault::new("native library lock poisoned"))?;
    result.map(|value| Execution {
        value,
        output,
        stdout: std::mem::take(&mut console_bytes[0]),
        stderr: std::mem::take(&mut console_bytes[1]),
        heap,
        memory,
        native_libraries,
    })
}

#[allow(clippy::too_many_arguments)]
fn drive_instructions(
    module: &Module,
    frames: &mut Vec<Frame>,
    options: &ExecutionOptions,
    native_libraries: &mut Option<crate::interop::NativeLibraries>,
    participant: &mut crate::shared_heap::Participant,
    memory: &mut crate::memory::SharedMemory,
    output: &mut Vec<String>,
    console_bytes: &mut [Vec<u8>; 2],
    state: &mut InstructionState,
) -> Result<Value, Fault> {
    crate::runtime_lookup::with_module(module, || {
        let result = loop {
            if let Err(fault) = transfer_task_output(state, output, console_bytes) {
                break Err(fault);
            }
            if let Some(control) = &state.work_control {
                if let Err(fault) = control.check() {
                    break Err(fault);
                }
            }
            let mut heap = match participant.enter_cancellable(|| {
                state
                    .work_control
                    .as_ref()
                    .is_some_and(|control| control.is_cancelled())
            }) {
                Ok(heap) => heap,
                Err(fault) => break Err(fault),
            };
            match interpret_instructions(
                module,
                frames,
                options,
                native_libraries,
                &mut heap,
                memory,
                output,
                console_bytes,
                state,
                1024,
            ) {
                Ok(InstructionProgress::Suspended) => continue,
                Ok(InstructionProgress::Waiting) => {
                    drop(heap);
                    if state.foreign_depth != 0 {
                        break Err(Fault::new(
                            "native callback cannot suspend managed execution",
                        ));
                    }
                    if !state.parked_activations.is_empty() {
                        let timeout = state
                            .parked_activations
                            .iter()
                            .filter_map(|activation| activation.boundary.operation)
                            .map(|id| state.async_operations.wait_timeout(id))
                            .min()
                            .unwrap_or(crate::scheduler::POLL_INTERVAL);
                        state.invocation.wake.park(timeout);
                    } else {
                        state.invocation.park_dispatch(&state.dispatch_identity);
                    }
                }
                Ok(InstructionProgress::HostCall(mut call)) => {
                    drop(heap);
                    if let Err(fault) = transfer_task_output(state, output, console_bytes) {
                        break Err(fault);
                    }
                    let value = match call.run(
                        module,
                        state,
                        native_libraries,
                        memory,
                        output,
                        console_bytes,
                        options,
                        participant,
                        frames.len(),
                    ) {
                        Ok(value) => value,
                        Err(fault) => break Err(fault),
                    };
                    let mut heap = match participant.enter_cancellable(|| {
                        state
                            .work_control
                            .as_ref()
                            .is_some_and(|control| control.is_cancelled())
                    }) {
                        Ok(heap) => heap,
                        Err(fault) => break Err(fault),
                    };
                    if let Err(fault) = call.resume(value, frames) {
                        break Err(fault);
                    }
                    if frames
                        .iter()
                        .any(|frame| frame.stack.len() > options.limits.stack)
                    {
                        break Err(Fault::coded(
                            crate::FaultCode::EvaluationStackOverflow,
                            "evaluation stack limit exceeded",
                        ));
                    }
                    let usage = match frame_array_usage(
                        frames,
                        &state.parked_activations,
                        state.invocation_result.as_ref(),
                        &state.invocation.limits,
                    ) {
                        Ok(usage) => usage,
                        Err(fault) => break Err(fault),
                    };
                    heap.publish_arrays(usage, state.arrays_used);
                    let dispatch = state
                        .invocation
                        .dispatch
                        .lock()
                        .expect("dispatch lock poisoned");
                    if let Err(fault) = heap.publish(execution_roots(
                        frames,
                        &state.parked_activations,
                        &state.async_operations,
                        &dispatch.scheduler,
                        dispatch.default_task_queue.as_ref(),
                        state.invocation_result.as_ref(),
                    )) {
                        break Err(fault);
                    }
                }
                Ok(InstructionProgress::Completed(value)) => break Ok(value),
                Err(fault) => break Err(fault),
            }
        };
        if let Err(fault) = &result {
            state
                .invocation
                .statics
                .lock()
                .unwrap()
                .initialization
                .fail_owner(&state.dispatch_identity, fault);
        }
        let output_result = transfer_task_output(state, output, console_bytes);
        result.and_then(|value| output_result.map(|_| value))
    })
}

fn completion_notification_frame(
    module: &Module,
    queue: Value,
    callback: Value,
) -> Result<Frame, Fault> {
    let post = task_queue::method(module, &queue.ty(), "Post", &[callback.ty()])?;
    Frame::new(post.clone(), vec![queue, callback])
}

// All interpreter-owned managed roots, shared by automatic and explicit collections.
fn execution_roots(
    frames: &[Frame],
    parked: &[ParkedActivation],
    operations: &crate::runtime_async::Operations,
    scheduler: &crate::scheduler::Scheduler,
    default_task_queue: Option<&Value>,
    invocation_result: Option<&Value>,
) -> crate::shared_heap::PublishedRoots {
    let mut roots = vec![];
    scheduler.trace_roots(&mut roots);
    for value in default_task_queue.into_iter().chain(invocation_result) {
        crate::gc::trace(value, &mut roots);
    }
    trace_frames(frames, &mut roots);
    let mut result = crate::shared_heap::PublishedRoots::from(roots);
    for activation in parked {
        let mut references = Vec::new();
        trace_frames(&activation.frames, &mut references);
        if activation
            .boundary
            .operation
            .is_none_or(|id| operations.is_ready(id))
        {
            // Completion transfers ownership from its callback to runnable work.
            result.strong.extend(references);
            continue;
        }
        if let Some(owner) = activation
            .frames
            .iter()
            .find_map(|f| f.async_owner.as_ref())
        {
            let mut ids = Vec::new();
            crate::gc::trace(owner, &mut ids);
            result
                .conditional
                .entry(ids[0])
                .or_default()
                .extend(references);
        } else {
            result.strong.extend(references);
        }
    }
    result
}
fn trace_frames(frames: &[Frame], roots: &mut Vec<usize>) {
    for frame in frames {
        if let Some(owner) = &frame.async_owner {
            crate::gc::trace(owner, roots);
        }
        if let Some(object) = &frame.construction_object {
            roots.push(object.allocation_id());
        }
        for cell in frame
            .args
            .iter()
            .chain(&frame.locals)
            .chain(frame.construction_storage.iter())
        {
            cell.borrow().trace_heap(roots);
        }
        for value in frame.stack.iter() {
            crate::gc::trace(value, roots);
        }
    }
}
fn reap_async(
    heap: &crate::shared_heap::Access<'_>,
    parked: &mut Vec<ParkedActivation>,
    operations: &mut crate::runtime_async::Operations,
) {
    parked.retain(|activation| {
        let owner = activation
            .frames
            .iter()
            .find_map(|f| f.async_owner.as_ref());
        let dead = owner.is_some_and(|value| {
            let mut ids = Vec::new();
            crate::gc::trace(value, &mut ids);
            ids.first().is_some_and(|id| !heap.contains(*id))
        });
        if dead {
            for frame in &activation.frames {
                if let Some(id) = frame.async_result {
                    operations.abandon(id);
                }
            }
        }
        !dead
    });
    operations.reap(heap);
}

struct ParkedActivation {
    frames: Vec<Frame>,
    boundary: RuntimeAsyncBoundary,
    callback: bool,
    array_summary: Option<ParkedArraySummary>,
}

#[derive(Default)]
struct ParkedArraySummary {
    dirty: std::sync::Arc<std::sync::atomic::AtomicBool>,
    usage: std::cell::Cell<Option<crate::arrays::Usage>>,
}

impl ParkedActivation {
    fn new(frames: Vec<Frame>, boundary: RuntimeAsyncBoundary, callback: bool) -> Self {
        // Constructor storage can be shared independently of the frame's slots.
        let array_summary = frames
            .iter()
            .all(|f| f.construction_storage.is_none())
            .then(ParkedArraySummary::default);
        if let Some(summary) = &array_summary {
            for frame in &frames {
                for cell in frame.args.iter().chain(&frame.locals) {
                    cell.borrow_mut()
                        .redirect_array_invalidation(summary.dirty.clone());
                }
            }
        }
        Self {
            frames,
            boundary,
            callback,
            array_summary,
        }
    }

    fn resume(self) -> Vec<Frame> {
        if self.array_summary.is_some() {
            for frame in &self.frames {
                frame.slot_array_usage.set(None);
                for cell in frame.args.iter().chain(&frame.locals) {
                    cell.borrow_mut()
                        .redirect_array_invalidation(frame.slot_arrays_dirty.clone());
                }
            }
        }
        self.frames
    }

    fn add_array_usage(
        &self,
        usage: &mut crate::arrays::Usage,
        limits: &Limits,
    ) -> Result<(), Fault> {
        let Some(summary) = &self.array_summary else {
            return add_frame_arrays(&self.frames, usage, limits);
        };
        // Clear before inspection so a write during measurement is observed on the next check.
        let dirty = summary.dirty.load(std::sync::atomic::Ordering::Acquire);
        if dirty || summary.usage.get().is_none() {
            summary
                .dirty
                .store(false, std::sync::atomic::Ordering::Relaxed);
            summary.usage.set(None);
            for frame in &self.frames {
                frame.slot_array_usage.set(None);
            }
            let mut measured = crate::arrays::Usage::default();
            add_frame_arrays(&self.frames, &mut measured, limits)?;
            summary.usage.set(Some(measured));
        }
        usage.add(
            summary.usage.get().expect("complete parked array summary"),
            limits,
        )
    }
}

#[derive(Clone, Copy)]
struct RuntimeAsyncBoundary {
    depth: usize,
    dispatched: bool,
    no_result: bool,
    operation: Option<i64>,
    started: Option<i64>,
    observation: RuntimeAsyncObservation,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RuntimeAsyncObservation {
    Int32,
    Unit,
    Completion,
}

// Direct targets and their closed type operands depend only on this execution's
// immutable module. Keep caller access checks and receiver checks at each call.
#[derive(Default)]
struct CallTargets {
    constructors: std::collections::HashMap<FunctionRef, std::rc::Rc<crate::metadata::Function>>,
    checked: std::collections::HashMap<FunctionRef, std::rc::Rc<crate::metadata::Function>>,
    instructions: usize,
}

impl CallTargets {
    fn resolve(
        &self,
        module: &Module,
        target: &FunctionRef,
    ) -> Result<std::rc::Rc<crate::metadata::Function>, Fault> {
        if let Some(function) = self.checked.get(target) {
            return Ok(function.clone());
        }
        resolve(module, target).map(std::rc::Rc::new)
    }

    // Type initialization precedes newobj validation. On a cold target, perform
    // ordinary resolution here so an invalid constructor faults in the same order.
    fn construction_owner_target(
        &self,
        module: &Module,
        target: &FunctionRef,
    ) -> Result<std::rc::Rc<crate::metadata::Function>, Fault> {
        if let Some(function) = self.constructors.get(target) {
            return Ok(function.clone());
        }
        resolve(module, target).map(std::rc::Rc::new)
    }

    fn constructor(
        &mut self,
        module: &Module,
        target: &FunctionRef,
    ) -> Result<std::rc::Rc<crate::metadata::Function>, Fault> {
        if let Some(function) = self.constructors.get(target) {
            return Ok(function.clone());
        }
        let function = std::rc::Rc::new(resolve_constructor(module, target)?);
        // Generic substitution may retain tuple labels that do not participate
        // in FunctionRef equality. Cache only bodies fixed by their declaration.
        if matches!(target.owner, Some(Type::Named(_) | Type::String))
            && target.generic_arguments.is_empty()
            && self.reserve_target(function.body.len())
        {
            self.instructions += function.body.len();
            self.constructors.insert(target.clone(), function.clone());
        }
        Ok(function)
    }

    fn reserve_target(&mut self, body_len: usize) -> bool {
        const MAX_TARGETS: usize = 1024;
        const MAX_INSTRUCTIONS: usize = 65536;
        if body_len > MAX_INSTRUCTIONS {
            return false;
        }
        // Hosting startup and request handling have different working sets.
        // Reclaim the bounded cache when full so new hot targets can enter it.
        if self.checked.len() + self.constructors.len() >= MAX_TARGETS
            || body_len > MAX_INSTRUCTIONS - self.instructions
        {
            self.checked.clear();
            self.constructors.clear();
            self.instructions = 0;
        }
        true
    }

    fn validate(
        &mut self,
        module: &Module,
        target: &FunctionRef,
        callee: &std::rc::Rc<crate::metadata::Function>,
    ) -> Result<(), Fault> {
        if self.checked.contains_key(target) {
            return Ok(());
        }
        #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
        let _scope = crate::framework_facts::allocation_subscope(0, 6);
        callee.map_type_uses(|ty, is_token| {
            if is_token {
                crate::type_identity::describe_token(module, ty)?;
                return Ok(ty.clone());
            }
            check_type_context(
                ty,
                module,
                SignatureContext {
                    types: 0,
                    methods: 0,
                    allow_self: true,
                },
                0,
            )?;
            Ok(ty.clone())
        })?;
        // A program can manufacture many closed generic targets. Bound both
        // retained signatures and total instructions across their bodies.
        if self.reserve_target(callee.body.len()) {
            self.instructions += callee.body.len();
            self.checked.insert(target.clone(), callee.clone());
        }
        Ok(())
    }
}

// Closed layouts are immutable for this execution. Only retain successful
// resolutions. Field visibility, receiver and write checks depend on the caller.
#[derive(Default)]
struct FieldLayouts {
    by_name: std::collections::HashMap<String, Vec<crate::metadata::Field>>,
    field_count: usize,
}

impl FieldLayouts {
    fn get(
        &mut self,
        module: &Module,
        owner: &Type,
    ) -> Result<std::borrow::Cow<'_, [crate::metadata::Field]>, Fault> {
        use std::borrow::Cow;
        // Tuple labels can differ on equal structural types, including inside
        // generic arguments. Retain only layouts fixed by a nominal name.
        let Type::Named(name) = owner else {
            return Ok(Cow::Owned(module.instantiated_fields(owner)?));
        };
        if self.by_name.contains_key(name) {
            return Ok(Cow::Borrowed(&self.by_name[name]));
        }
        let fields = module.instantiated_fields(owner)?;
        if self.by_name.len() >= 1024 || fields.len() > 4096 - self.field_count {
            return Ok(Cow::Owned(fields));
        }
        self.field_count += fields.len();
        Ok(Cow::Borrowed(
            self.by_name.entry(name.clone()).or_insert(fields),
        ))
    }
}

/// State that survives an instruction-boundary suspension. File handles, interning
/// budgets, scheduler and native memory share invocation ownership.
struct InstructionState {
    call_targets: CallTargets,
    field_layouts: FieldLayouts,
    frame_slots: crate::slots::FrameSlotPool,
    evaluation_stacks: EvaluationStackPool,
    foreign_depth: usize,
    collection_threshold: usize,
    arrays_used: bool,
    invocation: std::sync::Arc<crate::invocation::Invocation>,
    invocation_result: Option<Value>,
    entry_drain_active: bool,
    yield_boundaries: Vec<RuntimeAsyncBoundary>,
    async_operations: crate::runtime_async::Operations,
    parked_activations: Vec<ParkedActivation>,
    // None while choosing work; false for entry frames, true for a detached callback.
    active_callback: Option<bool>,
    drain_required: bool,
    budget: std::sync::Arc<crate::invocation_budget::Budget>,
    completion_boundary: Option<Value>,
    dispatch_identity: std::sync::Arc<()>,
    work_control: Option<crate::task_work::Control>,
    work_output_bytes: usize,
    work_revision: usize,
}
impl InstructionState {
    #[cfg(test)]
    fn new(limits: Limits) -> Self {
        Self::with_invocation(crate::invocation::Invocation::new(limits))
    }

    fn with_invocation(invocation: std::sync::Arc<crate::invocation::Invocation>) -> Self {
        let limits = invocation.limits;
        let budget = invocation.budget.clone();
        Self {
            call_targets: CallTargets::default(),
            field_layouts: FieldLayouts::default(),
            frame_slots: Default::default(),
            evaluation_stacks: Default::default(),
            foreign_depth: 0,
            collection_threshold: limits.heap_objects.min(64),
            arrays_used: false,
            invocation,
            invocation_result: None,
            entry_drain_active: false,
            yield_boundaries: Vec::new(),
            async_operations: Default::default(),
            parked_activations: Vec::new(),
            active_callback: Some(false),
            drain_required: true,
            budget,
            completion_boundary: None,
            dispatch_identity: std::sync::Arc::new(()),
            work_control: None,
            work_output_bytes: 0,
            work_revision: 0,
        }
    }
}
#[path = "vm_foreign_callbacks.rs"]
mod foreign_callbacks;

#[path = "vm_guest_work.rs"]
mod guest_work;
use guest_work::transfer_task_output;

#[path = "vm_task_atomic.rs"]
mod task_atomic;
#[path = "vm_task_queue.rs"]
mod task_queue;

#[path = "vm_host_call.rs"]
mod host_call;
use host_call::HostCall;

// Keep completed values inline: this transient result does not need a heap allocation.
#[allow(clippy::large_enum_variant)]
enum InstructionProgress {
    Suspended,
    Waiting,
    HostCall(Box<HostCall>),
    Completed(Value),
}

fn frame_array_usage(
    frames: &[Frame],
    parked: &[ParkedActivation],
    result: Option<&Value>,
    limits: &Limits,
) -> Result<crate::arrays::Usage, Fault> {
    let mut usage = crate::arrays::Usage::default();
    if let Some(value) = result {
        crate::arrays::measure(value, &mut usage, limits)?;
    }
    add_frame_arrays(frames, &mut usage, limits)?;
    for activation in parked {
        activation.add_array_usage(&mut usage, limits)?;
    }
    Ok(usage)
}

fn add_frame_arrays(
    frames: &[Frame],
    usage: &mut crate::arrays::Usage,
    limits: &Limits,
) -> Result<(), Fault> {
    for frame in frames {
        // Arguments/locals have stable storage. Alias writes invalidate their
        // frame's numeric summary even while that activation is parked. Stack
        // values and separate construction storage are still measured each time.
        if frame
            .slot_arrays_dirty
            .load(std::sync::atomic::Ordering::Relaxed)
            || frame.slot_array_usage.get().is_none()
        {
            let mut measured = crate::arrays::Usage::default();
            for cell in frame.args.iter().chain(&frame.locals) {
                cell.borrow().array_usage(&mut measured, limits)?;
            }
            frame.slot_array_usage.set(Some(measured));
            frame
                .slot_arrays_dirty
                .store(false, std::sync::atomic::Ordering::Relaxed);
        }
        usage.add(
            frame
                .slot_array_usage
                .get()
                .expect("complete frame array summary"),
            limits,
        )?;
        if let Some(cell) = &frame.construction_storage {
            cell.borrow().array_usage(usage, limits)?;
        }
        for value in frame.stack.iter() {
            crate::arrays::measure(value, usage, limits)?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn interpret_instructions(
    module: &Module,
    frames: &mut Vec<Frame>,
    options: &ExecutionOptions,
    _native_libraries: &mut Option<crate::interop::NativeLibraries>,
    heap: &mut crate::shared_heap::Access<'_>,
    memory: &mut crate::memory::SharedMemory,
    output: &mut Vec<String>,
    console_bytes: &mut [Vec<u8>; 2],
    state: &mut InstructionState,
    quantum: usize,
) -> Result<InstructionProgress, Fault> {
    let invocation = state.invocation.clone();
    invocation.work.check()?;
    // Lock order is graph -> dispatch. Parking, joining and host I/O hold neither.
    let mut dispatch = invocation.dispatch.lock().expect("dispatch lock poisoned");
    dispatch.bind(heap)?;
    reap_async(
        heap,
        &mut state.parked_activations,
        &mut state.async_operations,
    );
    let initial = frame_array_usage(
        frames,
        &state.parked_activations,
        state.invocation_result.as_ref(),
        &invocation.limits,
    )?;
    heap.publish_arrays(initial, state.arrays_used);
    let result = interpret_instructions_with_dispatch(
        module,
        frames,
        options,
        _native_libraries,
        heap,
        memory,
        output,
        console_bytes,
        state,
        quantum,
        &mut dispatch,
    );
    let publication = dispatch.publish(heap).and_then(|_| {
        let mut usage = frame_array_usage(
            frames,
            &state.parked_activations,
            state.invocation_result.as_ref(),
            &invocation.limits,
        )?;
        if let Some(value) = &state.completion_boundary {
            crate::arrays::measure(value, &mut usage, &invocation.limits)?;
        }
        match &result {
            Ok(InstructionProgress::Completed(value)) => {
                crate::arrays::measure(value, &mut usage, &invocation.limits)?;
            }
            Ok(InstructionProgress::HostCall(call)) => {
                call.array_usage(&mut usage, &invocation.limits)?
            }
            _ => {}
        }
        heap.publish_arrays(usage, state.arrays_used);
        if heap.check_arrays(usage, &invocation.limits).is_err() {
            let mut roots = execution_roots(
                frames,
                &state.parked_activations,
                &state.async_operations,
                &dispatch.scheduler,
                dispatch.default_task_queue.as_ref(),
                state.invocation_result.as_ref(),
            );
            if let Some(value) = &state.completion_boundary {
                crate::gc::trace(value, &mut roots);
            }
            match &result {
                Ok(InstructionProgress::Completed(value)) => crate::gc::trace(value, &mut roots),
                Ok(InstructionProgress::HostCall(call)) => call.trace_roots(&mut roots),
                _ => {}
            }
            heap.collect(roots, crate::CollectionReason::AllocationPressure)?;
            reap_async(
                heap,
                &mut state.parked_activations,
                &mut state.async_operations,
            );
            let mut usage = frame_array_usage(
                frames,
                &state.parked_activations,
                state.invocation_result.as_ref(),
                &invocation.limits,
            )?;
            if let Some(value) = &state.completion_boundary {
                crate::arrays::measure(value, &mut usage, &invocation.limits)?;
            }
            match &result {
                Ok(InstructionProgress::Completed(value)) => {
                    crate::arrays::measure(value, &mut usage, &invocation.limits)?
                }
                Ok(InstructionProgress::HostCall(call)) => {
                    call.array_usage(&mut usage, &invocation.limits)?
                }
                _ => {}
            }
            heap.publish_arrays(usage, state.arrays_used);
            heap.check_arrays(usage, &invocation.limits)?;
        }
        Ok(())
    });
    match result.and_then(|progress| publication.map(|_| progress)) {
        Ok(progress) => Ok(progress),
        Err(fault) => {
            if dispatch
                .owner
                .upgrade()
                .is_some_and(|owner| std::sync::Arc::ptr_eq(&owner, &state.dispatch_identity))
            {
                dispatch.owner = std::sync::Weak::new();
            }
            Err(fault)
        }
    }
}

fn runtime_submission_frame(module: &Module, callback: &Value) -> Result<Frame, Fault> {
    let Value::Function(binding) = callback else {
        return Err(Fault::new("Invalid scheduler callback"));
    };
    let contract = crate::function_objects::contract(module, &binding.ty)?;
    let callee = resolve(module, binding.managed_target()?)?;
    crate::function_objects::compatible(&contract, &callee)?;
    callback.ensure_heap_references()?;
    let args = binding
        .receiver
        .iter()
        .map(|receiver| (**receiver).clone())
        .collect();
    let mut frame = Frame::new(callee, args)?;
    frame.runtime_callback = true;
    Ok(frame)
}

#[allow(clippy::too_many_arguments)]
fn interpret_instructions_with_dispatch(
    module: &Module,
    frames: &mut Vec<Frame>,
    options: &ExecutionOptions,
    _native_libraries: &mut Option<crate::interop::NativeLibraries>,
    heap: &mut crate::shared_heap::Access<'_>,
    memory: &mut crate::memory::SharedMemory,
    output: &mut Vec<String>,
    console_bytes: &mut [Vec<u8>; 2],
    state: &mut InstructionState,
    quantum: usize,
    dispatch: &mut crate::invocation::Dispatch,
) -> Result<InstructionProgress, Fault> {
    if quantum == 0 {
        return Err(Fault::new("instruction quantum must be positive"));
    }
    let limits = options.limits;
    let InstructionState {
        call_targets,
        field_layouts,
        frame_slots,
        evaluation_stacks,
        foreign_depth,
        collection_threshold,
        arrays_used,
        invocation,
        invocation_result,
        entry_drain_active,
        yield_boundaries,
        async_operations,
        parked_activations,
        active_callback,
        drain_required,
        budget,
        completion_boundary,
        dispatch_identity,
        work_control,
        work_output_bytes: _,
        work_revision,
    } = state;
    let crate::invocation::Dispatch {
        scheduler,
        default_task_queue,
        owner,
        ..
    } = dispatch;
    let has_initializers = module
        .functions
        .iter()
        .any(crate::type_initialization::is_initializer);
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    let mut attribution = crate::warm_profile::enabled().then(crate::warm_profile::Active::default);
    let mut executed = 0;
    reap_async(heap, parked_activations, async_operations);
    'execution: loop {
        // Admit new frames before they execute or become a parked continuation.
        // Existing permits remain charged across host waits and instruction pauses.
        for frame in frames.iter_mut().rev() {
            if let Some(permit) = &frame.permit {
                if !permit.belongs_to(budget) {
                    return Err(Fault::new("frame belongs to another invocation budget"));
                }
                break;
            } else {
                frame.permit = Some(budget.frame()?);
                evaluation_stacks.admit(&mut frame.stack);
            }
        }
        if let Some(value) = completion_boundary.take() {
            // Entry draining must not occupy the active stack while retained
            // callbacks are runnable. Preserve its caller chain as an unowned
            // activation, restored only after the other work has drained.
            if *entry_drain_active
                && yield_boundaries.is_empty()
                && frames.last().is_some_and(|frame| frame.entry_drain_wait)
            {
                let depth = frames.len();
                parked_activations.push(ParkedActivation::new(
                    std::mem::take(frames),
                    RuntimeAsyncBoundary {
                        depth,
                        dispatched: true,
                        no_result: false,
                        operation: None,
                        started: None,
                        observation: RuntimeAsyncObservation::Unit,
                    },
                    false,
                ));
            }
            if frames.is_empty() && yield_boundaries.is_empty() && !parked_activations.is_empty() {
                if active_callback.take() == Some(false)
                    && invocation_result.is_none()
                    && !*entry_drain_active
                {
                    *invocation_result = Some(value.clone());
                }
                options.check_cancellation("RuntimeAsync.Dispatch", 0)?;
                if let Some(index) = parked_activations.iter().position(|activation| {
                    activation
                        .boundary
                        .operation
                        .is_some_and(|id| async_operations.is_ready(id))
                }) {
                    let activation = parked_activations.remove(index);
                    yield_boundaries.push(activation.boundary);
                    *active_callback = Some(activation.callback);
                    *frames = activation.resume();
                    *completion_boundary = Some(Value::Void);
                    continue;
                }
                // No ready retained activation: continue through the shared dispatcher.
                // Managed Promise notifications and host completions can make these
                // operations ready; waiting here would starve both sources.
            }
            if let Some(&RuntimeAsyncBoundary {
                depth,
                dispatched,
                no_result,
                operation,
                started,
                observation,
            }) = yield_boundaries.last()
            {
                options.check_cancellation(
                    if operation.is_some() {
                        "RuntimeAsyncAwait"
                    } else {
                        "RuntimeAsyncYield"
                    },
                    0,
                )?;
                if !crate::invocation::Dispatch::claim_owner(owner, dispatch_identity) {
                    heap.publish(execution_roots(
                        frames,
                        parked_activations,
                        async_operations,
                        scheduler,
                        default_task_queue.as_ref(),
                        invocation_result.as_ref(),
                    ))?;
                    *completion_boundary = Some(value);
                    return Ok(InstructionProgress::Waiting);
                }
                if frames.len() != depth {
                    return Err(Fault::new("Invalid runtime yield boundary"));
                }
                let resumed = match operation {
                    Some(id) if observation == RuntimeAsyncObservation::Completion => {
                        async_operations.read_completion(id)?.map(Value::Boolean)
                    }
                    Some(id) if observation == RuntimeAsyncObservation::Unit => {
                        async_operations.read_unit(id)?.map(|()| Value::Void)
                    }
                    Some(id) => async_operations.read_ready(id)?.map(Value::Int32),
                    None if dispatched => Some(started.map_or(Value::Void, Value::Int64)),
                    None => None,
                };
                if resumed.is_none()
                    && scheduler.install_submission(|callback| {
                        if frames.len() >= limits.frames {
                            return Err(Fault::coded(
                                crate::FaultCode::StackOverflow,
                                "frame limit exceeded",
                            ));
                        }
                        frames.push(runtime_submission_frame(module, callback)?);
                        Ok(())
                    })?
                {
                    yield_boundaries.last_mut().unwrap().dispatched = true;
                    continue;
                }
                if operation.is_some() && resumed.is_none() {
                    let mut boundary = yield_boundaries.pop().unwrap();
                    let base = yield_boundaries.last().map_or(0, |parent| parent.depth);
                    let detached = frames.split_off(base);
                    boundary.depth -= base;
                    let callback = if base == 0 {
                        active_callback.take().unwrap_or(true)
                    } else {
                        true
                    };
                    // The activation may have posted managed Promise notifications
                    // before suspending, without completing a runtime callback.
                    *drain_required = true;
                    parked_activations.push(ParkedActivation::new(detached, boundary, callback));
                    *completion_boundary = Some(Value::Void);
                    continue;
                }
                // The interpreter kept the ordinary caller chain alive. Returning
                // from the callback resumes at the instruction after the yield call.
                yield_boundaries.pop();
                let caller = frames
                    .last_mut()
                    .ok_or_else(|| Fault::new("Missing runtime yield caller"))?;
                if !no_result && caller.stack.len() >= limits.stack {
                    return Err(Fault::coded(
                        crate::FaultCode::EvaluationStackOverflow,
                        "evaluation stack limit exceeded",
                    ));
                }
                if !no_result {
                    caller.stack.push(resumed.unwrap_or(Value::Void));
                }
                continue;
            }
            if frames.is_empty()
                && active_callback.take() == Some(true)
                && invocation_result.is_none()
            {
                return Err(Fault::new("Runtime async callback lost entry activation"));
            }
            if (*foreign_depth != 0 && frames.is_empty() && yield_boundaries.is_empty())
                || (work_control.is_some() && !*entry_drain_active)
            {
                let mut roots = Vec::new();
                crate::gc::trace(&value, &mut roots);
                heap.publish(roots)?;
                return Ok(InstructionProgress::Completed(value));
            }
            options.check_cancellation("TaskQueue.Dispatch", 0)?;
            if !crate::invocation::Dispatch::claim_owner(owner, dispatch_identity) {
                let mut roots = execution_roots(
                    frames,
                    parked_activations,
                    async_operations,
                    scheduler,
                    default_task_queue.as_ref(),
                    invocation_result.as_ref(),
                );
                crate::gc::trace(&value, &mut roots);
                heap.publish(roots)?;
                *completion_boundary = Some(value);
                return Ok(InstructionProgress::Waiting);
            }
            let (_, revision) = invocation.work.activity();
            if work_control.is_none() && revision != *work_revision {
                *work_revision = revision;
                *drain_required = true;
            }
            // Run ready default-queue work before waiting for registered host
            // results. A notification is transferred directly into a traced
            // Post frame, then drained on this invocation and instruction budget.
            if !*entry_drain_active
                && invocation_result.is_none()
                && !parked_activations
                    .iter()
                    .any(|activation| !activation.callback)
            {
                *invocation_result = Some(value.clone());
            }
            // A legacy queue can itself be suspended inside a callback. Do not
            // recursively enter it; retain the request until its Drain returns.
            let queue_is_draining = default_task_queue.as_ref().is_some_and(|queue| {
                frames
                    .iter()
                    .chain(
                        parked_activations
                            .iter()
                            .flat_map(|activation| &activation.frames),
                    )
                    .any(|frame| {
                        frame.function.owner.as_ref() == Some(&queue.ty())
                            && task_queue::member(&frame.function) == "Drain"
                    })
            });
            if *drain_required && !queue_is_draining {
                *drain_required = false;
                if let Some(queue) = &default_task_queue {
                    let drain = task_queue::method(module, &queue.ty(), "Drain", &[])?;
                    if frames.len() >= limits.frames {
                        return Err(Fault::coded(
                            crate::FaultCode::StackOverflow,
                            "frame limit exceeded",
                        ));
                    }
                    frames.push(Frame::with_slots(
                        drain.clone(),
                        vec![queue.clone()],
                        frame_slots,
                    )?);
                    continue;
                }
            }
            let completion = scheduler.completion_state(heap, options)?;
            if scheduler.install_submission(|callback| {
                if frames.len() >= limits.frames {
                    return Err(Fault::coded(
                        crate::FaultCode::StackOverflow,
                        "frame limit exceeded",
                    ));
                }
                frames.push(runtime_submission_frame(module, callback)?);
                Ok(())
            })? {
                // The callback may complete a managed Promise and post its
                // state-machine continuation through the transitional adapter.
                *drain_required = true;
                continue;
            }
            let (native_running, revision) = invocation.work.activity();
            if completion == crate::scheduler::CompletionState::Pending
                || (work_control.is_none()
                    && native_running
                    && completion == crate::scheduler::CompletionState::Idle)
            {
                let mut roots = execution_roots(
                    frames,
                    parked_activations,
                    async_operations,
                    scheduler,
                    default_task_queue.as_ref(),
                    invocation_result.as_ref(),
                );
                crate::gc::trace(&value, &mut roots);
                heap.publish(roots)?;
                *completion_boundary = Some(value);
                return Ok(InstructionProgress::Waiting);
            }
            if completion == crate::scheduler::CompletionState::Ready {
                scheduler.install_ready(|destination, callback| {
                    let queue = destination
                        .or(default_task_queue.as_ref())
                        .ok_or_else(|| Fault::new("Missing default TaskQueue adapter"))?;
                    if frames.len() >= limits.frames {
                        return Err(Fault::coded(
                            crate::FaultCode::StackOverflow,
                            "frame limit exceeded",
                        ));
                    }
                    frames.push(completion_notification_frame(
                        module,
                        queue.clone(),
                        callback.clone(),
                    )?);
                    Ok(())
                })?;
                *drain_required = true;
                continue;
            }
            // A job can finish after the first revision read. Observe its final
            // callback posts before deciding that invocation draining is complete.
            if work_control.is_none() && revision != *work_revision {
                *completion_boundary = Some(value);
                continue;
            }
            if *entry_drain_active
                && parked_activations.len() == 1
                && parked_activations[0]
                    .frames
                    .last()
                    .is_some_and(|frame| frame.entry_drain_wait)
            {
                *frames = parked_activations.pop().unwrap().resume();
                *active_callback = Some(false);
            }
            if !parked_activations.is_empty() {
                heap.publish(execution_roots(
                    frames,
                    parked_activations,
                    async_operations,
                    scheduler,
                    default_task_queue.as_ref(),
                    invocation_result.as_ref(),
                ))?;
                *completion_boundary = Some(value);
                return Ok(InstructionProgress::Waiting);
            }
            if *entry_drain_active && frames.last().is_some_and(|frame| frame.entry_drain_wait) {
                *entry_drain_active = false;
                let startup = frames.last_mut().unwrap();
                startup.entry_drain_wait = false;
                if !startup.entry_drain_no_result {
                    startup.stack.push(Value::Void);
                }
                startup.entry_drain_no_result = false;
                *owner = std::sync::Weak::new();
                *drain_required = true;
                continue;
            }
            let value = invocation_result.take().unwrap_or(value);
            let mut roots = vec![];
            crate::gc::trace(&value, &mut roots);
            heap.publish(roots)?;
            *owner = std::sync::Weak::new();
            return Ok(InstructionProgress::Completed(value));
        }
        if (executed >= quantum && !task_atomic::active(module, frames)) || budget.remaining() == 0
        {
            break;
        }
        #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
        if let Some(active) = &mut attribution {
            let frame = frames.last_mut().expect("active managed frame");
            active.instruction(&mut frame.warm_row, &frame.function);
        }
        executed += 1;
        budget.charge()?;
        if let (Some(debugger), Some(frame)) = (&options.debugger, frames.last()) {
            let before_host_call = matches!(frame.function.body.get(frame.pc), Some(Op::Call(target))
                if resolve(module, target).is_ok_and(|f| f.pinvoke.is_some() || f.is_internal_call()));
            debugger.checkpoint(
                (&frame.function.name, frame.pc, frames.len()),
                source_point(&frame.function, frame.pc),
                options.cancellation.as_ref(),
                before_host_call,
                || debug_snapshot(module, frames, heap, memory, output, false),
            )?;
        }

        if *arrays_used || heap.arrays_used() {
            let check = |frames: &[Frame],
                         parked_activations: &[ParkedActivation],
                         heap: &crate::shared_heap::Access<'_>|
             -> Result<(), Fault> {
                let usage = frame_array_usage(
                    frames,
                    parked_activations,
                    invocation_result.as_ref(),
                    &invocation.limits,
                )?;
                heap.check_arrays(usage, &invocation.limits)
            };
            if check(frames, parked_activations, heap).is_err() {
                let roots = execution_roots(
                    frames,
                    parked_activations,
                    async_operations,
                    scheduler,
                    default_task_queue.as_ref(),
                    invocation_result.as_ref(),
                );
                heap.collect(roots, crate::CollectionReason::AllocationPressure)?;
                reap_async(heap, parked_activations, async_operations);
                check(frames, parked_activations, heap).map_err(|mut error| {
                    if let Some(frame) = frames.last() {
                        error.function = Some(frame.function.name.clone());
                        error.instruction = Some(frame.trace_pc);
                    }
                    error
                })?;
            }
        }
        let frame = frames
            .last_mut()
            .ok_or_else(|| Fault::new("missing frame"))?;
        let function = frame.function.clone();
        let pc = frame.pc;
        frame.trace_pc = pc;
        if let Some(control) = work_control {
            control.check()?;
        }
        options.check_cancellation(&function.name, pc)?;
        let op = function.body.get(pc).ok_or_else(|| Fault {
            code: crate::FaultCode::InvalidProgram,
            message: "function fell through without ret".into(),
            function: Some(function.name.clone()),
            instruction: Some(pc),
            stack_trace: None,
        })?;
        // Do not consume operands or advance the triggering instruction until the
        // initializer returns. Its frame participates in ordinary budgets and GC roots.
        if has_initializers {
            let entry_owner = if pc == 0 {
                crate::type_initialization::entry_owner(module, &function).cloned()
            } else {
                None
            };
            let field_owner = match op {
                Op::StaticField { owner, .. } | Op::SetStaticField { owner, .. } => {
                    Some(owner.clone())
                }
                _ => None,
            };
            // Native/PInvoke bodies do not push an interpreter frame, but their strict
            // declaring type still has to initialize before the call executes.
            let call_owner = match op {
                Op::Call(target) => {
                    let callee = call_targets.resolve(module, target)?;
                    crate::type_initialization::entry_owner(module, &callee).cloned()
                }
                Op::Construct(target) => {
                    let callee = call_targets.construction_owner_target(module, target)?;
                    crate::type_initialization::entry_owner(module, &callee).cloned()
                }
                Op::CallVirtual(target) => {
                    let callee = resolve(module, target)?;
                    crate::type_initialization::entry_owner(module, &callee).cloned()
                }
                _ => None,
            };
            for owner in entry_owner.into_iter().chain(field_owner).chain(call_owner) {
                if let Some(initializer) = crate::type_initialization::initializer(module, &owner)?
                {
                    let begin = invocation.statics.lock().unwrap().begin_initialization(
                        module,
                        &owner,
                        dispatch_identity,
                        heap,
                        &limits,
                    )?;
                    match begin {
                        crate::type_initialization::Begin::Run => {
                            let mut initializer =
                                Frame::with_slots(initializer, vec![], frame_slots)?;
                            initializer.initializing_type = Some(owner);
                            frames.push(initializer);
                            continue 'execution;
                        }
                        crate::type_initialization::Begin::Wait => {
                            heap.publish(execution_roots(
                                frames,
                                parked_activations,
                                async_operations,
                                scheduler,
                                default_task_queue.as_ref(),
                                invocation_result.as_ref(),
                            ))?;
                            return Ok(InstructionProgress::Waiting);
                        }
                        crate::type_initialization::Begin::Ready
                        | crate::type_initialization::Begin::Recursive => {}
                    }
                }
            }
        }
        let access_alignment = match pc.checked_sub(1).and_then(|i| function.body.get(i)) {
            Some(Op::Unaligned(alignment)) => Some(*alignment as usize),
            _ => None,
        };
        frame.pc += 1;
        // Collect only between instructions, before allocation operands leave roots.
        if (matches!(
            op,
            Op::BoxValue(_)
                | Op::HeapNew
                | Op::NewValueArray(_)
                | Op::NewArray(_)
                | Op::AllocateArray(_)
                | Op::ReserveArray(_)
        ) || (matches!(op, Op::CastClass(target) | Op::UnboxAny(target) | Op::IsInstance(target) if *target != Type::String)
            && matches!(frame.stack.last(), Some(Value::String(_))))
            || matches!(op, Op::New(ty) if module.is_reference_type(ty))
            || matches!(op, Op::Construct(target) if target.owner.as_ref().is_some_and(|ty| module.is_reference_type(ty))))
            && heap.len() >= *collection_threshold
        {
            let roots = execution_roots(
                frames,
                parked_activations,
                async_operations,
                scheduler,
                default_task_queue.as_ref(),
                invocation_result.as_ref(),
            );
            heap.collect(roots, crate::CollectionReason::AllocationPressure)?;
            reap_async(heap, parked_activations, async_operations);
            *collection_threshold = heap
                .len()
                .saturating_mul(2)
                .max(64)
                .min(limits.heap_objects);
        }

        let executing_assembly = if matches!(op, Op::Call(target) if target.name == "neoCLR.Runtime.ExecutingAssembly")
        {
            crate::assembly_info::executing_assembly(
                module,
                frames.iter().rev().map(|frame| frame.function.as_ref()),
            )
        } else {
            None
        };

        let requested_queue = match op {
            Op::Call(target) if target.name == "neoCLR.Runtime.CurrentTaskQueue" => {
                Some(Type::from_name("System.Concurrency.Tasks.TaskQueue"))
            }
            Op::Call(target) if target.name == "neoCLR.Runtime.GetCurrentTaskQueue" => {
                target.generic_arguments.first().cloned()
            }
            _ => None,
        };
        let current_task_queue = if let Some(owner) = requested_queue {
            task_queue::validate(module, &owner)?;
            frames
                .iter()
                .rev()
                .find_map(|frame| {
                    if !frame.function.instance
                        || frame.function.owner.as_ref() != Some(&owner)
                        || !matches!(task_queue::member(&frame.function), "Run" | "Drain")
                    {
                        return None;
                    }
                    frame.args.first().map(|slot| slot.borrow().get())
                })
                .transpose()?
        } else {
            None
        };

        // Host Result propagates terminal faults; there is no guest exception machinery.
        let mut host_call = None;
        let mut suspension = false;
        #[cfg(feature = "experimental-entry-tier")]
        let native_body = {
            #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
            if frames.last().unwrap().native_body.is_none() {
                crate::identity_audit::site(
                    frames
                        .iter()
                        .rev()
                        .nth(1)
                        .map(|p| (&*p.function, p.trace_pc)),
                );
            }
            let frame = frames.last_mut().unwrap();
            if frame.native_body.is_none() {
                frame.native_body = Some(crate::entry_tier::prepare(module, &function)?);
            }
            frame.native_body.as_ref().unwrap().clone()
        };
        #[cfg(feature = "experimental-entry-tier")]
        if let Some((body, block)) = native_body
            .as_ref()
            .and_then(|b| b.scalar_block(pc).map(|block| (b, block)))
        {
            let frame = frames.last_mut().unwrap();
            let extra = block.end - pc - 1;
            if options.debugger.is_none()
                && options.cancellation.is_none()
                && work_control.is_none()
                && extra <= quantum.saturating_sub(executed)
                && block.peak_growth <= limits.stack.saturating_sub(frame.stack.len())
            {
                #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
                let _scope = crate::framework_facts::allocation_scope(2);
                if let (Some(a), Some(b)) = (
                    scalar_operand(frame, module, block.left, block.field),
                    scalar_operand(frame, module, block.right, None),
                ) {
                    if budget.reserve_instructions(extra) {
                        let value = body.scalar_result(pc, a, b);
                        if matches!(block.left, crate::entry_tier::ScalarInput::Stack) {
                            frame.stack.pop();
                        }
                        frame.trace_pc = block.end - 1;
                        frame.pc = if block.branches {
                            value as usize
                        } else {
                            frame.stack.push(Value::Int32(value));
                            block.end
                        };
                        executed += extra;
                        #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
                        crate::framework_facts::scalar_progress(1, extra + 1, 0);
                        continue 'execution;
                    }
                }
            }
        }
        #[cfg(feature = "experimental-entry-tier")]
        let depth_before_step = frames.len();
        let mut execute = |operation: FrameService| -> Result<Option<Value>, Fault> {
            let frame_count = frames.len();
            let frame = frames
                .last_mut()
                .ok_or_else(|| Fault::new("missing frame"))?;
            #[cfg(feature = "experimental-entry-tier")]
            let descriptor = match operation {
                FrameService::Bound(call) => Some(call),
                _ => None,
            };
            #[cfg_attr(
                not(feature = "experimental-entry-tier"),
                allow(clippy::infallible_destructuring_match)
            )]
            let op = match operation {
                FrameService::Instruction(op) => op,
                #[cfg(feature = "experimental-entry-tier")]
                FrameService::Bound(call) => &call.instruction,
                #[cfg(feature = "experimental-entry-tier")]
                FrameService::PopCondition => {
                    return Ok(Some(Value::Boolean(branch_condition(frame)?)));
                }
            };
            match op {
                Op::Unaligned(_) => (),
                Op::Int(n) => frame.stack.push(Value::Int32(*n)),
                Op::Float32 { bits } => frame
                    .stack
                    .push(Value::Double(f32::from_bits(*bits) as f64)),
                Op::Float64 { bits } => frame.stack.push(Value::Double(f64::from_bits(*bits))),
                Op::CheckFinite => {
                    let value = frame.pop()?;
                    match value {
                        Value::Double(n) if n.is_finite() => frame.stack.push(value),
                        Value::Double(_) => {
                            return Err(Fault::new("non-finite floating-point value"));
                        }
                        _ => return Err(Fault::new("ckfinite requires floating-point value")),
                    }
                }
                Op::ConvertFloat32 | Op::ConvertFloat64 | Op::ConvertFloatUnsigned => {
                    let value = frame.pop()?;
                    frame.stack.push(crate::floating::convert(op, value)?);
                }
                Op::Int64(n) => frame.stack.push(Value::Int64(*n)),
                Op::Bool(b) => frame.stack.push(Value::Boolean(*b)),
                Op::String(s) => frame.stack.push(Value::String(s.clone().into())),
                Op::Void => frame.stack.push(Value::Void),
                Op::Receiver {
                    argument,
                    index,
                    readonly_value,
                } => {
                    let slot = if *argument {
                        &frame.args[*index]
                    } else {
                        &frame.locals[*index]
                    };
                    frame
                        .stack
                        .push(crate::slots::Slot::receiver(slot, *readonly_value)?);
                }
                Op::LocalAddress(i) => {
                    frame
                        .stack
                        .push(Value::SlotReference(crate::SlotReference::new(
                            &frame.locals[*i],
                        )))
                }
                Op::ArgumentAddress(i) => {
                    frame
                        .stack
                        .push(Value::SlotReference(crate::SlotReference::new(
                            &frame.args[*i],
                        )))
                }
                Op::Arg(i) => frame.stack.push(frame.args[*i].borrow().get()?.on_stack()),
                Op::StoreArg(i) => {
                    if *i == 0 && frame.construction_receiver.is_some() {
                        return Err(Fault::new("cannot replace a constructor receiver"));
                    }
                    let value = frame.pop()?;
                    assigned_reference(&value)?;
                    let ty = frame.args[*i].borrow().inspect_type().clone();
                    frame.args[*i]
                        .borrow_mut()
                        .set(value.for_storage_in(module, &ty)?)?;
                }
                Op::Load(i) => frame
                    .stack
                    .push(frame.locals[*i].borrow().get()?.on_stack()),
                Op::ResetLocal(i) => crate::slots::Slot::reset(&frame.locals[*i])?,
                Op::Store(i) => {
                    let value = frame.pop()?;
                    assigned_reference(&value)?;
                    frame.locals[*i]
                        .borrow_mut()
                        .set(value.for_storage_in(module, &function.locals[*i])?)?;
                }
                Op::Dup => {
                    let value = frame
                        .stack
                        .last()
                        .ok_or_else(|| Fault::new("evaluation stack underflow"))?
                        .clone();
                    frame.stack.push(value);
                }
                Op::Pop => {
                    frame.pop()?;
                }
                Op::BitNot | Op::Negate => {
                    let value = frame.pop()?;
                    frame.stack.push(crate::numeric::unary(op, value)?);
                }
                Op::ShiftLeft | Op::ShiftRight | Op::ShiftRightUnsigned => {
                    let count = frame.pop()?;
                    let value = frame.pop()?;
                    frame.stack.push(crate::numeric::shift(op, value, count)?);
                }
                Op::BitAnd
                | Op::BitOr
                | Op::BitXor
                | Op::Remainder
                | Op::RemainderUnsigned
                | Op::Add
                | Op::Sub
                | Op::Mul
                | Op::AddChecked
                | Op::SubChecked
                | Op::MulChecked
                | Op::AddCheckedUnsigned
                | Op::SubCheckedUnsigned
                | Op::MulCheckedUnsigned
                | Op::Divide
                | Op::DivideUnsigned
                | Op::Less
                | Op::LessUnsigned
                | Op::Greater
                | Op::GreaterUnsigned => {
                    let right = frame.pop()?;
                    let left = frame.pop()?;
                    frame.stack.push(crate::numeric::binary(op, left, right)?);
                }
                Op::CheckedInt8
                | Op::CheckedUInt8
                | Op::CheckedInt16
                | Op::CheckedUInt16
                | Op::CheckedInt32
                | Op::CheckedUInt32
                | Op::CheckedInt64
                | Op::CheckedUInt64
                | Op::CheckedNativeInt
                | Op::CheckedNativeUInt
                | Op::CheckedInt8Unsigned
                | Op::CheckedUInt8Unsigned
                | Op::CheckedInt16Unsigned
                | Op::CheckedUInt16Unsigned
                | Op::CheckedInt32Unsigned
                | Op::CheckedUInt32Unsigned
                | Op::CheckedInt64Unsigned
                | Op::CheckedUInt64Unsigned
                | Op::CheckedNativeIntUnsigned
                | Op::CheckedNativeUIntUnsigned => {
                    let value = frame.pop()?;
                    frame.stack.push(crate::checked::convert(op, value)?);
                }
                Op::ConvertNativeInt
                | Op::ConvertNativeUInt
                | Op::ConvertInt32
                | Op::ConvertInt8
                | Op::ConvertUInt8
                | Op::ConvertInt16
                | Op::ConvertUInt16
                | Op::ConvertUInt32
                | Op::ConvertInt64
                | Op::ConvertUInt64 => {
                    let value = frame.pop()?;
                    let value = match value {
                        Value::Object { ref ty, ref fields }
                            if matches!(op, Op::ConvertInt32)
                                && module
                                    .type_definition(ty)
                                    .is_some_and(|definition| definition.enum_info.is_some()) =>
                        {
                            fields[0].clone()
                        }
                        other => other,
                    };
                    frame.stack.push(crate::numeric::convert(op, value)?);
                }
                Op::PointerFromInt(ty) => {
                    let address = match frame.pop()? {
                        Value::IntPtr(n) => n as usize,
                        Value::UIntPtr(n) => n,
                        _ => return Err(Fault::new("ptr.fromint requires native integer")),
                    };
                    frame.stack.push(Value::Pointer(
                        memory.pointer_at_address(address, ty.clone()),
                    ));
                }
                Op::Equal => {
                    let right = frame.pop()?;
                    let left = frame.pop()?;
                    expect(&right, &left.ty())?;
                    frame.stack.push(Value::Boolean(left == right));
                }
                Op::Branch(i) => frame.pc = *i,
                Op::BranchTrue(i) | Op::BranchFalse(i) => {
                    let condition = branch_condition(frame)?;
                    if condition == matches!(op, Op::BranchTrue(_)) {
                        frame.pc = *i;
                    }
                }
                Op::BranchEqual(i)
                | Op::BranchNotEqual(i)
                | Op::BranchGreater(i)
                | Op::BranchGreaterUnsigned(i)
                | Op::BranchLess(i)
                | Op::BranchLessUnsigned(i)
                | Op::BranchGreaterEqual(i)
                | Op::BranchGreaterEqualUnsigned(i)
                | Op::BranchLessEqual(i)
                | Op::BranchLessEqualUnsigned(i) => {
                    let right = frame.pop()?;
                    let left = frame.pop()?;
                    if crate::numeric::branch_condition(op, left, right)? {
                        frame.pc = *i;
                    }
                }
                Op::Switch(targets) => {
                    let Value::Int32(index) = frame.pop()? else {
                        return Err(Fault::new("switch requires Int32"));
                    };
                    if let Some(target) = targets.get(index as u32 as usize) {
                        frame.pc = *target;
                    }
                }
                Op::BorrowInterface(interface) => {
                    let view = match frame.pop()? {
                        Value::SlotInterface {
                            interface: source,
                            receiver,
                        } => {
                            crate::interfaces::ensure_implementation(module, &source, interface)?;
                            receiver.assigned()?;
                            Value::SlotInterface {
                                interface: interface.clone(),
                                receiver,
                            }
                        }
                        Value::InterfaceRef {
                            interface: source,
                            receiver,
                        } => {
                            crate::interfaces::ensure_implementation(module, &source, interface)?;
                            Value::InterfaceRef {
                                interface: interface.clone(),
                                receiver,
                            }
                        }
                        Value::SlotReference(receiver) => {
                            receiver.assigned()?;
                            crate::interfaces::ensure_implementation(
                                module,
                                receiver.target(),
                                interface,
                            )?;
                            Value::SlotInterface {
                                interface: interface.clone(),
                                receiver,
                            }
                        }
                        Value::Pointer(receiver) => {
                            crate::interfaces::ensure_implementation(
                                module,
                                &receiver.target,
                                interface,
                            )?;
                            crate::memory::layout(module, &receiver.target)?;
                            Value::InterfaceRef {
                                interface: interface.clone(),
                                receiver,
                            }
                        }
                        _ => {
                            return Err(Fault::new(
                                "interface.borrow requires a typed pointer or managed slot reference",
                            ));
                        }
                    };
                    frame.stack.push(view);
                }
                Op::Call(target) | Op::CallVirtual(target)
                    if target.instance
                        && match &target.owner {
                            Some(Type::Function(_)) => true,
                            Some(_) => false,
                            None => crate::function_objects::is_contract(
                                module,
                                &resolve(module, target)?,
                            ),
                        } =>
                {
                    let signature = resolve(module, target)?;
                    crate::access::check_call(module, Some(&function), &signature)?;
                    let ty = signature.owner.as_ref().unwrap();
                    let mut args = frame.args(module, &signature.argument_types()[1..])?;
                    let binding = match frame.pop()? {
                        Value::Function(binding) => binding,
                        Value::NullObjectReference(actual) if &actual == ty => {
                            return Err(Fault::coded(
                                crate::FaultCode::NullReference,
                                "Function member requires a non-null object",
                            ));
                        }
                        _ => return Err(Fault::new("member requires a Function object")),
                    };
                    if &binding.ty != ty {
                        return Err(Fault::new("Function shape mismatch"));
                    }
                    if let Some(value) = crate::function_objects::object_dispatch(
                        module,
                        &binding,
                        signature.name.strip_prefix("$Function.").unwrap(),
                        &args,
                    )? {
                        frame.stack.push(value);
                        return Ok(None);
                    }
                    if signature.name == "$Function.Invoke" {
                        if let Some(call) = &binding.native {
                            if task_atomic::active(module, frames) {
                                return Err(Fault::new(
                                    "Task mutation cannot invoke a native Function",
                                ));
                            }
                            host_call = Some(HostCall::indirect(
                                call.clone(),
                                args,
                                executing_assembly.clone(),
                                function.name.clone(),
                                pc,
                            ));
                            return Ok(None);
                        }
                    }
                    let callee = resolve(module, binding.managed_target()?)?;
                    if signature.name == "$Function.get_Function" {
                        let value =
                            crate::reflection::bound_function(module, &binding, &callee, &limits)?;
                        let value = crate::reflection::materialize(module, heap, &limits, value)?;
                        frame.stack.push(value);
                        return Ok(None);
                    }
                    crate::function_objects::compatible(&signature, &callee)?;
                    if let Some(receiver) = binding.receiver {
                        receiver.ensure_heap_references()?;
                        args.insert(0, *receiver);
                    }
                    if frames.len() >= limits.frames {
                        return Err(Fault::coded(
                            crate::FaultCode::StackOverflow,
                            "frame limit exceeded",
                        ));
                    }
                    let queue_callback = task_atomic::queue_pump(module, &function);
                    if task_atomic::active(module, frames) && !queue_callback {
                        return Err(Fault::new("Task mutation cannot invoke a user callback"));
                    }
                    let mut callback = Frame::with_slots(callee, args, frame_slots)?;
                    callback.queue_callback = queue_callback;
                    frames.push(callback);
                }
                Op::CallSelf {
                    self_type,
                    target,
                    borrowed,
                } => {
                    let mut callee = crate::self_types::implementation(module, self_type, target)?;
                    let args = if *borrowed {
                        let signature = crate::self_types::signature(
                            module, &function, self_type, target, true,
                        )?;
                        let mut args = frame.args(module, &signature.argument_types())?;
                        if !callee.receiver_byref {
                            let Value::SlotReference(receiver) = &args[0] else {
                                return Err(Fault::new(
                                    "borrowed callself requires a managed receiver slot",
                                ));
                            };
                            let mut value = receiver.read()?;
                            if module.is_reference_type(self_type) {
                                let Value::ObjectReference(object) = &mut value else {
                                    return Err(Fault::coded(
                                        crate::FaultCode::NullReference,
                                        "null Self receiver",
                                    ));
                                };
                                if callee.is_virtual {
                                    callee = crate::inheritance::dispatch(
                                        module,
                                        &object.concrete_type(),
                                        &callee,
                                    )?;
                                }
                                object.view = callee.owner.clone();
                            }
                            args[0] =
                                value.for_storage_in(module, callee.owner.as_ref().unwrap())?;
                        }
                        args
                    } else {
                        frame.args(module, &callee.argument_types())?
                    };
                    if frames.len() >= limits.frames {
                        return Err(Fault::coded(
                            crate::FaultCode::StackOverflow,
                            "frame limit exceeded",
                        ));
                    }
                    frames.push(Frame::with_slots(callee, args, frame_slots)?);
                }
                Op::CallVirtual(target) => {
                    let contract = resolve(module, target)?;
                    crate::access::check_call(module, Some(&function), &contract)?;
                    let mut args = frame.args(module, &contract.argument_types()[1..])?;
                    if !crate::interfaces::is_contract(module, &contract) {
                        // Intrinsic strings have managed storage but do not use the
                        // ObjectReference representation of ordinary classes.
                        if contract.instance
                            && !contract.receiver_byref
                            && contract.owner.as_ref() == Some(&Type::String)
                        {
                            let receiver = frame.pop()?.for_storage_in(module, &Type::String)?;
                            if !matches!(receiver, Value::String(_)) {
                                return Err(Fault::coded(
                                    crate::FaultCode::NullReference,
                                    "null string receiver",
                                ));
                            }
                            let callee = if contract.is_virtual {
                                crate::inheritance::dispatch(module, &Type::String, &contract)?
                            } else {
                                contract
                            };
                            args.insert(0, receiver);
                            if frames.len() >= limits.frames {
                                return Err(Fault::coded(
                                    crate::FaultCode::StackOverflow,
                                    "frame limit exceeded",
                                ));
                            }
                            frames.push(Frame::with_slots(callee, args, frame_slots)?);
                            return Ok(None);
                        }
                        if contract.instance
                            && !contract.receiver_byref
                            && contract
                                .owner
                                .as_ref()
                                .is_some_and(|owner| module.is_reference_type(owner))
                        {
                            let receiver = frame
                                .pop()?
                                .for_storage_in(module, contract.owner.as_ref().unwrap())?;
                            if let Value::Function(binding) = &receiver {
                                if contract.owner.as_ref()
                                    != Some(&Type::from_name("System.Object"))
                                {
                                    return Err(Fault::new(
                                        "Function Object dispatch requires Object contract",
                                    ));
                                }
                                if contract.is_virtual {
                                    if let Some(value) = crate::function_objects::object_dispatch(
                                        module,
                                        binding,
                                        contract.name.rsplit('.').next().unwrap(),
                                        &args,
                                    )? {
                                        frame.stack.push(value);
                                        return Ok(None);
                                    }
                                }
                                args.insert(0, receiver);
                                if frames.len() >= limits.frames {
                                    return Err(Fault::coded(
                                        crate::FaultCode::StackOverflow,
                                        "frame limit exceeded",
                                    ));
                                }
                                frames.push(Frame::with_slots(contract, args, frame_slots)?);
                                return Ok(None);
                            }
                            let Value::ObjectReference(mut object) = receiver else {
                                return Err(Fault::coded(
                                    crate::FaultCode::NullReference,
                                    "null class receiver",
                                ));
                            };
                            object.reference.assigned()?;
                            if let Some(value) = crate::intrinsic_objects::dispatch(
                                module, &object, &contract, &args,
                            )? {
                                frame.stack.push(value);
                                return Ok(None);
                            }
                            let contract = if contract.is_virtual {
                                crate::inheritance::dispatch(
                                    module,
                                    &object.concrete_type(),
                                    &contract,
                                )?
                            } else {
                                contract
                            };
                            if contract.owner.as_ref() == Some(&Type::String) {
                                args.insert(0, object.reference.read()?);
                            } else if contract.receiver_byref {
                                let mut receiver = object.reference;
                                if contract.receiver_readonly {
                                    receiver.restrict_readonly();
                                }
                                args.insert(0, Value::SlotReference(receiver));
                            } else {
                                object.view = contract.owner.clone();
                                args.insert(0, Value::ObjectReference(object));
                            }
                            if frames.len() >= limits.frames {
                                return Err(Fault::coded(
                                    crate::FaultCode::StackOverflow,
                                    "frame limit exceeded",
                                ));
                            }
                            frames.push(Frame::with_slots(contract, args, frame_slots)?);
                            return Ok(None);
                        }
                        let Value::SlotReference(reference) = frame.pop()? else {
                            return Err(Fault::new("class callvirt requires a managed reference"));
                        };
                        if contract.owner.as_ref() != Some(reference.target()) {
                            return Err(Fault::new("class virtual receiver type mismatch"));
                        }
                        let callee = crate::inheritance::dispatch(
                            module,
                            &reference.stored_type()?,
                            &contract,
                        )?;
                        let receiver =
                            reference.dispatch_view(module, callee.owner.as_ref().unwrap())?;
                        args.insert(0, Value::SlotReference(receiver));
                        if frames.len() >= limits.frames {
                            return Err(Fault::coded(
                                crate::FaultCode::StackOverflow,
                                "frame limit exceeded",
                            ));
                        }
                        frames.push(Frame::with_slots(callee, args, frame_slots)?);
                        return Ok(None);
                    }

                    if matches!(frame.stack.last(), Some(Value::NullObjectReference(_))) {
                        return Err(Fault::coded(
                            crate::FaultCode::NullReference,
                            "null interface receiver",
                        ));
                    }
                    if let Some(Value::ObjectReference(_)) = frame.stack.last() {
                        let Value::ObjectReference(mut object) = frame.pop()? else {
                            unreachable!()
                        };
                        let interface = contract.owner.as_ref().unwrap();
                        if contract.receiver_byref {
                            return Err(Fault::new("interface receiver type or mode mismatch"));
                        }
                        if crate::compositions::is_compound(object.target()) {
                            if !module.reference_assignable(object.target(), interface) {
                                return Err(Fault::new(
                                    "compound receiver requires narrowing before interface dispatch",
                                ));
                            }
                        } else {
                            crate::interfaces::ensure_reference_implementation(
                                module,
                                object.target(),
                                interface,
                            )?;
                        }
                        object.reference.assigned()?;
                        let callee = crate::interfaces::implementation(
                            module,
                            &object.concrete_type(),
                            interface,
                            &contract,
                        )?;
                        // Variant contracts can consume a narrower reference than the
                        // implementation. Give each argument slot its implementation type;
                        // otherwise starg or an address of that slot would retain the view's type.
                        if callee.instance && callee.parameters != contract.parameters {
                            args = args
                                .into_iter()
                                .zip(&callee.parameters)
                                .map(|(value, ty)| {
                                    variant_reference_view(value, module, ty, heap, &limits)
                                })
                                .collect::<Result<Vec<_>, _>>()?;
                        }
                        if callee.receiver_byref {
                            if module.is_reference_type(object.reference.target()) {
                                return Err(Fault::new("boxed dispatch requires a value payload"));
                            }
                            let mut receiver = object.reference;
                            if callee.receiver_readonly {
                                receiver.restrict_readonly();
                            }
                            args.insert(0, Value::SlotReference(receiver));
                        } else if callee.owner == Some(Type::String)
                            && object.concrete_type() == Type::String
                        {
                            // Interface views wrap intrinsic text, while String IL takes
                            // the immutable text reference itself as its receiver.
                            args.insert(0, object.reference.read()?);
                        } else {
                            object.view = if callee.instance {
                                callee.owner.clone()
                            } else {
                                Some(object.concrete_type())
                            };
                            args.insert(0, Value::ObjectReference(object));
                        }
                        if frames.len() >= limits.frames {
                            return Err(Fault::coded(
                                crate::FaultCode::StackOverflow,
                                "frame limit exceeded",
                            ));
                        }
                        let return_view =
                            (callee.returns != contract.returns).then(|| contract.returns.clone());
                        let mut called = Frame::with_slots(callee, args, frame_slots)?;
                        called.return_view = return_view;
                        frames.push(called);
                        return Ok(None);
                    }
                    let (interface, concrete, storage) = match frame.pop()? {
                        Value::SlotInterface {
                            interface,
                            receiver,
                        } => (interface, receiver.stored_type()?, Ok(receiver)),
                        Value::InterfaceRef {
                            interface,
                            receiver,
                        } => (interface, receiver.target.clone(), Err(receiver)),
                        _ => {
                            return Err(Fault::new("callvirt requires an interface view receiver"));
                        }
                    };
                    if contract.owner.as_ref() != Some(&interface) {
                        return Err(Fault::new("interface receiver type mismatch"));
                    }
                    let callee = crate::interfaces::implementation(
                        module, &concrete, &interface, &contract,
                    )?;
                    let receiver = match storage {
                        Ok(slot) => {
                            slot.assigned()?;
                            if crate::interfaces::is_contract(module, &callee) {
                                Value::SlotInterface {
                                    interface: callee.owner.clone().unwrap(),
                                    receiver: slot,
                                }
                            } else if callee.receiver_byref {
                                let owner = callee.owner.as_ref().unwrap();
                                let slot = if slot.target() != owner {
                                    slot.dispatch_view(module, owner)?
                                } else {
                                    slot
                                };
                                Value::SlotReference(slot)
                            } else {
                                slot.read()?
                            }
                        }
                        Err(pointer) => {
                            if callee.receiver_byref
                                || crate::interfaces::is_contract(module, &callee)
                            {
                                return Err(Fault::new(
                                    "byref interface receiver requires a managed slot view",
                                ));
                            }
                            memory.read(&pointer, &crate::memory::layout(module, &concrete)?)?
                        }
                    };
                    args.insert(0, receiver);
                    if frames.len() >= limits.frames {
                        return Err(Fault::coded(
                            crate::FaultCode::StackOverflow,
                            "frame limit exceeded",
                        ));
                    }
                    frames.push(Frame::with_slots(callee, args, frame_slots)?);
                }
                Op::ReferenceEqual => {
                    if frame
                        .stack
                        .iter()
                        .rev()
                        .take(2)
                        // String Object wrappers retain the text owner's identity,
                        // not the incidental allocation of the wrapper itself.
                        .any(|v| matches!(v, Value::Function(_) | Value::String(_))
                            || matches!(v, Value::ObjectReference(object) if object.concrete_type() == Type::String))
                    {
                        let right = frame.pop()?;
                        let left = frame.pop()?;
                        frame
                            .stack
                            .push(Value::Boolean(crate::object_identity::reference_equals(
                                &left, &right,
                            )?));
                        return Ok(None);
                    }
                    let mut reference = || -> Result<Option<crate::SlotReference>, Fault> {
                        let reference = match frame.pop()? {
                            Value::NullObjectReference(_) => return Ok(None),
                            Value::ObjectReference(object) => object.reference,
                            Value::SlotReference(reference)
                            | Value::SlotInterface {
                                receiver: reference,
                                ..
                            } => reference,
                            _ => return Err(Fault::new("ref.eq requires managed references")),
                        };
                        reference.assigned()?;
                        Ok(Some(reference))
                    };
                    let right = reference()?;
                    let left = reference()?;
                    frame.stack.push(Value::Boolean(match (left, right) {
                        (None, None) => true,
                        (Some(left), Some(right)) => left.same_location(&right),
                        _ => false,
                    }));
                }
                Op::ReferenceIsNull => {
                    let value = frame.pop()?;
                    frame.stack.push(Value::Boolean(matches!(
                        value,
                        Value::NullObjectReference(_)
                    )));
                }
                Op::UnboxAny(target) if !module.is_object_reference_type(target) => {
                    let value = frame.pop()?;
                    match value {
                        Value::NullObjectReference(_) => {
                            return Err(Fault::coded(
                                crate::FaultCode::NullReference,
                                "cannot unbox null",
                            ));
                        }
                        Value::ObjectReference(object) if object.concrete_type() == *target => {
                            frame.stack.push(object.reference.read()?.on_stack());
                        }
                        _ => {
                            return Err(Fault::coded(
                                crate::FaultCode::InvalidCast,
                                "unbox.any requires the exact boxed value type",
                            ));
                        }
                    }
                }
                Op::IsInstance(target) => {
                    let value = frame.pop()?;
                    if !module.is_object_reference_type(target) {
                        let result = match value {
                            Value::ObjectReference(mut object) => {
                                object.reference.assigned()?;
                                if object.concrete_type() == *target {
                                    object.view = Some(Type::from_name("System.Object"));
                                    Value::ObjectReference(object)
                                } else {
                                    Value::NullObjectReference(Type::from_name("System.Object"))
                                }
                            }
                            Value::NullObjectReference(_)
                            | Value::String(_)
                            | Value::Function(_) => {
                                Value::NullObjectReference(Type::from_name("System.Object"))
                            }
                            _ => return Err(Fault::new("isinst requires an object reference")),
                        };
                        frame.stack.push(result);
                        return Ok(None);
                    }
                    let concrete = match &value {
                        Value::ObjectReference(object) => {
                            object.reference.assigned()?;
                            object.concrete_type()
                        }
                        Value::String(_) => Type::String,
                        Value::Function(binding) => binding.ty.clone(),
                        Value::NullObjectReference(_) => {
                            frame.stack.push(Value::NullObjectReference(target.clone()));
                            return Ok(None);
                        }
                        _ => return Err(Fault::new("isinst requires an object reference")),
                    };
                    // Incompatible arrays fail this type test with null. The exact
                    // assignment rules still prevent mutable-array covariance.
                    let compatible = if crate::compositions::is_compound(target) {
                        crate::compositions::matches_object(module, &concrete, target)
                    } else {
                        concrete == *target
                            || *target == Type::Named("System.Object".into())
                            || module.reference_assignable(&concrete, target)
                            || (module.is_reference_type(target)
                                && crate::inheritance::require_base(module, &concrete, target)
                                    .is_ok())
                            || (crate::interfaces::interface_definition(module, target).is_ok()
                                && crate::interfaces::ensure_reference_implementation(
                                    module, &concrete, target,
                                )
                                .is_ok())
                    };
                    if compatible {
                        let result = match value {
                            Value::ObjectReference(object) if *target == Type::String => {
                                object.reference.read()?
                            }
                            Value::ObjectReference(mut object) => {
                                object.view = Some(target.clone());
                                Value::ObjectReference(object)
                            }
                            Value::Function(mut binding) => {
                                binding.view = (*target != binding.ty).then(|| target.clone());
                                Value::Function(binding)
                            }
                            value if *target == Type::String => value,
                            value => {
                                if heap.len() >= limits.heap_objects {
                                    return Err(Fault::coded(
                                        crate::FaultCode::HeapLimitExceeded,
                                        "heap object limit exceeded",
                                    ));
                                }
                                let index = heap.allocate(value)?;
                                Value::ObjectReference(crate::value::ObjectReference {
                                    reference: heap.address(index)?,
                                    view: Some(target.clone()),
                                })
                            }
                        };
                        frame.stack.push(result);
                    } else {
                        frame.stack.push(Value::NullObjectReference(target.clone()));
                    }
                }
                Op::CastClass(target) | Op::UnboxAny(target) => {
                    let source = frame.pop()?;
                    crate::arrays::check_cast(&source.ty(), target)?;
                    let value = match source {
                        Value::Function(mut binding) => {
                            if *target != binding.ty
                                && *target != Type::from_name("System.Object")
                                && !(crate::compositions::is_compound(target)
                                    && crate::compositions::matches_object(
                                        module,
                                        &binding.ty,
                                        target,
                                    ))
                            {
                                return Err(Fault::coded(
                                    crate::FaultCode::InvalidCast,
                                    "invalid Function reference cast",
                                ));
                            }
                            binding.view = (*target != binding.ty).then(|| target.clone());
                            Value::Function(binding)
                        }
                        Value::ObjectReference(mut object) => {
                            if !module.is_object_reference_type(target) {
                                return Err(Fault::new(
                                    "castclass requires an object-reference target",
                                ));
                            }
                            let concrete = &object.concrete_type();
                            crate::arrays::check_cast(concrete, target)?;
                            if crate::compositions::is_compound(target) {
                                if !crate::compositions::matches_object(module, concrete, target) {
                                    return Err(Fault::coded(
                                        crate::FaultCode::InvalidCast,
                                        "object does not satisfy compound reference",
                                    ));
                                }
                                object.view = Some(target.clone());
                            } else if crate::interfaces::interface_definition(module, target)
                                .is_ok()
                            {
                                crate::interfaces::ensure_reference_implementation(
                                    module, concrete, target,
                                )
                                .map_err(|fault| {
                                    Fault::coded(crate::FaultCode::InvalidCast, fault.message)
                                })?;
                                object.view = Some(target.clone());
                            } else if *target == Type::from_name("System.Object") {
                                object.view = Some(target.clone());
                            } else if concrete == target {
                                if target == &Type::String {
                                    frame.stack.push(object.reference.read()?);
                                    return Ok(None);
                                }
                                object.view =
                                    matches!(target, Type::ArrayRef(_)).then(|| target.clone());
                            } else if module.array_nominal(concrete).as_ref() == Some(target) {
                                // The selected nominal backing is a view of this same
                                // vector, with its exact element type and storage identity.
                                object.view = Some(target.clone());
                            } else if module.is_reference_type(target)
                                && crate::inheritance::require_base(module, concrete, target)
                                    .is_ok()
                            {
                                object.view = Some(target.clone());
                            } else {
                                return Err(Fault::coded(
                                    crate::FaultCode::InvalidCast,
                                    "invalid object reference cast",
                                ));
                            }
                            object.reference.assigned()?;
                            Value::ObjectReference(object)
                        }
                        value @ Value::String(_) if *target == Type::String => value,
                        value @ Value::String(_)
                            if crate::compositions::is_compound(target)
                                || crate::interfaces::interface_definition(module, target)
                                    .is_ok()
                                || (*target == Type::from_name("System.Object")
                                    && module.is_reference_type(target)) =>
                        {
                            if crate::compositions::is_compound(target) {
                                if !crate::compositions::matches_object(
                                    module,
                                    &Type::String,
                                    target,
                                ) {
                                    return Err(Fault::coded(
                                        crate::FaultCode::InvalidCast,
                                        "String does not satisfy compound reference",
                                    ));
                                }
                            } else if !(*target == Type::from_name("System.Object")
                                && module.is_reference_type(target))
                            {
                                crate::interfaces::ensure_reference_implementation(
                                    module,
                                    &Type::String,
                                    target,
                                )
                                .map_err(|fault| {
                                    Fault::coded(crate::FaultCode::InvalidCast, fault.message)
                                })?;
                            }
                            if heap.len() >= limits.heap_objects {
                                return Err(Fault::coded(
                                    crate::FaultCode::HeapLimitExceeded,
                                    "heap object limit exceeded",
                                ));
                            }
                            let index = heap.allocate(value)?;
                            Value::ObjectReference(crate::value::ObjectReference {
                                reference: heap.address(index)?,
                                view: Some(target.clone()),
                            })
                        }
                        Value::NullObjectReference(_)
                            if module.is_object_reference_type(target) =>
                        {
                            Value::NullObjectReference(target.clone())
                        }
                        Value::SlotReference(reference) => {
                            Value::SlotReference(reference.base_view(module, target)?)
                        }
                        _ => return Err(Fault::new("castclass requires a managed reference")),
                    };
                    frame.stack.push(value);
                }
                Op::ReferenceType => {
                    let reference = match frame.pop()? {
                        Value::SlotReference(reference)
                        | Value::SlotInterface {
                            receiver: reference,
                            ..
                        } => reference,
                        _ => return Err(Fault::new("ref.type requires a managed reference")),
                    };
                    reference.assigned()?;
                    frame.stack.push(Value::RuntimeTypeHandle(Box::new(
                        crate::type_identity::describe_loaded(module, &reference.stored_type()?)?,
                    )));
                }
                Op::LoadMetadataToken(index) => {
                    frame.stack.push(Value::RuntimeTypeHandle(Box::new(
                        crate::type_identity::retained_descriptor(module, *index)?.clone(),
                    )));
                }
                Op::LoadTypeToken(ty) => {
                    frame.stack.push(Value::RuntimeTypeHandle(Box::new(
                        crate::type_identity::describe_token(module, ty)?,
                    )));
                }
                Op::PackValue(ty) => {
                    let value = frame.pop()?.for_storage_in(module, ty)?.erase(ty)?;
                    frame.stack.push(value);
                }
                Op::IsValue(ty) | Op::UnpackValue(ty) => {
                    let Value::Erased(value) = frame.pop()? else {
                        return Err(Fault::new("expected System.Runtime.Value"));
                    };
                    if matches!(op, Op::IsValue(_)) {
                        frame.stack.push(Value::Boolean(value.ty() == *ty));
                    } else if value.ty() == *ty {
                        frame.stack.push(value.on_stack());
                    } else {
                        return Err(Fault::new(format!(
                            "erased value contains {:?}, requested {ty:?}",
                            value.ty()
                        )));
                    }
                }
                Op::Construct(target) => {
                    let callee = call_targets.constructor(module, target)?;
                    #[cfg(feature = "experimental-entry-tier")]
                    if let Some(call) = descriptor {
                        call.check_resolved(&callee, &function, pc)?;
                    }
                    crate::access::check_call(module, Some(&function), &callee)?;
                    let owner = callee
                        .owner
                        .clone()
                        .ok_or_else(|| Fault::new("missing constructor owner"))?;
                    check_type(&owner, module)?;
                    let args = frame.args(module, &callee.parameters)?;
                    if frames.len() >= limits.frames {
                        return Err(Fault::coded(
                            crate::FaultCode::StackOverflow,
                            "frame limit exceeded",
                        ));
                    }
                    let byref = callee.receiver_byref;
                    let definitions = if owner == Type::String {
                        std::borrow::Cow::Borrowed(&[][..])
                    } else {
                        field_layouts.get(module, &owner)?
                    };
                    let mut child = Frame::with_slots(callee, args, frame_slots)?;
                    if owner == Type::String {
                        // String construction replaces the private receiver slot. No mutable
                        // text or partially initialized object escapes to the caller.
                        child.constructing = true;
                        child.args.insert(
                            0,
                            crate::slots::Slot::cell(owner, Some(Value::String("".into()))),
                        );
                    } else if module.is_reference_type(&owner) {
                        if heap.len() >= limits.heap_objects {
                            return Err(Fault::coded(
                                crate::FaultCode::HeapLimitExceeded,
                                "heap object limit exceeded",
                            ));
                        }
                        let fields = definitions
                            .iter()
                            .map(|field| {
                                crate::initialization::object_field_value(module, &field.ty)
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        let identity = heap.allocate(Value::Object {
                            ty: owner.clone(),
                            fields,
                        })?;
                        let object = crate::value::ObjectReference {
                            reference: heap.address(identity)?,
                            view: None,
                        };
                        child.args.insert(
                            0,
                            crate::slots::Slot::cell(
                                owner,
                                Some(Value::ObjectReference(object.clone())),
                            ),
                        );
                        child.construction_object = Some(object);
                    } else if byref {
                        let storage = crate::slots::Slot::construction(
                            owner.clone(),
                            definitions
                                .iter()
                                .map(|f| Value::Uninitialized(f.ty.clone()))
                                .collect(),
                        );
                        let receiver =
                            crate::SlotReference::new(&storage).constructor_view(module, &owner)?;
                        child.args.insert(
                            0,
                            crate::slots::Slot::cell(
                                Type::ByRef(Box::new(owner)),
                                Some(Value::SlotReference(receiver.clone())),
                            ),
                        );
                        child.construction_receiver = Some(receiver);
                        child.construction_storage = Some(storage);
                    } else {
                        child.constructing = true;
                        child.args.insert(
                            0,
                            crate::slots::Slot::cell(
                                owner.clone(),
                                if definitions.is_empty() {
                                    Some(Value::Object {
                                        ty: owner,
                                        fields: vec![],
                                    })
                                } else {
                                    None
                                },
                            ),
                        );
                    }
                    frames.push(child);
                }
                Op::BindNativeFunction { function_type, abi } => {
                    let Value::Pointer(pointer) = frame.pop()? else {
                        return Err(Fault::new("native binding requires a function pointer"));
                    };
                    let libraries = invocation
                        .native_libraries
                        .lock()
                        .expect("native library lock poisoned");
                    let libraries = libraries.as_ref().ok_or_else(|| {
                        Fault::new(
                            "native Function binding requires trusted run_with_native execution",
                        )
                    })?;
                    let call = libraries.bind_pointer(module, function_type, abi, &pointer)?;
                    frame
                        .stack
                        .push(crate::function_objects::bind_native(function_type, call));
                }
                Op::BindFunction {
                    function_type,
                    target,
                } => {
                    let receiver = if target.instance {
                        Some(frame.pop()?)
                    } else {
                        None
                    };
                    let value = crate::function_objects::bind(
                        module,
                        &function,
                        function_type,
                        target,
                        receiver,
                    )?;
                    frame.stack.push(value);
                }
                Op::Call(target) => {
                    let callee = call_targets.resolve(module, target)?;
                    if crate::interfaces::is_contract(module, &callee)
                        && !crate::interfaces::is_helper(&callee)
                    {
                        return Err(Fault::new("interface declarations require callvirt"));
                    }
                    crate::access::check_call(module, Some(&function), &callee)?;
                    call_targets.validate(module, target, &callee)?;
                    #[cfg(feature = "experimental-entry-tier")]
                    if let Some(call) = descriptor {
                        call.check_resolved(&callee, &function, pc)?;
                    }
                    if callee.receiver_byref && callee.name.ends_with("..ctor") {
                        check_constructor_body(module, target, &callee)?;
                        let current = frame.construction_receiver.clone().ok_or_else(|| {
                            Fault::new("constructor call requires an active constructor receiver")
                        })?;
                        let owner = callee.owner.clone().unwrap();
                        let same = function.owner.as_ref() == Some(&owner);
                        let direct_base =
                            crate::inheritance::base(module, function.owner.as_ref().unwrap())?
                                .as_ref()
                                == Some(&owner);
                        if (!same && !direct_base)
                            || frame.constructor_chained
                            || current.constructor_completed(&owner)?
                        {
                            return Err(Fault::new(
                                "constructor must chain once to this type or its direct base",
                            ));
                        }
                        let args = frame.args(module, &callee.parameters)?;
                        let Value::SlotReference(supplied) = frame.pop()? else {
                            return Err(Fault::new("constructor chain requires its own receiver"));
                        };
                        if !current.same_location(&supplied) || supplied.is_readonly() {
                            return Err(Fault::new(
                                "constructor chain requires its own writable receiver",
                            ));
                        }
                        let receiver = current.constructor_view(module, &owner)?;
                        frame.constructor_chained = true;
                        if frames.len() >= limits.frames {
                            return Err(Fault::coded(
                                crate::FaultCode::StackOverflow,
                                "frame limit exceeded",
                            ));
                        }
                        if frames.iter().any(|f| {
                            f.construction_receiver
                                .as_ref()
                                .is_some_and(|r| r.same_location(&receiver))
                                && f.function.definition == callee.definition
                        }) {
                            return Err(Fault::new("cyclic constructor delegation"));
                        }
                        let mut child = Frame::with_slots(callee, args, frame_slots)?;
                        child.args.insert(
                            0,
                            crate::slots::Slot::cell(
                                Type::ByRef(Box::new(owner.clone())),
                                Some(Value::SlotReference(receiver.clone())),
                            ),
                        );
                        child.construction_receiver = Some(receiver);
                        frames.push(child);
                        return Ok(None);
                    }
                    // Intrinsic String keeps text storage; its fieldless Object base
                    // still executes with the ordinary Object receiver ABI.
                    let string_base_chain = callee.instance
                        && callee.name == "System.Object..ctor"
                        && crate::object_root::owns_slot(module, &callee)
                        && function.name == "System.String..ctor"
                        && function
                            .owner
                            .as_ref()
                            .and_then(|owner| module.type_definition(owner))
                            .is_some_and(|owner| {
                                crate::inheritance::has_intrinsic_string_root(module, owner)
                            });
                    if string_base_chain {
                        let receiver_index = frame
                            .stack
                            .len()
                            .checked_sub(callee.parameters.len() + 1)
                            .ok_or_else(|| Fault::new("missing String constructor receiver"))?;
                        let own = frame.args[0].borrow().get()?.clone();
                        if frame.constructor_chained
                            || !matches!((&own, &frame.stack[receiver_index]),
                            (Value::String(a), Value::String(b)) if a.same_owner(b))
                        {
                            return Err(Fault::new(
                                "String constructor must chain once using its own receiver",
                            ));
                        }
                        if heap.len() >= limits.heap_objects {
                            return Err(Fault::coded(
                                crate::FaultCode::HeapLimitExceeded,
                                "heap object limit exceeded",
                            ));
                        }
                        let index = heap.allocate(frame.stack[receiver_index].clone())?;
                        frame.stack[receiver_index] =
                            Value::ObjectReference(crate::value::ObjectReference {
                                reference: heap.address(index)?,
                                view: callee.owner.clone(),
                            });
                    }
                    let start = frame.prepare_args(module, &callee.argument_types())?;
                    if callee.instance
                        && callee.name.ends_with("..ctor")
                        && callee
                            .owner
                            .as_ref()
                            .is_some_and(|owner| module.is_reference_type(owner))
                    {
                        let mut args = frame.stack.split_off(start);
                        let own = frame
                            .args
                            .first()
                            .ok_or_else(|| Fault::new("missing constructor receiver"))?
                            .borrow()
                            .get()?
                            .clone();
                        if frame.constructor_chained
                            || (!string_base_chain
                                && !matches!((&own, args.first()),
                            (Value::ObjectReference(a), Some(Value::ObjectReference(b))) if a == b))
                        {
                            return Err(Fault::new(
                                "class constructor must chain once using its own receiver",
                            ));
                        }
                        frame.constructor_chained = true;
                        restrict_reference_arguments(&callee, &mut args)?;
                        if frames.iter().any(|f| {
                            f.function.definition == callee.definition
                                && f.args.first().is_some_and(|slot| {
                                    slot.borrow()
                                        .get()
                                        .is_ok_and(|value| Some(&value) == args.first())
                                })
                        }) {
                            return Err(Fault::new("cyclic constructor delegation"));
                        }
                        if frames.len() >= limits.frames {
                            return Err(Fault::coded(
                                crate::FaultCode::StackOverflow,
                                "frame limit exceeded",
                            ));
                        }
                        frames.push(Frame::with_slots(callee, args, frame_slots)?);
                        return Ok(None);
                    }
                    if let Err(error) =
                        restrict_reference_arguments(&callee, &mut frame.stack[start..])
                    {
                        frame.stack.truncate(start);
                        return Err(error);
                    }
                    if callee.pinvoke.is_some() {
                        let args = frame.stack.split_off(start);
                        host_call = Some(HostCall::new(
                            (*callee).clone(),
                            args,
                            executing_assembly.clone(),
                            function.name.clone(),
                            pc,
                        )?);
                        return Ok(None);
                    } else if callee.is_internal_call() {
                        let mut args = frame.stack.split_off(start);
                        let binding = crate::native::bind_in(module, &callee)?;
                        suspension = matches!(
                            binding,
                            crate::native::Binding::RuntimeAsyncStart
                                | crate::native::Binding::RuntimeAsyncStartManaged
                                | crate::native::Binding::RuntimeAsyncAwait
                                | crate::native::Binding::RuntimeAsyncAwaitUnit
                                | crate::native::Binding::RuntimeAsyncWaitCompletion
                                | crate::native::Binding::RuntimeAsyncYield
                                | crate::native::Binding::DrainEntryTasks
                        );
                        if HostCall::supports(&binding) {
                            host_call = Some(HostCall::new(
                                (*callee).clone(),
                                args,
                                executing_assembly.clone(),
                                function.name.clone(),
                                pc,
                            )?);
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::NativeAllocate) {
                            let [Value::UIntPtr(count)] = args.as_slice() else {
                                return Err(Fault::new("native allocation requires a byte count"));
                            };
                            let layout = crate::memory::layout(module, &Type::Byte)?;
                            let mut pointer = memory.allocate(
                                Type::Byte,
                                &layout,
                                *count,
                                limits.pointer_bytes,
                                limits.pointer_allocations,
                            )?;
                            pointer.target = Type::Void;
                            frames
                                .last_mut()
                                .unwrap()
                                .stack
                                .push(Value::Pointer(pointer));
                            return Ok(None);
                        }
                        if let crate::native::Binding::NativeCopy(to_native) = binding {
                            match (to_native, args.as_slice()) {
                                (
                                    true,
                                    [
                                        Value::MemoryView(view),
                                        Value::Pointer(pointer),
                                        Value::UIntPtr(count),
                                    ],
                                ) => memory.copy_view(pointer, *count, view, true)?,
                                (
                                    false,
                                    [
                                        Value::Pointer(pointer),
                                        Value::UIntPtr(count),
                                        Value::MemoryView(view),
                                    ],
                                ) => memory.copy_view(pointer, *count, view, false)?,
                                _ => return Err(Fault::new("invalid native byte-copy arguments")),
                            }
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::NativeFree) {
                            let [Value::Pointer(pointer)] = args.as_slice() else {
                                return Err(Fault::new("native release requires a pointer"));
                            };
                            memory.free(pointer)?;
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::StackTraceCapture) {
                            let [Value::Int32(skip)] = args.as_slice() else {
                                return Err(Fault::new(
                                    "stack capture requires an Int32 skip count",
                                ));
                            };
                            if *skip < 0 {
                                return Err(Fault::new(
                                    "stack capture skip count must be nonnegative",
                                ));
                            }
                            let mut active_frames = frames.iter().rev().skip(*skip as usize);
                            let mut text = String::new();
                            let mut truncated = false;
                            for active in active_frames.by_ref().take(crate::StackTrace::MAX_FRAMES)
                            {
                                let name = active
                                    .function
                                    .origin
                                    .as_ref()
                                    .and_then(|o| o.full_name.as_deref())
                                    .unwrap_or(&active.function.name);
                                let name = crate::diagnostic_function_name(name);
                                let line =
                                    format!("   at {} [instruction {}]\n", name, active.trace_pc);
                                if text.len() + line.len() > 65536 - 29 {
                                    truncated = true;
                                    break;
                                }
                                text.push_str(&line);
                            }
                            if truncated || active_frames.next().is_some() {
                                text.push_str("   ... stack trace truncated\n");
                            }
                            frames
                                .last_mut()
                                .unwrap()
                                .stack
                                .push(Value::String(text.into()));
                            return Ok(None);
                        }

                        if matches!(binding, crate::native::Binding::GcCollect) {
                            // The private service consumes no arguments; all roots remain in frames.
                            let roots = execution_roots(
                                frames,
                                parked_activations,
                                async_operations,
                                scheduler,
                                default_task_queue.as_ref(),
                                invocation_result.as_ref(),
                            );
                            heap.collect(roots, crate::CollectionReason::ExplicitRequest)?;
                            reap_async(heap, parked_activations, async_operations);
                            *collection_threshold = heap
                                .len()
                                .saturating_mul(2)
                                .max(64)
                                .min(limits.heap_objects);
                            if !callee.no_result {
                                frames.last_mut().unwrap().stack.push(Value::Void);
                            }
                            return Ok(None);
                        }

                        if matches!(
                            binding,
                            crate::native::Binding::SchedulerRegister
                                | crate::native::Binding::SchedulerActivate
                                | crate::native::Binding::SchedulerCancel
                        ) {
                            let Value::Int64(id) = args.remove(0) else {
                                return Err(Fault::new("Invalid scheduler registration argument"));
                            };
                            let result = match binding {
                                crate::native::Binding::SchedulerRegister => {
                                    Value::Int64(scheduler.register(id, args.remove(0))?)
                                }
                                crate::native::Binding::SchedulerActivate => {
                                    Value::Boolean(scheduler.activate(id))
                                }
                                _ => Value::Boolean(scheduler.cancel_registration(id)),
                            };
                            frames.last_mut().unwrap().stack.push(result);
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::SchedulerCapture) {
                            let destination = scheduler.capture_destination()?;
                            frames
                                .last_mut()
                                .unwrap()
                                .stack
                                .push(Value::Int64(destination));
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::SchedulerSubmitTo) {
                            let Value::Int64(destination) = args.remove(0) else {
                                return Err(Fault::new("Invalid scheduler destination"));
                            };
                            scheduler.submit_to(destination, args.remove(0))?;
                            frames.last_mut().unwrap().stack.push(Value::Int32(0));
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::SchedulerSubmit) {
                            scheduler.submit(args.remove(0))?;
                            frames.last_mut().unwrap().stack.push(Value::Int32(0));
                            return Ok(None);
                        }
                        if matches!(binding, crate::native::Binding::ScheduleTask) {
                            // Publish the caller after consuming the argument; the
                            // child registers the callback before any pressure GC.
                            heap.publish(execution_roots(
                                frames,
                                parked_activations,
                                async_operations,
                                scheduler,
                                default_task_queue.as_ref(),
                                invocation_result.as_ref(),
                            ))?;
                            let usage = frame_array_usage(
                                frames,
                                parked_activations,
                                invocation_result.as_ref(),
                                &limits,
                            )?;
                            heap.publish_arrays(usage, *arrays_used);
                            guest_work::submit(
                                std::sync::Arc::new(module.clone()),
                                invocation.clone(),
                                heap,
                                args.remove(0),
                                options.clone(),
                            )?;
                            if !callee.no_result {
                                frames.last_mut().unwrap().stack.push(Value::Void);
                            }
                            return Ok(None);
                        }

                        if matches!(
                            binding,
                            crate::native::Binding::RuntimeAsyncStart
                                | crate::native::Binding::RuntimeAsyncStartManaged
                        ) {
                            if work_control.is_some() || task_atomic::active(module, frames) {
                                return Err(Fault::new(
                                    "Runtime async is not supported in task mutation or worker execution",
                                ));
                            }
                            let managed =
                                matches!(binding, crate::native::Binding::RuntimeAsyncStartManaged);
                            let mut body =
                                runtime_submission_frame(module, &args[usize::from(managed)])?;
                            if managed {
                                if !matches!(args[0], Value::ObjectReference(_)) {
                                    return Err(Fault::new("Managed body requires a heap owner"));
                                }
                                body.async_owner = Some(args[0].clone());
                            }
                            // Reserve the frame before publishing an operation handle.
                            body.permit = Some(budget.frame()?);
                            let operation = async_operations.start()?;
                            body.async_result = Some(operation);
                            yield_boundaries.push(RuntimeAsyncBoundary {
                                depth: frames.len(),
                                dispatched: true,
                                no_result: false,
                                operation: None,
                                started: Some(operation),
                                observation: RuntimeAsyncObservation::Int32,
                            });
                            frames.push(body);
                            return Ok(None);
                        }
                        if matches!(
                            binding,
                            crate::native::Binding::RuntimeAsyncCreate
                                | crate::native::Binding::RuntimeAsyncCreateOwned
                                | crate::native::Binding::RuntimeAsyncCurrentOwner
                                | crate::native::Binding::RuntimeAsyncDelay
                                | crate::native::Binding::RuntimeAsyncComplete
                                | crate::native::Binding::RuntimeAsyncCompleteUnit
                                | crate::native::Binding::RuntimeAsyncAwaitUnit
                                | crate::native::Binding::RuntimeAsyncCancel
                                | crate::native::Binding::RuntimeAsyncRelease
                                | crate::native::Binding::RuntimeAsyncIsCancelled
                                | crate::native::Binding::RuntimeAsyncWaitCompletion
                                | crate::native::Binding::RuntimeAsyncIsCompleted
                                | crate::native::Binding::RuntimeAsyncAwait
                        ) {
                            if work_control.is_some() || task_atomic::active(module, frames) {
                                return Err(Fault::new(
                                    "Runtime async is not supported in task mutation or worker execution",
                                ));
                            }
                            let result = match (binding, args.as_slice()) {
                                (crate::native::Binding::RuntimeAsyncCurrentOwner, []) => frames
                                    .iter()
                                    .rev()
                                    .find(|frame| frame.runtime_callback)
                                    .and_then(|frame| frame.async_owner.clone())
                                    .unwrap_or(Value::NullObjectReference(Type::Named(
                                        "System.Object".into(),
                                    ))),
                                (
                                    crate::native::Binding::RuntimeAsyncCreateOwned,
                                    [value @ Value::ObjectReference(_)],
                                ) => {
                                    let mut ids = Vec::new();
                                    crate::gc::trace(value, &mut ids);
                                    let id = async_operations.create(None)?;
                                    async_operations.own(id, ids[0]);
                                    Value::Int64(id)
                                }
                                (crate::native::Binding::RuntimeAsyncCreate, []) => {
                                    Value::Int64(async_operations.create(None)?)
                                }
                                (crate::native::Binding::RuntimeAsyncDelay, [Value::Int32(ms)]) => {
                                    Value::Int64(async_operations.create(Some(*ms))?)
                                }
                                (
                                    crate::native::Binding::RuntimeAsyncComplete,
                                    [Value::Int64(id), Value::Int32(value)],
                                ) => Value::Boolean(async_operations.complete(*id, *value)),
                                (
                                    crate::native::Binding::RuntimeAsyncCompleteUnit,
                                    [Value::Int64(id)],
                                ) => Value::Boolean(async_operations.complete_unit(*id)),
                                (
                                    crate::native::Binding::RuntimeAsyncCancel,
                                    [Value::Int64(id)],
                                ) => Value::Boolean(async_operations.cancel(*id)),
                                (
                                    crate::native::Binding::RuntimeAsyncRelease,
                                    [Value::Int64(id)],
                                ) => {
                                    let in_use = yield_boundaries.iter().any(|boundary| {
                                        boundary.operation == Some(*id)
                                            || boundary.started == Some(*id)
                                    }) || parked_activations.iter().any(
                                        |activation| activation.boundary.operation == Some(*id),
                                    ) || frames
                                        .iter()
                                        .chain(
                                            parked_activations
                                                .iter()
                                                .flat_map(|activation| &activation.frames),
                                        )
                                        .any(|frame| frame.async_result == Some(*id));
                                    Value::Boolean(!in_use && async_operations.release(*id))
                                }
                                (
                                    crate::native::Binding::RuntimeAsyncIsCompleted,
                                    [Value::Int64(id)],
                                ) => Value::Boolean(async_operations.is_completed(*id)?),
                                (
                                    crate::native::Binding::RuntimeAsyncIsCancelled,
                                    [Value::Int64(id)],
                                ) => Value::Boolean(async_operations.is_cancelled(*id)?),
                                (
                                    wait @ (crate::native::Binding::RuntimeAsyncAwait
                                    | crate::native::Binding::RuntimeAsyncAwaitUnit
                                    | crate::native::Binding::RuntimeAsyncWaitCompletion),
                                    [Value::Int64(id)],
                                ) => {
                                    async_operations.validate(*id)?;
                                    // Ordinary calls inherit their runtime body's operation;
                                    // independently dispatched callbacks do not. A pending
                                    // body cannot finish while waiting for its own return.
                                    let owner = frames
                                        .iter()
                                        .rev()
                                        .find(|frame| frame.runtime_callback)
                                        .and_then(|frame| frame.async_result);
                                    if owner == Some(*id) && !async_operations.is_ready(*id) {
                                        return Err(Fault::new(
                                            "Runtime async body cannot await its own pending operation",
                                        ));
                                    }
                                    yield_boundaries.push(RuntimeAsyncBoundary {
                                        depth: frames.len(),
                                        dispatched: false,
                                        no_result: callee.no_result,
                                        operation: Some(*id),
                                        started: None,
                                        observation: match wait {
                                            crate::native::Binding::RuntimeAsyncAwaitUnit => {
                                                RuntimeAsyncObservation::Unit
                                            }
                                            crate::native::Binding::RuntimeAsyncWaitCompletion => {
                                                RuntimeAsyncObservation::Completion
                                            }
                                            _ => RuntimeAsyncObservation::Int32,
                                        },
                                    });
                                    return Ok(Some(Value::Void));
                                }
                                _ => return Err(Fault::new("Invalid runtime async arguments")),
                            };
                            frames.last_mut().unwrap().stack.push(result);
                            return Ok(None);
                        }

                        if matches!(binding, crate::native::Binding::RuntimeAsyncYield) {
                            if work_control.is_some() || task_atomic::active(module, frames) {
                                return Err(Fault::new(
                                    "Runtime yield is not supported in task mutation or worker execution",
                                ));
                            }
                            yield_boundaries.push(RuntimeAsyncBoundary {
                                depth: frames.len(),
                                dispatched: false,
                                no_result: callee.no_result,
                                operation: None,
                                started: None,
                                observation: RuntimeAsyncObservation::Int32,
                            });
                            return Ok(Some(Value::Void));
                        }
                        if matches!(binding, crate::native::Binding::DrainEntryTasks) {
                            if *entry_drain_active
                                || work_control.is_some()
                                || !yield_boundaries.is_empty()
                            {
                                return Err(Fault::new(
                                    "Entry task dispatch cannot be nested or run by a task callback",
                                ));
                            }
                            *entry_drain_active = true;
                            frame.entry_drain_wait = true;
                            frame.entry_drain_no_result = callee.no_result;
                            *drain_required = true;
                            return Ok(Some(Value::Void));
                        }
                        if matches!(
                            binding,
                            crate::native::Binding::Reflection(_)
                                | crate::native::Binding::ReflectionEnum(true)
                                | crate::native::Binding::FunctionInfo
                                | crate::native::Binding::AssemblyInfo(_)
                                | crate::native::Binding::ExecutingAssembly
                                | crate::native::Binding::UnixTimeToLocal
                                | crate::native::Binding::EnvironmentArguments
                                | crate::native::Binding::TimeZoneMapLocal
                                | crate::native::Binding::StringSnapshot
                                | crate::native::Binding::StringGraphemes
                                | crate::native::Binding::StringScalars
                                | crate::native::Binding::Utf8Encode
                        ) {
                            *arrays_used = true;
                        }
                        #[cfg(test)]
                        if matches!(binding, crate::native::Binding::TestSocketReceive) {
                            if default_task_queue.is_none() {
                                return Err(Fault::new(
                                    "Socket probe requires the default TaskQueue",
                                ));
                            }
                            crate::socket_vm_probe::begin(&mut scheduler.sockets, args, heap)?;
                            frame.stack.push(Value::Void);
                            return Ok(None);
                        }
                        if matches!(
                            binding,
                            crate::native::Binding::InvokeFunction
                                | crate::native::Binding::ReflectionConstruct
                                | crate::native::Binding::ReflectionArray(_)
                                | crate::native::Binding::ReflectionCollection(_)
                                | crate::native::Binding::ReflectionEnum(false)
                                | crate::native::Binding::ReflectionMember(_)
                                | crate::native::Binding::ReflectionProperty(..)
                        ) {
                            if frames.len() >= limits.frames {
                                return Err(Fault::coded(
                                    crate::FaultCode::StackOverflow,
                                    "frame limit exceeded",
                                ));
                            }
                            let adapter =
                                if let crate::native::Binding::ReflectionProperty(setter, exact) =
                                    binding
                                {
                                    crate::reflection_properties::adapter(
                                        module, &callee, &mut args, setter, exact,
                                    )?
                                } else if let crate::native::Binding::ReflectionArray(kind) =
                                    binding
                                {
                                    crate::reflection_arrays::adapter(module, &callee, &args, kind)?
                                } else if let crate::native::Binding::ReflectionEnum(create) =
                                    binding
                                {
                                    crate::reflection_enums::adapter(
                                        module, &callee, &args, create,
                                    )?
                                } else if let crate::native::Binding::ReflectionCollection(kind) =
                                    binding
                                {
                                    crate::reflection_collections::adapter(
                                        module, &callee, &args, kind,
                                    )?
                                } else if let crate::native::Binding::ReflectionMember(kind) =
                                    binding
                                {
                                    crate::reflection_members::adapter(
                                        module, &callee, &args, kind,
                                    )?
                                } else if matches!(binding, crate::native::Binding::InvokeFunction)
                                {
                                    let shapes = match &args[0] {
                                        Value::Function(function) => vec![function.ty.clone()],
                                        Value::ObjectReference(reference)
                                            if module
                                                .type_definition(&reference.concrete_type())
                                                .is_some_and(|owner| {
                                                    owner.callable_signature.is_some()
                                                }) =>
                                        {
                                            vec![reference.concrete_type()]
                                        }
                                        _ => vec![],
                                    };
                                    crate::function_invocation::lower(module, &callee, &shapes)?
                                } else {
                                    crate::reflection_execution::adapter(module, &callee, &args[0])?
                                };
                            let adapter_frame = Frame::with_slots(adapter, args, frame_slots)?;
                            // These implementations depend on this call's runtime arguments.
                            // The service declaration and ABI do not identify their bodies.
                            #[cfg(feature = "experimental-entry-tier")]
                            let adapter_frame = {
                                let mut frame = adapter_frame;
                                crate::entry_tier::materialized(&frame.function, "adapter");
                                frame.native_body = Some(None);
                                frame
                            };
                            frames.push(adapter_frame);
                            return Ok(None);
                        }
                        let value = if let crate::native::Binding::GcInfo(index) = binding {
                            let stats = heap.statistics();
                            let count = [
                                stats.collections,
                                stats.allocated_objects,
                                stats.live_objects,
                                stats.peak_objects,
                                stats.reclaimed_objects,
                                limits.heap_objects,
                            ][index as usize];
                            Value::Int64(i64::try_from(count).unwrap_or(i64::MAX))
                        } else if matches!(
                            binding,
                            crate::native::Binding::GenericDefaultTaskQueue
                                | crate::native::Binding::GenericCurrentTaskQueue
                                | crate::native::Binding::GenericRegisterTaskQueue
                        ) {
                            let ty = callee
                                .generic_arguments
                                .first()
                                .ok_or_else(|| Fault::new("Missing TaskQueue type argument"))?;
                            task_queue::validate(module, ty)?;
                            if default_task_queue
                                .as_ref()
                                .is_some_and(|queue| queue.ty() != *ty)
                            {
                                return Err(Fault::new(
                                    "Conflicting TaskQueue ownership in one invocation",
                                ));
                            }
                            if matches!(binding, crate::native::Binding::GenericRegisterTaskQueue) {
                                if default_task_queue.is_some()
                                    || !matches!(args.as_slice(), [Value::ObjectReference(_)])
                                    || args[0].ty() != *ty
                                {
                                    return Err(Fault::new(
                                        "Default TaskQueue must be registered once with a live queue",
                                    ));
                                }
                                *default_task_queue = Some(args[0].clone());
                                Value::Void
                            } else {
                                let current = if matches!(
                                    binding,
                                    crate::native::Binding::GenericCurrentTaskQueue
                                ) {
                                    current_task_queue.clone()
                                } else {
                                    None
                                };
                                current
                                    .or_else(|| default_task_queue.clone())
                                    .unwrap_or_else(|| Value::NullObjectReference(ty.clone()))
                            }
                        } else if matches!(binding, crate::native::Binding::CurrentTaskQueue) {
                            current_task_queue
                                .clone()
                                .or_else(|| default_task_queue.clone())
                                .unwrap_or_else(|| {
                                    Value::NullObjectReference(Type::from_name(
                                        "System.Concurrency.Tasks.TaskQueue",
                                    ))
                                })
                        } else if matches!(binding, crate::native::Binding::DefaultTaskQueue) {
                            default_task_queue.clone().unwrap_or_else(|| {
                                Value::NullObjectReference(Type::from_name(
                                    "System.Concurrency.Tasks.TaskQueue",
                                ))
                            })
                        } else if matches!(
                            binding,
                            crate::native::Binding::RegisterDefaultTaskQueue
                        ) {
                            if default_task_queue.is_some()
                                || !matches!(args.as_slice(), [Value::ObjectReference(_)])
                            {
                                return Err(Fault::new(
                                    "Default TaskQueue must be registered once with a live queue",
                                ));
                            }
                            *default_task_queue = Some(args[0].clone());
                            Value::Void
                        } else if matches!(binding, crate::native::Binding::StringIntern) {
                            let text = match args.as_slice() {
                                [Value::String(text)] => text,
                                [Value::NullObjectReference(_)] => {
                                    return Err(Fault::coded(
                                        crate::FaultCode::NullReference,
                                        "String.Intern requires non-null text",
                                    ));
                                }
                                _ => return Err(Fault::new("String.Intern requires text")),
                            };
                            Value::String(
                                invocation
                                    .interned
                                    .lock()
                                    .expect("intern pool lock poisoned")
                                    .intern(text.clone())
                                    .map_err(|e| e.fault())?,
                            )
                        } else if let crate::native::Binding::Timer(operation) = binding {
                            if matches!(operation, crate::timers::Operation::Start)
                                && default_task_queue.is_none()
                            {
                                return Err(Fault::new(
                                    "Timer completion requires the default TaskQueue",
                                ));
                            }
                            scheduler.timers.invoke(operation, &args)?
                        } else if let crate::native::Binding::Tls(operation) = binding {
                            operation.invoke(&args, heap)?
                        } else if let crate::native::Binding::FileAppend(operation) = binding {
                            if default_task_queue.is_none() {
                                return Err(Fault::new(
                                    "File append requires the default TaskQueue",
                                ));
                            }
                            scheduler.file_appends.invoke(operation, &args)?
                        } else if let crate::native::Binding::Resolve(operation) = binding {
                            if matches!(
                                operation,
                                crate::name_resolution::Operation::Lookup
                                    | crate::name_resolution::Operation::LookupUntil
                            ) && default_task_queue.is_none()
                            {
                                return Err(Fault::new(
                                    "Resolver completion requires the default TaskQueue",
                                ));
                            }
                            scheduler.resolver.invoke(operation, &args)?
                        } else if let crate::native::Binding::Socket(operation) = binding {
                            if matches!(
                                operation,
                                crate::socket_io::Operation::ConnectAddressesUntil
                                    | crate::socket_io::Operation::ReceiveUntil
                                    | crate::socket_io::Operation::SendUntil
                                    | crate::socket_io::Operation::Accept
                                    | crate::socket_io::Operation::Connect
                                    | crate::socket_io::Operation::ConnectAddresses
                                    | crate::socket_io::Operation::Receive
                                    | crate::socket_io::Operation::Send
                            ) && default_task_queue.is_none()
                            {
                                return Err(Fault::new(
                                    "Socket completion requires the default TaskQueue",
                                ));
                            }
                            scheduler.sockets.invoke(operation, &args, heap)?
                        } else if let crate::native::Binding::StartWorker(pooled) = binding {
                            scheduler.workers.start(module, args, options, pooled)?
                        } else if matches!(binding, crate::native::Binding::StringSnapshot) {
                            crate::arrays::string_snapshot(
                                args.into_iter().next().unwrap(),
                                heap,
                                &limits,
                            )?
                        } else if let crate::native::Binding::AssemblyInfo(query) = binding {
                            query.invoke_profile(
                                module,
                                &args,
                                &limits,
                                crate::reflection_source::uses_source(module, &callee.returns),
                            )?
                        } else if matches!(binding, crate::native::Binding::ReflectionEnum(true)) {
                            crate::reflection_enums::create_value(module, &callee, &args, &limits)?
                        } else if let crate::native::Binding::Reflection(query) = binding {
                            query.invoke_profile(
                                module,
                                &args,
                                &limits,
                                crate::reflection_source::uses_source(module, &callee.returns),
                            )?
                        } else if matches!(binding, crate::native::Binding::NotifyWorker) {
                            if default_task_queue.is_none() {
                                return Err(Fault::new(
                                    "Worker notification requires the default TaskQueue",
                                ));
                            }
                            scheduler.workers.notify(args)?
                        } else if matches!(
                            binding,
                            crate::native::Binding::RequestWorkerCancellation
                        ) {
                            scheduler.workers.request_cancellation(args)?
                        } else if let crate::native::Binding::MemoryView(operation) = &binding {
                            operation.invoke(args, heap)?
                        } else {
                            binding.invoke(
                                args,
                                executing_assembly.as_deref(),
                                module,
                                &limits,
                                output,
                                console_bytes,
                                options,
                            )?
                        };
                        let value = if matches!(
                            binding,
                            crate::native::Binding::UnixTimeToLocal
                                | crate::native::Binding::EnvironmentArguments
                                | crate::native::Binding::TimeZoneMapLocal
                                | crate::native::Binding::StringGraphemes
                                | crate::native::Binding::StringScalars
                                | crate::native::Binding::Utf8Encode
                        ) && matches!(callee.returns, Type::ArrayRef(_))
                        {
                            let Value::Array { elements, .. } = &value else {
                                return Err(Fault::new(
                                    "native array service returned a non-array value",
                                ));
                            };
                            if elements.len() > limits.array_elements {
                                return Err(Fault::new("array element limit exceeded"));
                            }
                            if heap.len() >= limits.heap_objects {
                                return Err(Fault::coded(
                                    crate::FaultCode::HeapLimitExceeded,
                                    "heap object limit exceeded",
                                ));
                            }
                            let index = heap.allocate(value)?;
                            Value::ObjectReference(crate::value::ObjectReference {
                                reference: heap.address(index)?,
                                view: Some(callee.returns.clone()),
                            })
                        } else {
                            value
                        };
                        let value = if matches!(
                            binding,
                            crate::native::Binding::Reflection(_)
                                | crate::native::Binding::ReflectionEnum(true)
                                | crate::native::Binding::FunctionInfo
                                | crate::native::Binding::AssemblyInfo(_)
                                | crate::native::Binding::ExecutingAssembly
                        ) {
                            crate::reflection::materialize_result(
                                module,
                                heap,
                                &limits,
                                value,
                                &callee.returns,
                            )?
                        } else {
                            value
                        };
                        expect(&value, &callee.returns)?;
                        if !callee.no_result {
                            frame.stack.push(value.on_stack());
                        }
                    } else {
                        if frame_count >= limits.frames {
                            frame.stack.truncate(start);
                            return Err(Fault::coded(
                                crate::FaultCode::StackOverflow,
                                "frame limit exceeded",
                            ));
                        }
                        let child =
                            Frame::from_operands(callee, &mut frame.stack, start, frame_slots);
                        // Validation may fault before the callee drains its operands.
                        frame.stack.truncate(start);
                        frames.push(child?);
                    }
                }
                Op::Return => {
                    if function.instance
                        && function.name.ends_with("..ctor")
                        && function
                            .owner
                            .as_ref()
                            .is_some_and(|owner| module.is_reference_type(owner))
                        && crate::inheritance::base(module, function.owner.as_ref().unwrap())?
                            .is_some()
                        && !frame.constructor_chained
                    {
                        return Err(Fault::new(
                            "class constructor must complete this or base chaining",
                        ));
                    }
                    let value = if function.no_result {
                        Value::Void
                    } else {
                        frame.pop()?
                    };
                    let value = value.for_storage_in(module, &function.returns)?;
                    let value = if let Some(view) = &frame.return_view {
                        variant_reference_view(value, module, view, heap, &limits)?
                    } else {
                        value
                    };
                    assigned_reference(&value)?;
                    frame.check_reference_return(&value)?;
                    for (output, conditional) in &frame.outputs {
                        if !conditional
                            || matches!(value, Value::Boolean(true) | Value::BooleanBits(1..=255))
                        {
                            output.assigned()?;
                        }
                    }
                    if !frame.stack.is_empty() {
                        return Err(Fault::new(if function.no_result {
                            "no-result ret requires an empty stack"
                        } else {
                            "ret requires exactly one value"
                        }));
                    }
                    let value = if let Some(receiver) = &frame.construction_receiver {
                        receiver.complete_constructor()?;
                        if let Some(storage) = &frame.construction_storage {
                            storage.borrow_mut().publish()?
                        } else {
                            value
                        }
                    } else {
                        value
                    };
                    let value = if frame.constructing {
                        frame.args[0].borrow().get().map_err(|_| {
                            Fault::new("constructor returned without initializing its receiver")
                        })?
                    } else {
                        value
                    };
                    for pointer in &frame.allocations {
                        memory.release_local(pointer)?;
                    }
                    let constructed_object = frame.construction_object.clone();
                    if let Some(object) = &constructed_object {
                        if let Value::Object { ty, fields } = object.reference.read()? {
                            if fields
                                .iter()
                                .any(|field| matches!(field, Value::Uninitialized(_)))
                            {
                                let definitions = field_layouts.get(module, &ty)?;
                                if fields.iter().zip(definitions.iter()).any(
                                    |(field, definition)| {
                                        !definition.deferred
                                            && matches!(field, Value::Uninitialized(_))
                                    },
                                ) {
                                    return Err(Fault::new(
                                        "constructor returned with an uninitialized field",
                                    ));
                                }
                            }
                        }
                    }
                    let produces_value = !function.no_result
                        || constructed_object.is_some()
                        || frame.construction_storage.is_some()
                        || frame.constructing;
                    let value = constructed_object.map_or(value, Value::ObjectReference);
                    let runtime_callback = frame.runtime_callback;
                    if task_queue::member(&function) == "Drain"
                        && default_task_queue.as_ref().is_some_and(|queue| {
                            frame.function.owner.as_ref() == Some(&queue.ty())
                                && frame.args.first().is_some_and(|argument| {
                                    argument.borrow().get().is_ok_and(|value| value == *queue)
                                })
                        })
                    {
                        // Parking inside this drain can request a later pass. The
                        // queue has now finished draining, including newly posted work.
                        *drain_required = false;
                    }
                    if let Some(operation) = frame.async_result {
                        match value {
                            Value::Int32(result) => {
                                async_operations.complete_body(operation, result)
                            }
                            Value::Void => async_operations.complete_body_unit(operation),
                            _ => {
                                return Err(Fault::new(
                                    "Runtime async body must return Int32 or unit",
                                ));
                            }
                        }
                        if frame.async_owner.is_some() {
                            async_operations.abandon(operation);
                        }
                    }
                    if let Some(owner) = &frame.initializing_type {
                        let key = crate::type_identity::resolve_loaded(module, owner)?;
                        invocation
                            .statics
                            .lock()
                            .unwrap()
                            .initialization
                            .complete(&key, dispatch_identity)?;
                    }
                    let finished = frames.pop().expect("return requires a frame");
                    evaluation_stacks.recycle(finished.stack);
                    frame_slots.recycle(finished.args.into_iter().chain(finished.locals));
                    if runtime_callback {
                        // A retained body can complete a managed Promise just as a
                        // scheduler submission can. Observe its queued continuations.
                        *drain_required = true;
                        return Ok(Some(Value::Void));
                    }
                    if let Some(caller) = frames.last_mut() {
                        if produces_value {
                            caller.stack.push(value.on_stack());
                        }
                    } else {
                        return Ok(Some(value));
                    }
                }
                Op::ReserveArray(ty)
                | Op::AllocateArray(ty)
                | Op::NewValueArray(ty)
                | Op::NewArray(ty)
                | Op::CreateArray(ty) => {
                    *arrays_used = true;
                    let initial = if matches!(op, Op::CreateArray(_)) {
                        frame.pop()?.for_storage_in(module, ty)?
                    } else if matches!(op, Op::AllocateArray(_) | Op::ReserveArray(_)) {
                        Value::Uninitialized(ty.clone())
                    } else {
                        crate::initialization::default_value(module, ty)?
                    };
                    let length = crate::arrays::index(frame.pop()?).map_err(|_| {
                        Fault::new("array length must be a non-negative Int32 or native integer")
                    })?;
                    let value = crate::arrays::create(ty.clone(), length, initial, &limits)?;
                    if matches!(
                        op,
                        Op::NewArray(_)
                            | Op::NewValueArray(_)
                            | Op::AllocateArray(_)
                            | Op::ReserveArray(_)
                    ) {
                        if heap.len() >= limits.heap_objects {
                            return Err(Fault::coded(
                                crate::FaultCode::HeapLimitExceeded,
                                "heap object limit exceeded",
                            ));
                        }
                        let index = heap.allocate(value)?;
                        let reference = heap.address(index)?;
                        frame
                            .stack
                            .push(if matches!(op, Op::NewArray(_) | Op::ReserveArray(_)) {
                                Value::ObjectReference(crate::value::ObjectReference {
                                    reference,
                                    view: Some(Type::ArrayRef(Box::new(ty.clone()))),
                                })
                            } else {
                                Value::SlotReference(reference)
                            });
                    } else {
                        frame.stack.push(value);
                    }
                }
                Op::ArrayLength => {
                    let length = match frame.pop()? {
                        Value::SlotReference(reference) => reference.array_length()?,
                        Value::ObjectReference(object)
                            if matches!(object.target(), Type::ArrayRef(_)) =>
                        {
                            object.reference.array_length()?
                        }
                        Value::NullObjectReference(_) => {
                            return Err(Fault::coded(
                                crate::FaultCode::NullReference,
                                "null array reference",
                            ));
                        }
                        Value::Array { elements, .. } => elements.len(),
                        _ => return Err(Fault::new("ldlen requires array")),
                    };
                    frame.stack.push(Value::UIntPtr(length));
                }
                Op::ArrayElement(ty) | Op::ArrayAddress(ty) | Op::StoreArrayElement(ty) => {
                    let stored = if matches!(op, Op::StoreArrayElement(_)) {
                        Some(frame.pop()?)
                    } else {
                        None
                    };
                    let index_value = frame.pop()?;
                    let receiver = match frame.pop()? {
                        Value::ObjectReference(object)
                            if matches!(object.target(), Type::ArrayRef(_)) =>
                        {
                            Value::SlotReference(object.reference)
                        }
                        Value::NullObjectReference(_) => {
                            return Err(Fault::coded(
                                crate::FaultCode::NullReference,
                                "null array reference",
                            ));
                        }
                        value => value,
                    };
                    // CLI array operations test the receiver before index bounds.
                    // Keep negative-index conversion from masking a null receiver.
                    let index = crate::arrays::index(index_value)?;
                    match receiver {
                        Value::SlotReference(reference) => {
                            if matches!(op, Op::ArrayAddress(_))
                                && matches!(ty, Type::ByRef(_) | Type::ReadOnlyByRef(_))
                            {
                                return Err(Fault::new(
                                    "nested managed references are not supported",
                                ));
                            }
                            let address = reference.element(index, ty)?;
                            if matches!(op, Op::ArrayElement(_)) {
                                frame.stack.push(address.read()?.on_stack());
                            } else if let Some(value) = stored {
                                address.write(value.for_storage_in(module, ty)?)?;
                            } else {
                                frame.stack.push(Value::SlotReference(address));
                            }
                        }
                        Value::Array { element, elements } if matches!(op, Op::ArrayElement(_)) => {
                            if element != *ty {
                                return Err(Fault::new("array element type mismatch"));
                            }
                            frame.stack.push(
                                elements
                                    .get(index)
                                    .ok_or_else(|| {
                                        Fault::coded(
                                            crate::FaultCode::IndexOutOfRange,
                                            "array index out of range",
                                        )
                                    })?
                                    .initialized()?
                                    .clone()
                                    .on_stack(),
                            );
                        }
                        _ => {
                            return Err(Fault::new(
                                "array mutation/address requires managed array reference",
                            ));
                        }
                    }
                }
                Op::New(ty) => {
                    if module
                        .array_backing()
                        .zip(module.type_definition(ty))
                        .is_some_and(|(a, b)| std::ptr::eq(a, b))
                    {
                        return Err(Fault::new(
                            "nominal array backing requires vector allocation",
                        ));
                    }
                    crate::access::check_construction(module, &function, ty)?;
                    let definitions = field_layouts.get(module, ty)?;
                    let types: Vec<_> = definitions.iter().map(|f| f.ty.clone()).collect();
                    let fields = frame.args(module, &types)?;
                    for field in &fields {
                        field.ensure_heap_references()?;
                    }
                    let value = Value::Object {
                        ty: ty.clone(),
                        fields,
                    };
                    frame.stack.push(if module.is_reference_type(ty) {
                        if heap.len() >= limits.heap_objects {
                            return Err(Fault::coded(
                                crate::FaultCode::HeapLimitExceeded,
                                "heap object limit exceeded",
                            ));
                        }
                        let identity = heap.allocate(value)?;
                        Value::ObjectReference(crate::value::ObjectReference {
                            reference: heap.address(identity)?,
                            view: None,
                        })
                    } else {
                        value
                    });
                }
                Op::StaticField { owner, index } => {
                    crate::access::static_field(module, &function, owner, *index, false)?;
                    let value = invocation
                        .statics
                        .lock()
                        .unwrap()
                        .read(module, owner, *index, heap, &limits)?;
                    frame.stack.push(value.on_stack());
                }
                Op::SetStaticField { owner, index } => {
                    let field =
                        crate::access::static_field(module, &function, owner, *index, true)?;
                    let value = frame.pop()?.for_storage_in(module, &field.ty)?;
                    invocation
                        .statics
                        .lock()
                        .unwrap()
                        .write(module, owner, *index, value, heap, &limits)?;
                }
                Op::Field(i) => {
                    if matches!(frame.stack.last(), Some(Value::NullObjectReference(_))) {
                        return Err(Fault::coded(
                            crate::FaultCode::NullReference,
                            "null object reference in field load",
                        ));
                    }
                    if let Some(Value::ObjectReference(object)) = frame.stack.last() {
                        crate::access::check_field(module, &function, object.target(), *i)?;
                        let value = if *i == 0
                            && module
                                .array_backing()
                                .zip(module.type_definition(object.target()))
                                .is_some_and(|(a, b)| std::ptr::eq(a, b))
                        {
                            Value::ObjectReference(crate::value::ObjectReference {
                                reference: object.reference.clone(),
                                view: Some(Type::ArrayRef(Box::new(
                                    module
                                        .array_nominal(object.target())
                                        .as_ref()
                                        .unwrap_or(object.target())
                                        .generic_arguments()[0]
                                        .clone(),
                                ))),
                            })
                        } else {
                            object.reference.read_field(*i)?.on_stack()
                        };
                        frame.pop()?;
                        frame.stack.push(value);
                        return Ok(None);
                    }
                    if let Some(Value::SlotReference(reference)) = frame.stack.last() {
                        crate::access::check_field(module, &function, reference.target(), *i)?;
                        let value = reference.read_field(*i)?.on_stack();
                        frame.pop()?;
                        frame.stack.push(value);
                        return Ok(None);
                    }

                    let Value::Object { ty, fields } = frame.pop()? else {
                        return Err(Fault::new(
                            "ldfld requires a record value or managed record reference",
                        ));
                    };
                    crate::access::check_field(module, &function, &ty, *i)?;
                    frame.stack.push(
                        fields
                            .get(*i)
                            .ok_or_else(|| Fault::new("field index out of range"))?
                            .clone()
                            .on_stack(),
                    );
                }
                Op::SetField(i) => {
                    let value = frame.pop()?;
                    let receiver = frame.pop()?;
                    if matches!(receiver, Value::NullObjectReference(_)) {
                        return Err(Fault::coded(
                            crate::FaultCode::NullReference,
                            "null object reference in field store",
                        ));
                    }
                    if let Value::ObjectReference(object) = receiver {
                        crate::access::check_field_store(module, &function, object.target(), *i)?;
                        let fields = field_layouts.get(module, object.target())?;
                        let target = fields
                            .get(*i)
                            .ok_or_else(|| Fault::new("field index out of range"))?
                            .ty
                            .clone();
                        let value = value.for_storage_in(module, &target)?;
                        object.reference.write_field(*i, target, value)?;
                        return Ok(None);
                    }
                    if let Value::SlotReference(reference) = receiver {
                        crate::access::check_field_store(
                            module,
                            &function,
                            reference.target(),
                            *i,
                        )?;
                        let fields = field_layouts.get(module, reference.target())?;
                        let target = fields
                            .get(*i)
                            .ok_or_else(|| Fault::new("field index out of range"))?
                            .ty
                            .clone();
                        let value = value.for_storage_in(module, &target)?;
                        reference.write_field(*i, target, value)?;
                        frame.stack.push(Value::Void);
                        return Ok(None);
                    }
                    let Value::Object { ty, mut fields } = receiver else {
                        return Err(Fault::new(
                            "stfld requires a record value or managed reference",
                        ));
                    };
                    crate::access::check_field_store(module, &function, &ty, *i)?;
                    let field = fields
                        .get_mut(*i)
                        .ok_or_else(|| Fault::new("field index out of range"))?;
                    value.ensure_heap_references()?;
                    *field = value.for_storage_in(module, &field.ty())?;
                    frame.stack.push(Value::Object { ty, fields });
                }
                Op::SizeOf(ty) | Op::AlignOf(ty) => {
                    let layout = crate::memory::layout(module, ty)?;
                    let value = if matches!(op, Op::SizeOf(_)) {
                        layout.size
                    } else {
                        layout.alignment
                    };
                    frame.stack.push(Value::Int32(
                        i32::try_from(value)
                            .map_err(|_| Fault::new("layout exceeds Int32 range"))?,
                    ));
                }
                Op::AllocateLocal => {
                    let size = match frame.pop()? {
                        Value::Int32(n) => usize::try_from(n).ok(),
                        Value::IntPtr(n) => usize::try_from(n).ok(),
                        Value::UIntPtr(n) => Some(n),
                        _ => return Err(Fault::new("localloc size requires integer")),
                    }
                    .ok_or_else(|| Fault::new("negative localloc size"))?;
                    if !frame.stack.is_empty() {
                        return Err(Fault::new(
                            "localloc requires only its size on the evaluation stack",
                        ));
                    }
                    let pointer = memory.allocate_local(
                        size,
                        limits.pointer_bytes,
                        limits.pointer_allocations,
                    )?;
                    frame.allocations.push(pointer.clone());
                    frame.stack.push(Value::Pointer(pointer));
                }
                Op::Allocate(ty) => {
                    let count = match frame.pop()? {
                        Value::Int32(n) => usize::try_from(n).ok(),
                        Value::IntPtr(n) => usize::try_from(n).ok(),
                        Value::UIntPtr(n) => Some(n),
                        _ => return Err(Fault::new("allocation count requires integer")),
                    }
                    .ok_or_else(|| Fault::new("negative allocation count"))?;
                    let layout = crate::memory::layout(module, ty)?;
                    let pointer = memory.allocate(
                        ty.clone(),
                        &layout,
                        count,
                        limits.pointer_bytes,
                        limits.pointer_allocations,
                    )?;
                    frame.stack.push(Value::Pointer(pointer));
                }
                Op::Free => {
                    memory.free(&frame.pointer()?)?;
                    frame.stack.push(Value::Void);
                }
                Op::NullPointer(ty) => frame
                    .stack
                    .push(Value::Pointer(crate::memory::Pointer::null(ty.clone()))),
                Op::PointerCast(ty) => {
                    let mut pointer = frame.pointer()?;
                    pointer.target = ty.clone();
                    frame.stack.push(Value::Pointer(pointer));
                }
                Op::PointerAdd => {
                    let offset = match frame.pop()? {
                        Value::Int32(n) => n as isize,
                        Value::IntPtr(n) => n,
                        _ => return Err(Fault::new("pointer offset requires Int32 or IntPtr")),
                    };
                    let pointer = frame.pointer()?;
                    frame
                        .stack
                        .push(Value::Pointer(memory.offset(&pointer, offset)?));
                }
                Op::FieldAddress(index) => {
                    if matches!(frame.stack.last(), Some(Value::NullObjectReference(_))) {
                        return Err(Fault::coded(
                            crate::FaultCode::NullReference,
                            "null object reference in field address",
                        ));
                    }
                    if let Some(Value::ObjectReference(object)) = frame.stack.last() {
                        crate::access::check_field(module, &function, object.target(), *index)?;
                        let fields = field_layouts.get(module, object.target())?;
                        let target = fields
                            .get(*index)
                            .ok_or_else(|| Fault::new("field index out of range"))?
                            .ty
                            .clone();
                        if crate::compositions::contains(&target) {
                            return Err(Fault::new("compound field addresses are not supported"));
                        }
                        let mut reference = object.reference.field(*index, target)?;
                        if crate::access::field_is_readonly(
                            module,
                            &function,
                            object.target(),
                            *index,
                        )? {
                            reference.restrict_readonly();
                        }
                        frame.pop()?;
                        frame.stack.push(Value::SlotReference(reference));
                        return Ok(None);
                    }
                    if let Some(Value::SlotReference(reference)) = frame.stack.last() {
                        crate::access::check_field(module, &function, reference.target(), *index)?;
                        let fields = field_layouts.get(module, reference.target())?;
                        let target = fields
                            .get(*index)
                            .ok_or_else(|| Fault::new("field index out of range"))?
                            .ty
                            .clone();
                        if crate::compositions::contains(&target) {
                            return Err(Fault::new("compound field addresses are not supported"));
                        }
                        let readonly = crate::access::field_is_readonly(
                            module,
                            &function,
                            reference.target(),
                            *index,
                        )?;
                        let mut reference = reference.field(*index, target)?;
                        if readonly {
                            reference.restrict_readonly();
                        }
                        frame.pop()?;
                        frame.stack.push(Value::SlotReference(reference));
                        return Ok(None);
                    }
                    let pointer = frame.pointer()?;
                    if !matches!(pointer.target, Type::Named(_) | Type::Constructed { .. }) {
                        return Err(Fault::new("ldflda requires pointer to record"));
                    }
                    crate::access::check_field(module, &function, &pointer.target, *index)?;
                    let layout = crate::memory::layout(module, &pointer.target)?;
                    frame
                        .stack
                        .push(Value::Pointer(memory.field(&pointer, &layout, *index)?));
                }
                Op::CopyObject(ty) | Op::InitializeObject(ty) => {
                    if let (Op::InitializeObject(_), Some(Value::SlotReference(reference))) =
                        (op, frame.stack.last())
                    {
                        if reference.target() != ty {
                            return Err(Fault::new("memory operation pointer type mismatch"));
                        }
                        // Build the complete default before publishing it or fulfilling outputs.
                        let value = crate::initialization::default_value(module, ty)?;
                        reference.write(value)?;
                        frame.pop()?;
                        return Ok(None);
                    }
                    let source = if matches!(op, Op::CopyObject(_)) {
                        Some(frame.pointer()?)
                    } else {
                        None
                    };
                    let destination = frame.pointer()?;
                    if destination.target != *ty || source.as_ref().is_some_and(|p| p.target != *ty)
                    {
                        return Err(Fault::new("memory operation pointer type mismatch"));
                    }
                    let layout = crate::memory::layout(module, ty)?;
                    if let Some(source) = source {
                        let value = memory.read(&source, &layout)?;
                        memory.write(&destination, &layout, &value)?;
                    } else {
                        memory.fill(&destination, &layout, 0)?;
                    }
                }
                Op::CopyBlock | Op::InitializeBlock => {
                    let size = match frame.pop()? {
                        Value::Int32(n) => usize::try_from(n).ok(),
                        Value::IntPtr(n) => usize::try_from(n).ok(),
                        Value::UIntPtr(n) => Some(n),
                        _ => return Err(Fault::new("block size requires integer")),
                    }
                    .ok_or_else(|| Fault::new("negative block size"))?;
                    let layout = crate::memory::Layout {
                        size,
                        alignment: 1,
                        fields: vec![],
                    };
                    if matches!(op, Op::CopyBlock) {
                        let source = frame.pointer()?;
                        let destination = frame.pointer()?;
                        memory.copy_block(&destination, &source, &layout)?;
                    } else {
                        let Value::Int32(value) = frame.pop()? else {
                            return Err(Fault::new("initblk fill requires Int32"));
                        };
                        let destination = frame.pointer()?;
                        memory.fill(&destination, &layout, value as u8)?;
                    }
                }
                Op::LoadObject(_)
                | Op::LoadIndirectInt32
                | Op::LoadIndirectInt8
                | Op::LoadIndirectUInt8
                | Op::LoadIndirectInt16
                | Op::LoadIndirectUInt16
                | Op::LoadIndirectUInt32
                | Op::LoadIndirectInt64
                | Op::LoadIndirectNative
                | Op::LoadIndirectFloat32
                | Op::LoadIndirectFloat64 => {
                    if let (Op::LoadObject(ty), Some(Value::SlotReference(reference))) =
                        (op, frame.stack.last())
                    {
                        if reference.target() != ty {
                            return Err(Fault::new("managed reference load type mismatch"));
                        }
                        if access_alignment.is_some() {
                            return Err(Fault::new("unaligned is not valid on slot references"));
                        }
                        let value = reference.read()?.on_stack();
                        frame.pop()?;
                        frame.stack.push(value);
                        return Ok(None);
                    }
                    let mut pointer = frame.pointer()?;
                    let ty = if let Op::LoadObject(ty) = op {
                        if pointer.target != *ty {
                            return Err(Fault::new("memory load pointer type mismatch"));
                        }
                        ty.clone()
                    } else {
                        crate::numeric::indirect_type(op, &pointer.target)?
                    };
                    pointer.target = ty.clone();
                    let mut layout = crate::memory::layout(module, &ty)?;
                    if let Some(alignment) = access_alignment {
                        layout.alignment = layout.alignment.min(alignment);
                    }
                    frame.stack.push(memory.read(&pointer, &layout)?.on_stack());
                }
                Op::StoreObject(_)
                | Op::StoreIndirectInt32
                | Op::StoreIndirectInt8
                | Op::StoreIndirectInt16
                | Op::StoreIndirectInt64
                | Op::StoreIndirectNative
                | Op::StoreIndirectFloat32
                | Op::StoreIndirectFloat64 => {
                    let value = frame.pop()?;
                    if let (Op::StoreObject(ty), Some(Value::SlotReference(reference))) =
                        (op, frame.stack.last())
                    {
                        if reference.target() != ty {
                            return Err(Fault::new("managed reference store type mismatch"));
                        }
                        if access_alignment.is_some() {
                            return Err(Fault::new("unaligned is not valid on slot references"));
                        }
                        reference.write(value.for_storage_in(module, ty)?)?;
                        frame.pop()?;
                        return Ok(None);
                    }
                    let pointer = frame.pointer()?;
                    if let Op::StoreObject(ty) = op {
                        if pointer.target != *ty {
                            return Err(Fault::new("memory store pointer type mismatch"));
                        }
                    } else {
                        crate::numeric::indirect_type(op, &pointer.target)?;
                    }
                    let ty = &pointer.target;
                    let value = value
                        .for_storage_in(module, ty)
                        .map_err(|_| Fault::new("memory store type mismatch"))?;
                    let mut layout = crate::memory::layout(module, ty)?;
                    if let Some(alignment) = access_alignment {
                        layout.alignment = layout.alignment.min(alignment);
                    }
                    memory.write(&pointer, &layout, &value)?;
                }
                Op::BoxValue(ty) => {
                    let value = frame.pop()?.for_storage_in(module, ty)?;
                    if matches!(ty, Type::Union(_)) {
                        let object = Type::from_name("System.Object");
                        let value = match value {
                            Value::ObjectReference(mut value) => {
                                value.view = Some(object);
                                Value::ObjectReference(value)
                            }
                            Value::Function(mut value) => {
                                value.view = Some(object);
                                Value::Function(value)
                            }
                            Value::NullObjectReference(_) => Value::NullObjectReference(object),
                            _ => {
                                return Err(Fault::new(
                                    "union boxing requires a checked active value",
                                ));
                            }
                        };
                        frame.stack.push(value);
                        return Ok(None);
                    }
                    if module.is_object_reference_type(ty) && !matches!(value, Value::String(_)) {
                        frame
                            .stack
                            .push(value.for_storage_in(module, &Type::from_name("System.Object"))?);
                        return Ok(None);
                    }
                    // Intrinsic String uses the same Object handle materialization as castclass.
                    // Ordinary references above preserve identity without an extra allocation.
                    if heap.len() >= limits.heap_objects {
                        return Err(Fault::coded(
                            crate::FaultCode::HeapLimitExceeded,
                            "heap object limit exceeded",
                        ));
                    }
                    let index = heap.allocate(value)?;
                    frame
                        .stack
                        .push(Value::ObjectReference(crate::value::ObjectReference {
                            reference: heap.address(index)?,
                            view: Some(Type::Named("System.Object".into())),
                        }));
                }
                Op::HeapNew => {
                    if heap.len() >= limits.heap_objects {
                        return Err(Fault::coded(
                            crate::FaultCode::HeapLimitExceeded,
                            "heap object limit exceeded",
                        ));
                    }
                    let value = frame.pop()?;
                    let target = value.ty();
                    if matches!(&target, Type::ByRef(_) | Type::ReadOnlyByRef(_)) {
                        return Err(Fault::new(
                            "managed references cannot escape into heap storage",
                        ));
                    }
                    let index = heap.allocate(value)?;
                    frame.stack.push(Value::SlotReference(heap.address(index)?));
                }
                Op::Fault(message) => {
                    return Err(Fault::coded(crate::FaultCode::UserFault, message));
                }
            }
            Ok(None)
        };
        #[cfg(feature = "experimental-entry-tier")]
        let step = if let Some(body) = native_body {
            let mut result = Ok(None);
            body.step(pc, &mut |service| {
                #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
                crate::framework_facts::scalar_progress(0, 0, 1);
                if result.is_err() {
                    return 0;
                }
                match service {
                    crate::entry_tier::Service::Call(call) => {
                        result = execute(FrameService::Bound(call));
                    }
                    crate::entry_tier::Service::Instruction(instruction) => {
                        result = execute(FrameService::Instruction(instruction));
                    }
                    crate::entry_tier::Service::PopCondition => {
                        match execute(FrameService::PopCondition) {
                            Ok(Some(Value::Boolean(condition))) => return i64::from(condition),
                            Err(fault) => result = Err(fault),
                            _ => unreachable!(),
                        }
                    }
                }
                0
            });
            result
        } else {
            execute(FrameService::Instruction(op))
        };
        #[cfg(not(feature = "experimental-entry-tier"))]
        let step = execute(FrameService::Instruction(op));
        #[cfg(feature = "experimental-entry-tier")]
        if let Op::CallVirtual(target) = op {
            if step.is_ok() && frames.len() > depth_before_step {
                crate::entry_tier::dispatch(target, &frames.last().unwrap().function);
            }
        }
        // Async suspension cannot retain borrowed values. A synchronous host call
        // keeps these frames resident and publishes their roots below; detaching
        // the host thread from graph access does not end a managed borrow.
        // Conservatively treat every resident borrowed value as live at awaits.
        if suspension {
            for frame in frames.iter() {
                for slot in frame.args.iter().chain(&frame.locals) {
                    if let Some(value) = slot.borrow().inspect() {
                        value.check_suspension()?;
                    }
                }
                for value in frame.stack.iter() {
                    value.check_suspension()?;
                }
            }
        }
        if let Some(mut call) = host_call {
            if task_atomic::active(module, frames) {
                return Err(Fault::new("Task mutation cannot suspend for host I/O"));
            }
            let mut roots = execution_roots(
                frames,
                parked_activations,
                async_operations,
                scheduler,
                default_task_queue.as_ref(),
                invocation_result.as_ref(),
            );
            call.trace_roots(&mut roots);
            heap.publish(roots)?;
            call.prepare_join(scheduler)?;
            return Ok(InstructionProgress::HostCall(Box::new(call)));
        }
        // Keep the suspended startup frame on the ordinary traced frame stack.
        // Queue/host completion frames run above it on the same instruction budget.
        let step = if matches!(step, Ok(None))
            && matches!(op, Op::Return)
            && frames.last().is_some_and(|frame| frame.entry_drain_wait)
        {
            Ok(Some(Value::Void))
        } else {
            step
        };
        match step {
            Ok(Some(value)) => {
                *completion_boundary = Some(value);
                continue;
            }
            Err(mut fault) => {
                fault.function = Some(function.name.clone());
                fault.instruction = Some(pc);
                return Err(fault);
            }
            Ok(None) => {
                // Returning from a default-queue callback is a safe point to append
                // ready notifications: Post has no suspended mutation here. Never
                // inject into an arbitrary callback, collection operation or queue.
                if matches!(op, Op::Return) && task_queue::member(&function) != "Post" {
                    if let (Some(caller), Some(queue)) = (frames.last(), &default_task_queue) {
                        if task_queue::member(&caller.function) == "Drain"
                            && caller.function.instance
                            && caller.function.owner.as_ref() == Some(&queue.ty())
                            && caller.args.first().is_some_and(|slot| {
                                slot.borrow().get().is_ok_and(|value| value == *queue)
                            })
                            && matches!(caller.function.body.get(caller.trace_pc), Some(Op::Call(target) | Op::CallVirtual(target))
                        if target.name == "$Function.Invoke" && target.instance
                            && (target.owner.as_ref() == Some(&crate::assembler::parse_type("fn<Void>")?) || target.owner.as_ref() == Some(&crate::assembler::parse_type("fn<void>")?))
                            && target.parameters.is_empty())
                            && scheduler.poll(heap, queue)?
                        {
                            scheduler.install_ready(|destination, callback| {
                                let queue = destination.unwrap_or(queue);
                                frames.push(completion_notification_frame(
                                    module,
                                    queue.clone(),
                                    callback.clone(),
                                )?);
                                Ok(())
                            })?;
                        }
                    }
                }
            }
        }
        if frames.iter().any(|f| f.stack.len() > limits.stack) {
            return Err(Fault::coded(
                crate::FaultCode::EvaluationStackOverflow,
                "evaluation stack limit exceeded",
            ));
        }
    }
    if budget.remaining() == 0 {
        if let Some(frame) = frames.last_mut() {
            frame.trace_pc = frame.pc;
        }
        return Err(Fault::coded(
            crate::FaultCode::InstructionLimitExceeded,
            "instruction limit exceeded",
        ));
    }
    // Every continuation location is published before the driver releases access.
    heap.publish(execution_roots(
        frames,
        parked_activations,
        async_operations,
        scheduler,
        default_task_queue.as_ref(),
        invocation_result.as_ref(),
    ))?;
    Ok(InstructionProgress::Suspended)
}

fn source_point(
    function: &crate::metadata::Function,
    pc: usize,
) -> Option<&crate::metadata::SequencePoint> {
    function
        .sequence_points
        .iter()
        .rev()
        .find(|p| p.instruction <= pc)
}
fn debug_text(text: &str) -> String {
    text.chars()
        .take(256)
        .flat_map(char::escape_debug)
        .collect()
}
fn debug_value(
    module: &Module,
    frames: &[Frame],
    value: &Value,
    depth: usize,
    budget: &mut usize,
) -> crate::debugger::DebugValue {
    use crate::debugger::DebugValue;
    if *budget == 0 || depth >= 8 {
        return DebugValue {
            value: "…".into(),
            truncated: true,
            ..Default::default()
        };
    }
    *budget -= 1;
    let mut result = DebugValue {
        ty: debug_text(
            &crate::type_identity::signature_name(&value.ty())
                .unwrap_or_else(|_| "<unknown>".into()),
        ),
        ..Default::default()
    };
    match value {
        Value::NullObjectReference(_) => result.value = "null".into(),
        Value::ObjectReference(object) => {
            result.value = format!("object reference heap#{}", object.allocation_id());
        }
        Value::Function(binding) => {
            result.value = debug_text(&format!(
                "Function {}<{:?}>",
                binding
                    .target
                    .as_ref()
                    .map_or("<native>", |t| t.name.as_str()),
                binding.target.as_ref().map(|t| &t.generic_arguments)
            ));
            if let Some(receiver) = &binding.receiver {
                result.children.push((
                    "target".into(),
                    debug_value(module, frames, receiver, depth + 1, budget),
                ));
            }
        }
        Value::Object { ty, fields } => {
            result.value = format!("record ({} fields)", fields.len());
            let names = module.instantiated_fields(ty).unwrap_or_default();
            for (i, field) in fields.iter().take(64).enumerate() {
                result.children.push((
                    names
                        .get(i)
                        .map_or_else(|| i.to_string(), |f| debug_text(&f.name)),
                    debug_value(module, frames, field, depth + 1, budget),
                ));
            }
            result.truncated = fields.len() > 64;
        }
        Value::Array { elements, .. } => {
            result.value = format!("array length={}", elements.len());
            for (i, element) in elements.iter().take(64).enumerate() {
                result.children.push((
                    i.to_string(),
                    debug_value(module, frames, element, depth + 1, budget),
                ));
            }
            result.truncated = elements.len() > 64;
        }
        Value::Erased(payload) => {
            result.value = "erased value".into();
            result.children.push((
                "payload".into(),
                debug_value(module, frames, payload, depth + 1, budget),
            ));
        }
        Value::SlotReference(reference)
        | Value::SlotInterface {
            receiver: reference,
            ..
        } => {
            let root = if let Some(id) = reference.allocation_id() {
                format!("heap#{id}")
            } else {
                frames
                    .iter()
                    .enumerate()
                    .find_map(|(frame, f)| {
                        f.args
                            .iter()
                            .enumerate()
                            .find(|(_, c)| reference.addresses(c))
                            .map(|(i, _)| format!("frame#{frame}.arg#{i}"))
                            .or_else(|| {
                                f.locals
                                    .iter()
                                    .enumerate()
                                    .find(|(_, c)| reference.addresses(c))
                                    .map(|(i, _)| format!("frame#{frame}.local#{i}"))
                            })
                            .or_else(|| {
                                f.construction_storage
                                    .as_ref()
                                    .filter(|cell| reference.addresses(cell))
                                    .map(|_| format!("frame#{frame}.construction"))
                            })
                    })
                    .unwrap_or_else(|| "expired frame".into())
            };
            result.value = format!(
                "{}&{root} path={:?}{}",
                if reference.is_readonly() {
                    "readonly "
                } else {
                    ""
                },
                reference.debug_path(),
                if matches!(value, Value::SlotInterface { .. }) {
                    " (interface view)"
                } else {
                    ""
                }
            );
        }
        Value::Pointer(pointer)
        | Value::InterfaceRef {
            receiver: pointer, ..
        } => {
            result.value = if pointer.address == 0 {
                "null native pointer".into()
            } else {
                format!(
                    "native allocation={:?} offset={} (not dereferenced)",
                    pointer.allocation, pointer.offset
                )
            };
        }
        Value::RuntimeTypeHandle(handle) => result.value = debug_text(&handle.name),
        Value::Char(text) => {
            result.value = debug_text(text);
            result.truncated = text.chars().count() > 256;
        }
        Value::String(text) => {
            result.value = debug_text(text);
            result.truncated = text.chars().count() > 256;
        }
        _ => result.value = format!("{value:?}"),
    }
    result
}
fn debug_snapshot(
    module: &Module,
    frames: &[Frame],
    heap: &crate::ManagedHeap,
    memory: &crate::memory::SharedMemory,
    output: &[String],
    fault: bool,
) -> crate::debugger::DebugSnapshot {
    let mut snapshot = crate::debugger::DebugSnapshot::default();
    let mut budget = 8192;
    for (index, frame) in frames.iter().enumerate().rev().take(64) {
        let pc = if fault || index + 1 != frames.len() {
            frame.trace_pc
        } else {
            frame.pc
        };
        let slot = |cell: &crate::slots::Cell, budget: &mut usize| {
            // Release the storage lock before following references. A value can
            // lead back to this slot or to a concurrently inspected object.
            let (ty, value) = {
                let slot = cell.borrow();
                (slot.inspect_type().clone(), slot.inspect().cloned())
            };
            value.as_ref().map_or_else(
                || crate::debugger::DebugValue {
                    ty: debug_text(
                        &crate::type_identity::signature_name(&ty)
                            .unwrap_or_else(|_| "<unknown>".into()),
                    ),
                    value: "uninitialized".into(),
                    ..Default::default()
                },
                |v| debug_value(module, frames, v, 0, budget),
            )
        };
        let arguments = frame
            .args
            .iter()
            .enumerate()
            .take(128)
            .map(|(i, cell)| {
                let name = if i == 0 && frame.function.instance {
                    "this".into()
                } else {
                    frame
                        .function
                        .parameter_names
                        .get(i - usize::from(frame.function.instance))
                        .and_then(|n| n.clone())
                        .unwrap_or_else(|| format!("arg#{i}"))
                };
                (name, slot(cell, &mut budget))
            })
            .collect();
        let mut locals: Vec<_> = frame
            .locals
            .iter()
            .enumerate()
            .take(128)
            .map(|(i, cell)| {
                (
                    format!(
                        "local#{i} {}",
                        frame
                            .function
                            .local_names
                            .get(i)
                            .and_then(|n| n.as_deref())
                            .unwrap_or("")
                    ),
                    slot(cell, &mut budget),
                )
            })
            .collect();
        if let Some(storage) = &frame.construction_storage {
            locals.push(("<construction storage>".into(), slot(storage, &mut budget)));
        }
        snapshot.frames.push(crate::debugger::DebugFrame {
            index,
            function: frame.function.name.clone(),
            instruction: pc,
            operation: frame
                .function
                .body
                .get(pc)
                .map(|op| debug_text(&format!("{op:?}")))
                .unwrap_or_else(|| "<end>".into()),
            source: source_point(&frame.function, pc).cloned(),
            arguments,
            locals,
            evaluation_stack: frame
                .stack
                .iter()
                .take(128)
                .map(|v| debug_value(module, frames, v, 0, &mut budget))
                .collect(),
        });
        snapshot.truncated |=
            frame.args.len() > 128 || frame.locals.len() > 128 || frame.stack.len() > 128;
    }
    for (id, cell) in heap.debug_cells().take(256) {
        let value = cell.borrow().inspect().cloned();
        if let Some(value) = value {
            snapshot
                .heap
                .push((*id, debug_value(module, frames, &value, 0, &mut budget)));
        }
    }
    snapshot.native = memory.debug_allocations();
    snapshot.truncated |=
        frames.len() > 64 || heap.len() > 256 || memory.live_allocations() > 128 || budget == 0;
    let stats = heap.statistics();
    snapshot.gc = serde_json::json!({ "allocated": stats.allocated_objects, "live": stats.live_objects,
        "peak": stats.peak_objects, "collections": stats.collections, "reclaimed": stats.reclaimed_objects });
    snapshot.output = output
        .iter()
        .rev()
        .take(32)
        .rev()
        .map(|s| debug_text(s))
        .collect();
    snapshot
}

fn validate_attribute(
    module: &Module,
    attribute: &crate::metadata::CustomAttribute,
) -> Result<(), Fault> {
    let target = &attribute.constructor;
    let owner = target
        .owner
        .as_ref()
        .ok_or_else(|| Fault::new("attribute requires a constructor owner"))?;
    // Attribute metadata is closed even when attached to an open generic definition.
    record_fields(module, owner, 0)?;
    let name = match owner {
        Type::Named(name) => name,
        Type::Constructed { definition, .. } => definition,
        _ => return Err(Fault::new("attribute owner must be a record type")),
    };
    if !target.instance
        || target.parameters.len() != attribute.arguments.len()
        || target.name != format!("{name}..ctor")
    {
        return Err(Fault::new(
            "attribute requires an instance constructor and matching arguments",
        ));
    }
    use crate::metadata::AttributeArgument as A;
    fn matches_value(module: &Module, ty: &Type, argument: &A) -> bool {
        if let A::Type(value) = argument {
            return matches!(
                crate::reflection_source::name(module, ty),
                Some("System.Introspection.TypeInfo" | "System.Type")
            ) && check_type(value, module).is_ok()
                && !matches!(value, Type::ByRef(_) | Type::ReadOnlyByRef(_));
        }
        matches!(
            (ty, argument),
            (Type::String, A::String(_))
                | (Type::Int32, A::Int32(_))
                | (Type::Boolean, A::Boolean(_))
        ) || matches!(argument, A::Int32(_))
            && module
                .type_definition(ty)
                .and_then(|d| d.enum_info.as_ref())
                .is_some_and(|e| e.underlying == Type::Int32)
    }
    if attribute.arguments.len() > 256 || attribute.named_arguments.len() > 256 {
        return Err(Fault::new("attribute argument count exceeds limit"));
    }
    for (ty, argument) in target.parameters.iter().zip(&attribute.arguments) {
        if !matches_value(module, ty, argument) {
            return Err(Fault::new("unsupported or mismatched attribute argument"));
        }
    }
    let definition = module
        .type_definition(owner)
        .ok_or_else(|| Fault::new("missing attribute owner"))?;
    let mut names = std::collections::HashSet::new();
    for argument in &attribute.named_arguments {
        if argument.name.trim().is_empty()
            || argument.name.len() > 4096
            || argument.name.chars().any(char::is_control)
            || !names.insert(&argument.name)
        {
            return Err(Fault::new("invalid or duplicate named attribute argument"));
        }
        let valid = if argument.is_field {
            definition.fields.iter().enumerate().any(|(index, field)| {
                field.name == argument.name
                    && field.visibility == crate::metadata::Visibility::Public
                    && !definition
                        .origin
                        .as_ref()
                        .and_then(|o| o.field_readonly.get(index))
                        .copied()
                        .unwrap_or(false)
                    && matches_value(module, &field.ty, &argument.value)
            })
        } else {
            definition.properties.iter().any(|property| {
                property.name == argument.name
                    && property.instance
                    && property.parameters.is_empty()
                    && matches_value(module, &property.ty, &argument.value)
                    && property
                        .getter
                        .as_ref()
                        .and_then(|r| resolve(module, r).ok())
                        .is_some_and(|f| f.visibility == crate::metadata::Visibility::Public)
                    && property
                        .setter
                        .as_ref()
                        .and_then(|r| resolve(module, r).ok())
                        .is_some_and(|f| f.visibility == crate::metadata::Visibility::Public)
            })
        };
        if !valid {
            return Err(Fault::new("invalid named attribute member"));
        }
    }
    let constructor = resolve(module, target)?;
    if constructor.returns != Type::Void {
        return Err(Fault::new("attribute constructor must return Void"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "vm_suspension_tests.rs"]
mod suspension_tests;

#[cfg(test)]
#[path = "vm_task_atomic_tests.rs"]
mod task_atomic_tests;

#[cfg(test)]
#[path = "vm_linked_signature_tests.rs"]
mod linked_signature_tests;

#[cfg(test)]
mod declaring_identity_tests {
    use super::*;
    use crate::assembler::parse_function_ref;
    use crate::metadata::{FunctionImport, Instruction, MemberId};

    fn matched<'a>(m: &'a Module, r: &FunctionRef) -> Result<MethodView<'a>, Fault> {
        // Signature access uses ordinary load-set resolution. Check that view
        // independently of the source-scoped reference-origin lookup below.
        let full = resolve(m, r);
        let declaration = resolve_declaration(m, r);
        fn signature(
            f: &crate::metadata::Function,
        ) -> (&Option<MemberId>, &Option<Type>, &[Type], &Type) {
            (&f.definition, &f.owner, &f.parameters, &f.returns)
        }
        assert_eq!(
            full.as_ref().map(signature),
            declaration.as_deref().map(signature)
        );
        let control = resolve_from(m, r, &m.name);
        let projected = resolve_from_view::<true>(m, r, &m.name);
        assert_eq!(
            control.as_ref().map(|f| (&f.definition, &f.owner)),
            projected.as_ref().map(|f| (&f.definition, &f.owner))
        );
        projected
    }

    #[test]
    fn exact_definition_and_import_still_validate_before_selection() {
        let mut m =
            crate::assemble(".module Test\n.function Pick(Int32) -> Int32\nldarg 0\nret\n.end")
                .unwrap();
        m.revision = Some("1.0.0.0".into());
        m.functions[0].definition = None;
        m.normalize_definition_ids().unwrap();
        let mut r = parse_function_ref("Pick(Int32)").unwrap();
        let id = m.functions[0].definition.clone().unwrap();
        r.definition = Some(id.clone());
        r.import = Some(FunctionImport {
            module: m.name.clone(),
            revision: id.revision.clone().unwrap(),
            namespace: String::new(),
            returns: Type::Int32,
            no_result: Some(false),
        });
        assert!(matches!(matched(&m, &r).unwrap(), MethodView::Borrowed(_)));
        assert!(matches!(
            resolve_declaration(&m, &r).unwrap(),
            MethodView::Borrowed(_)
        ));
        r.import.as_mut().unwrap().returns = Type::Boolean;
        assert!(
            matched(&m, &r)
                .unwrap_err()
                .message
                .contains("unknown function overload")
        );
        r.import.as_mut().unwrap().returns = Type::Int32;
        r.import.as_mut().unwrap().namespace = "Other".into();
        assert!(matched(&m, &r).is_err());
        r.import = None;
        r.definition = Some(MemberId { index: 17, ..id });
        assert!(matched(&m, &r).is_err());
    }

    #[test]
    fn losing_candidate_body_fault_precedes_later_exact_match() {
        let mut m =
            crate::assemble(".module Test\n.function Pick(Int32) -> Int32\nldarg 0\nret\n.end")
                .unwrap();
        m.normalize_definition_ids().unwrap();
        let r = parse_function_ref("Pick(Int32)").unwrap();
        m.functions.push(m.functions[0].clone());
        m.functions[1].definition.as_mut().unwrap().index = 1;
        assert!(matched(&m, &r).unwrap_err().message.contains("ambiguous"));
        m.functions[0].parameters.clear();
        m.functions[0]
            .body
            .push(Instruction::LoadTypeToken(Type::MethodTypeParameter(0)));
        assert_eq!(
            matched(&m, &r).unwrap_err().message,
            "method parameter index outside arguments"
        );
        let mut explicit = r;
        explicit.definition = m.functions[0].definition.clone();
        assert_eq!(
            matched(&m, &explicit).unwrap_err().message,
            "method parameter index outside arguments"
        );
        explicit.definition = m.functions[1].definition.clone();
        assert!(matches!(
            matched(&m, &explicit).unwrap(),
            MethodView::Borrowed(_)
        ));
    }

    #[test]
    fn symbolic_internal_call_prefers_its_declaring_module() {
        let mut m =
            crate::assemble(".module Test\n.function Service(Int32) -> Int32\nldarg 0\nret\n.end")
                .unwrap();
        m.normalize_definition_ids().unwrap();
        m.functions[0].impl_flags = 4096;
        let local = m.functions[0].definition.clone().unwrap();
        let mut foreign = m.functions[0].clone();
        foreign.definition.as_mut().unwrap().module = "Other".into();
        m.functions.insert(0, foreign);
        let mut r = parse_function_ref("Service(Int32)").unwrap();
        assert_eq!(matched(&m, &r).unwrap().definition.as_ref(), Some(&local));
        r.definition = m.functions[0].definition.clone();
        assert_eq!(matched(&m, &r).unwrap().definition, r.definition);
    }

    #[test]
    fn generic_and_adapter_resolution_materialize_and_preserve_body_errors() {
        let mut m = crate::assemble(".module Test\n.type class abstract System.Object\n.end\n.function F<T>(arrayref<System.Object>) -> System.Object\n.constraint T func\nldarg 0\nldc.i4 0\nldelem System.Object\nret\n.end").unwrap();
        let f = &mut m.functions[0];
        f.function_type = Some(Type::MethodTypeParameter(0));
        f.boxed_arguments = Some(Type::Named("System.Object".into()));
        let r = parse_function_ref("F<fn<Int32,Int32>>(Int32)").unwrap();
        assert!(matches!(matched(&m, &r).unwrap(), MethodView::Owned(_)));
        assert!(matches!(
            resolve_declaration(&m, &r).unwrap(),
            MethodView::Owned(_)
        ));
        m.functions[0].body.push(Instruction::Branch(usize::MAX));
        assert_eq!(
            matched(&m, &r).unwrap_err().message,
            "invalid interop branch target"
        );
    }
}
