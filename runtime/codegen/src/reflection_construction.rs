//! Explicit, source-identity-based retention for the bounded construction bridge.
use neoclr::metadata::{
    FunctionRef, Instruction as Op, MemberId, Representation, Type, TypeDefId, Visibility,
};
use serde_json::{Value, json};
type Error = Box<dyn std::error::Error>;

fn generic_constructor_owners(
    source: &neoclr::Module,
    declaration: &neoclr::metadata::TypeDef,
) -> Result<Vec<Type>, Error> {
    fn collect(ty: &Type, types: &mut Vec<Type>) {
        match ty {
            Type::Constructed { arguments, .. } => {
                if !types.contains(ty) {
                    types.push(ty.clone());
                }
                for argument in arguments {
                    collect(argument, types);
                }
            }
            Type::ArrayRef(t)
            | Type::Array(t)
            | Type::ByRef(t)
            | Type::ReadOnlyByRef(t)
            | Type::Ptr(t)
            | Type::InterfaceRef(t) => collect(t, types),
            Type::Tuple(parts) => {
                for part in parts.iter() {
                    collect(part, types);
                }
            }
            Type::Union(parts) | Type::Intersection(parts) => {
                for part in parts {
                    collect(part, types);
                }
            }
            Type::Function(f) => {
                for p in &f.parameters {
                    collect(p, types);
                }
                collect(&f.returns, types);
            }
            _ => (),
        }
    }
    let mut types = Vec::new();
    for f in &source.functions {
        for t in f
            .parameters
            .iter()
            .chain(f.locals.iter())
            .chain(std::iter::once(&f.returns))
            .chain(f.owner.iter())
        {
            collect(t, &mut types);
        }
        for op in &f.body {
            match op {
                Op::LoadTypeToken(t) => collect(t, &mut types),
                Op::Call(r)
                | Op::CallVirtual(r)
                | Op::Construct(r)
                | Op::BindFunction { target: r, .. } => {
                    for t in r
                        .generic_arguments
                        .iter()
                        .chain(r.parameters.iter())
                        .chain(r.owner.iter())
                    {
                        collect(t, &mut types);
                    }
                }
                _ => (),
            }
        }
    }
    // Type-valued attributes can be the sole reference to a closed constructor
    // owner. Discovery still requires explicit constructor retention on its
    // declaration; reading an attribute never grants construction by itself.
    for attribute in source
        .types
        .iter()
        .flat_map(|t| &t.custom_attributes)
        .chain(source.functions.iter().flat_map(|f| &f.custom_attributes))
    {
        for argument in attribute
            .arguments
            .iter()
            .chain(attribute.named_arguments.iter().map(|a| &a.value))
        {
            if let neoclr::metadata::AttributeArgument::Type(ty) = argument {
                collect(ty, &mut types);
            }
        }
    }
    // Retain closed implementations reached through their declared service views.
    // Assignability remains checked on the actual closed type during resolution.
    let mut services = vec![declaration.name.clone()];
    let mut next = 0;
    while next < services.len() {
        if let Some(d) = source.types.iter().find(|d| d.name == services[next]) {
            for ty in d.implements.iter().chain(d.base.iter()) {
                if let Some(name) = ty.definition_name()
                    && !services.iter().any(|n| n == name)
                {
                    services.push(name.into());
                }
            }
        }
        next += 1;
    }
    let mut owners = Vec::new();
    for ty in types {
        let Type::Constructed {
            definition,
            arguments,
        } = ty
        else {
            continue;
        };
        if !services.contains(&definition)
            || arguments.len() != declaration.generic_parameters.len()
        {
            continue;
        }
        let owner = Type::Constructed {
            definition: declaration.name.clone(),
            arguments,
        };
        let Ok(descriptor) = neoclr::native_metadata::describe_type(source, &owner) else {
            continue;
        };
        if neoclr::native_metadata::descriptor_shape(source, &descriptor, 24)
            .map_err(|e| e.to_string())?
        {
            continue;
        }
        let mut bound = neoclr::native_metadata::generic_definition(source, &descriptor)
            .map_err(|e| e.to_string())?;
        let mut valid = true;
        for (index, argument) in descriptor.generic_arguments.iter().enumerate() {
            match neoclr::native_metadata::apply_generic_argument(
                source,
                &bound,
                index as i32,
                argument,
            ) {
                Ok(value) => bound = value,
                Err(_) => {
                    valid = false;
                    break;
                }
            }
        }
        if valid && !owners.contains(&owner) {
            owners.push(owner);
        }
    }
    if owners.len() > 64 {
        return Err("generic constructor retention exceeds 64 closed owners".into());
    }
    Ok(owners)
}

pub fn bind(
    input: &mut neoclr::Module,
    source: &neoclr::Module,
    definitions: &[TypeDefId],
    methods: &[MemberId],
    config: &Value,
) -> Result<Value, Error> {
    bind_core(input, source, definitions, methods, config, false)
}

pub fn bind_empty(
    input: &mut neoclr::Module,
    source: &neoclr::Module,
    definitions: &[TypeDefId],
    methods: &[MemberId],
) -> Result<Value, Error> {
    bind_core(
        input,
        source,
        definitions,
        methods,
        &json!({"schemaVersion":8,"types":[],"moduleCatalogs":[],
            "moduleFunctions":[],"typeCatalogs":[],"methodTypes":[]}),
        true,
    )
}

fn bind_core(
    input: &mut neoclr::Module,
    source: &neoclr::Module,
    definitions: &[TypeDefId],
    methods: &[MemberId],
    config: &Value,
    allow_empty: bool,
) -> Result<Value, Error> {
    let config = config
        .as_object()
        .ok_or("reflection roots must be an object")?;
    let version = config
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if config.len()
        != if version == 9 {
            7
        } else if version >= 8 {
            6
        } else if version >= 6 {
            5
        } else if version == 5 {
            4
        } else if version >= 4 {
            3
        } else {
            2
        }
        || !matches!(version, 1..=9)
    {
        return Err("reflection roots require schemaVersion 1–3 and types, 4 with moduleCatalogs, 5 with moduleCatalogs and moduleFunctions, 6 additionally with typeCatalogs, 7 with field and constructor retention, 8 additionally with methodTypes, or 9 additionally with invokeMethodTypes".into());
    }
    let roots = config
        .get("types")
        .and_then(Value::as_array)
        .ok_or("reflection roots require types array")?;
    let mut catalogs = vec![];
    if version >= 4 {
        let requested = config
            .get("moduleCatalogs")
            .and_then(Value::as_array)
            .ok_or("moduleCatalogs must be an array of full assembly identities")?;
        if requested.len() > 64 {
            return Err("moduleCatalogs admits at most 64 assemblies".into());
        }
        for entry in requested {
            let identity = entry
                .as_str()
                .ok_or("moduleCatalogs requires String identities")?;
            if catalogs.contains(&identity) {
                return Err("duplicate module catalog identity".into());
            }
            neoclr::native_metadata::assembly_modules(source, identity)
                .map_err(|error| error.to_string())?;
            catalogs.push(identity);
        }
    }
    let mut type_catalogs = vec![];
    if version >= 6 {
        let requested = config
            .get("typeCatalogs")
            .and_then(Value::as_array)
            .ok_or("typeCatalogs must be an array of full assembly identities")?;
        if requested.len() > 64 {
            return Err("typeCatalogs admits at most 64 assemblies".into());
        }
        for entry in requested {
            let identity = entry
                .as_str()
                .ok_or("typeCatalogs requires String identities")?;
            if type_catalogs.contains(&identity) {
                return Err("duplicate type catalog identity".into());
            }
            neoclr::native_metadata::assembly_types(source, identity)
                .map_err(|error| error.to_string())?;
            type_catalogs.push(identity);
        }
    }
    let mut function_modules = vec![];
    if version >= 5 {
        let requested = config
            .get("moduleFunctions")
            .and_then(Value::as_array)
            .ok_or("moduleFunctions must be an array")?;
        if requested.len() > 64 {
            return Err("moduleFunctions admits at most 64 modules".into());
        }
        let mut seen = std::collections::HashSet::new();
        for entry in requested {
            let fields = entry
                .as_object()
                .ok_or("moduleFunctions entries must be objects")?;
            if fields.len() != 3 {
                return Err("moduleFunctions requires assembly, name and customAttributes".into());
            }
            let assembly = entry["assembly"]
                .as_str()
                .ok_or("moduleFunctions requires full assembly identity")?;
            let name = entry["name"]
                .as_str()
                .ok_or("moduleFunctions requires module name")?;
            entry["customAttributes"]
                .as_bool()
                .ok_or("moduleFunctions requires Boolean customAttributes")?;
            if !seen.insert((assembly, name)) {
                return Err("duplicate moduleFunctions scope".into());
            }
            // Validate exact ownership and catalog membership without executing or
            // selecting bodies. Signature recipe admission happens in the binder.
            neoclr::native_metadata::module_function_definitions(source, assembly, name)
                .map_err(|error| error.to_string())?;
            function_modules.push(entry.clone());
        }
    }
    let mut method_types = vec![];
    if version >= 8 {
        let requested = config
            .get("methodTypes")
            .and_then(Value::as_array)
            .ok_or("methodTypes must be an array of type definition identities")?;
        if requested.len() > 64 {
            return Err("methodTypes admits at most 64 declarations".into());
        }
        for entry in requested {
            let id: TypeDefId = serde_json::from_value(entry.clone())?;
            if !definitions.contains(&id) {
                return Err(
                    "methodTypes declaration is not in the explicit source load set".into(),
                );
            }
            if method_types.contains(&id) {
                return Err("duplicate methodTypes declaration".into());
            }
            method_types.push(id);
        }
    }
    let mut invoke_method_types = Vec::new();
    if version == 9 {
        for entry in config
            .get("invokeMethodTypes")
            .and_then(Value::as_array)
            .ok_or("invokeMethodTypes must be an array")?
        {
            let id: TypeDefId = serde_json::from_value(entry.clone())?;
            if !method_types.contains(&id) || invoke_method_types.contains(&id) {
                return Err(
                    "invokeMethodTypes requires unique owners retained by methodTypes".into(),
                );
            }
            invoke_method_types.push(id);
        }
    }
    if (!allow_empty
        && roots.is_empty()
        && catalogs.is_empty()
        && function_modules.is_empty()
        && type_catalogs.is_empty()
        && method_types.is_empty())
        || roots.len() > 64
    {
        return Err("reflection roots require one to 64 types, an explicit module catalog or a function scope".into());
    }
    let mut selected = vec![];
    let mut rows = vec![];
    for root in roots {
        let fields = root
            .as_object()
            .ok_or("reflection root must be an object")?;
        let field_count = match version {
            1 => 2,
            2 => 5,
            7..=9 => 10,
            _ => 6,
        };
        if fields.len() != field_count
            || !fields.contains_key("definition")
            || !fields.contains_key("construct")
            || (version >= 2
                && ["properties", "getters", "setters"]
                    .iter()
                    .any(|k| !fields.contains_key(*k)))
        {
            return Err("reflection root fields do not match the requested schema".into());
        }
        if version >= 3 && !fields.contains_key("customAttributes") {
            return Err("reflection root fields do not match the requested schema".into());
        }
        let custom_attributes = if version >= 3 {
            root["customAttributes"]
                .as_bool()
                .ok_or("customAttributes must be Boolean")?
        } else {
            false
        };
        let definition: TypeDefId = serde_json::from_value(root["definition"].clone())?;
        let construct = root["construct"]
            .as_bool()
            .ok_or("construct must be Boolean")?;
        let mut property_policy = [false; 3];
        if version >= 2 {
            for (i, key) in ["properties", "getters", "setters"].iter().enumerate() {
                property_policy[i] = root[*key]
                    .as_bool()
                    .ok_or("reflection property root policy must be Boolean")?;
            }
            if !property_policy[0] && (property_policy[1] || property_policy[2]) {
                return Err("reflection accessor roots require property metadata".into());
            }
        }
        let mut field_policy = [false; 4];
        if version >= 7 {
            for (i, key) in ["fields", "fieldGetters", "fieldSetters", "constructors"]
                .iter()
                .enumerate()
            {
                field_policy[i] = root[*key]
                    .as_bool()
                    .ok_or("field/constructor retention requires Boolean policies")?;
            }
            if !field_policy[0] && (field_policy[1] || field_policy[2]) {
                return Err("field access requires field metadata".into());
            }
        }
        let index = definitions
            .iter()
            .position(|d| *d == definition)
            .ok_or("reflection root definition is not in the explicit source load set")?;
        if rows
            .iter()
            .any(|r: &Value| r["definition"] == root["definition"])
        {
            return Err("duplicate reflection root definition".into());
        }
        let ty = &source.types[index];
        if !ty.generic_parameters.is_empty() {
            // Declaration metadata is independent of executable closed storage.
            // In particular, union case descriptors must not grant activation.
            if custom_attributes
                && !construct
                && !field_policy.iter().any(|v| *v)
                && !property_policy.iter().any(|v| *v)
            {
                rows.push(
                    json!({"definition":definition,"sourceName":ty.name,"construct":false,
                    "fields":false,"fieldGetters":false,"fieldSetters":false,"constructors":false,
                    "customAttributes":true,"properties":false,"getters":false,"setters":false,
                    "checkStatus":2,"constructor":null,
                    "policy":"explicit generic declaration metadata only; no executable access"}),
                );
                continue;
            }
            if !field_policy[3]
                || field_policy[..3].iter().any(|v| *v)
                || property_policy.iter().any(|v| *v)
                || custom_attributes
            {
                return Err(
                    "generic roots currently support exact constructor retention only".into(),
                );
            }
            let owners = generic_constructor_owners(source, ty)?;
            rows.push(json!({"definition":definition,"sourceName":ty.name,"construct":construct,
                "fields":false,"fieldGetters":false,"fieldSetters":false,"constructors":true,
                "customAttributes":false,"properties":false,"getters":false,"setters":false,
                "constructorOwners":owners,"checkStatus":2,"constructor":null,
                "policy":"explicit generic declaration; closed constructor owners observed through signatures and type-valued attributes"}));
            continue;
        }
        let owner = Type::from_name(&ty.name);
        let candidates: Vec<_> = source
            .functions
            .iter()
            .enumerate()
            .filter(|(i, f)| {
                f.owner.as_ref() == Some(&owner)
                    && f.instance
                    && f.name.ends_with("..ctor")
                    && f.parameters.is_empty()
                    && methods[*i].module == definition.module
                    && methods[*i].revision == definition.revision
            })
            .map(|(i, _)| i)
            .collect();
        let mut status = 0;
        let mut target = None;
        if !ty.is_reference_type || ty.representation != Representation::Record || ty.is_abstract {
            status = 2;
        } else if candidates.len() != 1 {
            status = 4;
        } else {
            let index = candidates[0];
            let f = &source.functions[index];
            if ty.visibility != Visibility::Public
                || f.visibility != Visibility::Public
                || ty
                    .origin
                    .as_ref()
                    .is_some_and(|o| o.publicly_visible != Some(true))
                || f.origin.as_ref().is_some_and(|o| {
                    o.member_access != Some(neoclr::metadata_origin::SourceAccess::Public)
                })
            {
                status = 3;
            } else {
                if !f.no_result
                    || f.returns != Type::Void
                    || f.receiver_byref
                    || f.receiver_readonly
                    || f.is_internal_call()
                    || f.pinvoke.is_some()
                    || !f.generic_parameters.is_empty()
                {
                    return Err("retained constructor has an unsupported native contract".into());
                }
                let lowered = &input.functions[index];
                target = Some(FunctionRef {
                    import: None,
                    definition: lowered.definition.clone(),
                    name: lowered.name.clone(),
                    owner: lowered.owner.clone(),
                    instance: true,
                    generic_arguments: vec![],
                    parameters: vec![],
                });
            }
        }
        rows.push(json!({"definition":definition,"sourceName":ty.name,"construct":construct,
            "fields":field_policy[0],"fieldGetters":field_policy[1],"fieldSetters":field_policy[2],"constructors":field_policy[3],
            "customAttributes":custom_attributes,"properties":property_policy[0],"getters":property_policy[1],"setters":property_policy[2],
            "checkStatus":status,"constructor":target.as_ref().and_then(|_| candidates.first()).map(|i| &methods[*i]),
            "policy":"explicit source identity; metadata check does not retain constructor body unless invocation is requested"}));
        selected.push((index, construct, status, target));
    }
    for f in &mut input.functions {
        let check = f.name == "neoCLR.Runtime.ReflectionConstructionCheck";
        if !check && f.name != "neoCLR.Runtime.ReflectionConstruct" {
            continue;
        }
        let returns = if check {
            Type::Int32
        } else {
            Type::Named("System.Object".into())
        };
        if f.owner.is_some()
            || f.instance
            || f.parameters != vec![Type::RuntimeTypeHandle]
            || f.returns != returns
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(
                "native construction requires the exact reserved InternalCall contract".into(),
            );
        }
        f.impl_flags = 0;
        let mut body = vec![];
        for (index, construct, status, target) in &selected {
            let branch = body.len() + 3;
            body.extend([
                Op::Arg(0),
                Op::LoadTypeToken(Type::from_name(&source.types[*index].name)),
                Op::Equal,
                Op::BranchFalse(0),
            ]);
            if check {
                body.extend([Op::Int(*status), Op::Return]);
            } else if *status != 0 {
                let reason = match status {
                    2 => "UnsupportedType",
                    3 => "AccessDenied",
                    _ => "MissingConstructor",
                };
                body.push(Op::Fault(format!(
                    "reflection construction rejected: {reason}"
                )));
            } else if *construct {
                body.extend([
                    Op::Construct(target.clone().unwrap()),
                    Op::CastClass(Type::Named("System.Object".into())),
                    Op::Return,
                ]);
            } else {
                body.push(Op::Fault(
                    "native reflection constructor invocation was not retained".into(),
                ));
            }
            body[branch] = Op::BranchFalse(body.len());
        }
        body.push(Op::Fault(
            "native reflection type metadata was not retained; configure --reflection-roots".into(),
        ));
        f.body = body;
    }
    let mut result = json!({"schemaVersion":version,"types":rows});
    if version >= 4 {
        result["moduleCatalogs"] = json!(catalogs);
    }
    if version >= 5 {
        result["moduleFunctions"] = json!(function_modules);
    }
    if version >= 6 {
        result["typeCatalogs"] = json!(type_catalogs);
    }
    if version >= 8 {
        result["methodTypes"] = json!(method_types);
    }
    if version == 9 {
        result["invokeMethodTypes"] = json!(invoke_method_types);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_declaration_attributes_do_not_grant_activation_or_payload_access() {
        let source = neoclr::assemble(".module GenericMetadata\n.type Item<T>\n.end\n").unwrap();
        let definition = source.types[0].definition.clone().unwrap();
        let policy = json!({"schemaVersion":8,"types":[{"definition":definition,
            "construct":false,"constructors":false,"properties":false,"getters":false,"setters":false,
            "customAttributes":true,"fields":false,"fieldGetters":false,"fieldSetters":false}],
            "moduleCatalogs":[],"moduleFunctions":[],"typeCatalogs":[],"methodTypes":[]});
        let result = bind(
            &mut source.clone(),
            &source,
            std::slice::from_ref(&definition),
            &[],
            &policy,
        )
        .unwrap();
        assert_eq!(result["types"][0]["customAttributes"], true);
        assert_eq!(result["types"][0]["constructors"], false);
        for capability in ["construct", "constructors", "properties", "fields"] {
            let mut invalid = policy.clone();
            invalid["types"][0][capability] = json!(true);
            assert!(
                bind(
                    &mut source.clone(),
                    &source,
                    std::slice::from_ref(&definition),
                    &[],
                    &invalid
                )
                .is_err()
            );
        }
    }

    #[test]
    fn method_retention_is_descriptive_and_accepts_generic_definitions() {
        let source = neoclr::assemble(".module Methods\n.type Owner<T>\n.end\n").unwrap();
        let id = source.types[0].definition.clone().unwrap();
        let policy = json!({"schemaVersion":8,"types":[],"moduleCatalogs":[],
            "moduleFunctions":[],"typeCatalogs":[],"methodTypes":[id]});
        let mut input = source.clone();
        let result = bind(&mut input, &source, &[id.clone()], &[], &policy).unwrap();
        assert_eq!(result["types"], json!([]));
        assert_eq!(result["methodTypes"], json!([id]));
        assert_eq!(input.functions.len(), source.functions.len());
        let mut invalid = policy.clone();
        invalid["methodTypes"] = json!([id, id]);
        assert!(
            bind(&mut input, &source, &[id.clone()], &[], &invalid)
                .unwrap_err()
                .to_string()
                .contains("duplicate")
        );
        assert!(
            bind(&mut input, &source, &[], &[], &policy)
                .unwrap_err()
                .to_string()
                .contains("load set")
        );
        invalid["methodTypes"] = json!(true);
        assert!(bind(&mut input, &source, &[id], &[], &invalid).is_err());
    }

    #[test]
    fn method_execution_requires_unique_inspectable_owners() {
        let source = neoclr::assemble(".module Methods\n.type Owner\n.end\n").unwrap();
        let id = source.types[0].definition.clone().unwrap();
        let mut policy = json!({"schemaVersion":9, "types":[], "moduleCatalogs":[],
            "moduleFunctions":[], "typeCatalogs":[], "methodTypes":[], "invokeMethodTypes":[id]});
        let bind_policy = |policy: &Value| {
            bind(
                &mut source.clone(),
                &source,
                std::slice::from_ref(&id),
                &[],
                policy,
            )
        };
        assert!(bind_policy(&policy).is_err());
        policy["methodTypes"] = json!([id]);
        assert_eq!(
            bind_policy(&policy).unwrap()["invokeMethodTypes"],
            json!([id])
        );
        policy["invokeMethodTypes"] = json!([id, id]);
        assert!(bind_policy(&policy).is_err());
    }

    #[test]
    fn field_retention_requires_explicit_metadata_and_boolean_policies() {
        let source = neoclr::assemble(".module Fields\n.type Item\n.end\n").unwrap();
        let definition = TypeDefId {
            module: "Fields".into(),
            revision: None,
            index: 0,
        };
        let valid = json!({"schemaVersion":7,"types":[{
            "definition":definition,"construct":false,"properties":false,"getters":false,"setters":false,
            "customAttributes":false,"fields":true,"fieldGetters":true,"fieldSetters":false,"constructors":true
        }],"moduleCatalogs":[],"moduleFunctions":[],"typeCatalogs":[]});
        let result = bind(
            &mut source.clone(),
            &source,
            std::slice::from_ref(&definition),
            &[],
            &valid,
        )
        .unwrap();
        assert_eq!(result["types"][0]["fields"], true);
        for key in ["fields", "fieldGetters", "fieldSetters", "constructors"] {
            let mut invalid = valid.clone();
            invalid["types"][0][key] = json!("true");
            assert!(
                bind(
                    &mut source.clone(),
                    &source,
                    std::slice::from_ref(&definition),
                    &[],
                    &invalid
                )
                .is_err()
            );
        }
        let mut invalid = valid;
        invalid["types"][0]["fields"] = json!(false);
        assert!(bind(&mut source.clone(), &source, &[definition], &[], &invalid).is_err());
    }

    #[test]
    fn type_catalog_retention_is_explicit_and_does_not_select_layouts() {
        let mut source =
            neoclr::assemble(".module Catalog\n.interface Producer<T>\n.end\n").unwrap();
        source.assemblies = serde_json::from_value(json!([
            {"name":"One","full_name":"One","modules":["Catalog"],"references":[],
             "declaration_modules":{"version":1,"names":[""]}}
        ]))
        .unwrap();
        let valid = json!({"schemaVersion":6,"types":[],"moduleCatalogs":[],"moduleFunctions":[],"typeCatalogs":["One"]});
        let mut input = source.clone();
        let result = bind(&mut input, &source, &[], &[], &valid).unwrap();
        assert_eq!(result["typeCatalogs"], json!(["One"]));
        assert_eq!(result["types"], json!([]));
        assert_eq!(
            serde_json::to_value(input).unwrap(),
            serde_json::to_value(&source).unwrap()
        );
        for value in [
            json!([]),
            json!(["Missing"]),
            json!(["One", "One"]),
            json!([3]),
            json!(false),
        ] {
            let mut invalid = valid.clone();
            invalid["typeCatalogs"] = value;
            assert!(bind(&mut source.clone(), &source, &[], &[], &invalid).is_err());
        }
        let mut invalid = valid;
        invalid["schemaVersion"] = json!(5);
        assert!(bind(&mut source.clone(), &source, &[], &[], &invalid).is_err());
    }

    #[test]
    fn function_retention_requires_exact_module_scope_and_attribute_policy() {
        let mut source = neoclr::assemble(
            ".module Functions\n.function Probe() -> Int32\nldc.i4 1\nret\n.end\n",
        )
        .unwrap();
        source.assemblies = serde_json::from_value(json!([
            {"name":"One","full_name":"One","modules":["Functions"],"references":[],
             "declaration_modules":{"version":1,"names":["", "Empty"]}},
            {"name":"Two","full_name":"Two","modules":["Other"],"references":[],
             "declaration_modules":{"version":1,"names":[""]}}
        ]))
        .unwrap();
        let valid = json!({"schemaVersion":5,"types":[],"moduleCatalogs":[],"moduleFunctions":[
            {"assembly":"One","name":"","customAttributes":true},
            {"assembly":"One","name":"Empty","customAttributes":false},
            {"assembly":"Two","name":"","customAttributes":false}
        ]});
        let result = bind(&mut source.clone(), &source, &[], &[], &valid).unwrap();
        assert_eq!(result["moduleFunctions"], valid["moduleFunctions"]);
        assert_eq!(result["moduleCatalogs"], json!([]));
        for rows in [
            json!([]),
            json!([{"assembly":"Missing","name":"","customAttributes":false}]),
            json!([{"assembly":"One","name":"Missing","customAttributes":false}]),
            json!([{"assembly":"One","name":"","customAttributes":"true"}]),
            json!([{"assembly":"One","name":""}]),
            json!([
                valid["moduleFunctions"][0].clone(),
                valid["moduleFunctions"][0].clone()
            ]),
            json!(true),
        ] {
            let mut config = valid.clone();
            config["moduleFunctions"] = rows;
            assert!(bind(&mut source.clone(), &source, &[], &[], &config).is_err());
        }
        let mut config = valid.clone();
        config["unexpected"] = json!(true);
        assert!(bind(&mut source.clone(), &source, &[], &[], &config).is_err());
    }

    #[test]
    fn module_catalogs_require_explicit_scoped_metadata_without_type_roots() {
        let mut source = neoclr::assemble(".module Catalog\n").unwrap();
        source.assemblies = serde_json::from_value(json!([
            {"name":"One","full_name":"One, Version=1.0.0.0","modules":["One.dll"],"references":[],
             "declaration_modules":{"version":1,"names":["Example","Example.Empty"]}},
            {"name":"Two","full_name":"Two","modules":["Two.dll"],"references":[],
             "declaration_modules":{"version":1,"names":[]}},
            {"name":"Legacy","full_name":"Legacy","modules":["Legacy.dll"],"references":[]}
        ]))
        .unwrap();
        let valid =
            json!({"schemaVersion":4,"types":[],"moduleCatalogs":["One, Version=1.0.0.0","Two"]});
        let result = bind(&mut source.clone(), &source, &[], &[], &valid).unwrap();
        assert_eq!(result["moduleCatalogs"], valid["moduleCatalogs"]);
        assert_eq!(result["types"], json!([]));
        for catalogs in [
            json!([]),
            json!(["One"]),
            json!(["Missing"]),
            json!(["Legacy"]),
            json!(["Two", "Two"]),
            json!([7]),
            json!(true),
        ] {
            let mut config = valid.clone();
            config["moduleCatalogs"] = catalogs;
            assert!(bind(&mut source.clone(), &source, &[], &[], &config).is_err());
        }
        let mut config = valid.clone();
        config["schemaVersion"] = json!(3);
        assert!(bind(&mut source.clone(), &source, &[], &[], &config).is_err());
        config = valid.clone();
        config["unexpected"] = json!(true);
        assert!(bind(&mut source.clone(), &source, &[], &[], &config).is_err());
        config = valid;
        config.as_object_mut().unwrap().remove("moduleCatalogs");
        assert!(bind(&mut source.clone(), &source, &[], &[], &config).is_err());
    }

    #[test]
    fn attributes_require_an_explicit_boolean_policy_without_constructor_roots() {
        let source = neoclr::assemble(".module Retention\n.type class Model\n.end\n").unwrap();
        let definitions = vec![source.types[0].definition.clone().unwrap()];
        let mut config = json!({"schemaVersion":3,"types":[{"definition":definitions[0],
            "construct":false,"properties":false,"getters":false,"setters":false,"customAttributes":true}]});
        let result = bind(&mut source.clone(), &source, &definitions, &[], &config).unwrap();
        assert_eq!(result["types"][0]["customAttributes"], true);
        assert_eq!(result["types"][0]["construct"], false);
        assert!(result["types"][0]["constructor"].is_null());
        config["types"][0]["customAttributes"] = json!(1);
        assert!(
            bind(&mut source.clone(), &source, &definitions, &[], &config)
                .unwrap_err()
                .to_string()
                .contains("must be Boolean")
        );
        config["types"][0]
            .as_object_mut()
            .unwrap()
            .remove("customAttributes");
        assert!(bind(&mut source.clone(), &source, &definitions, &[], &config).is_err());
        config["schemaVersion"] = json!(2);
        let result = bind(&mut source.clone(), &source, &definitions, &[], &config).unwrap();
        assert_eq!(result["types"][0]["customAttributes"], false);
    }
}
