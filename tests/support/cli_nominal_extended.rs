#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{
    Module,
    metadata::{ModuleReference, TypeDefId},
    metadata_container,
};
pub const IMAGE: &[u8] = include_bytes!("../fixtures/cli-nominal-extended/Contracts.dll");
pub fn images() -> [(&'static [u8], &'static str); 2] {
    [
        (IMAGE, "Example"),
        (
            include_bytes!("../fixtures/cli-nominal-extended/RavenNominal.dll"),
            "Example.NominalContracts",
        ),
    ]
}
pub fn context(image: &[u8]) -> (Module, Module, Module, TypeDefId) {
    let app = metadata_container::decode(image).unwrap();
    if app.references.as_ref().is_some_and(Vec::is_empty) {
        let (seed, core, root) = super::cli_nominal_fixture::context();
        return (app, seed, core, root);
    }
    let ModuleReference::Assembly {
        name,
        revision,
        assembly,
    } = &app.references.as_ref().unwrap()[0]
    else {
        panic!("core assembly required")
    };
    let (seed, mut core, _) = super::cli_nominal_fixture::context();
    core.name = name.clone();
    core.revision = Some(revision.clone());
    for ty in &mut core.types {
        ty.definition = None;
    }
    for function in &mut core.functions {
        function.definition = None;
    }
    core.assemblies[0].name = name.clone();
    core.assemblies[0].full_name = assembly.clone();
    let root = TypeDefId {
        module: name.clone(),
        revision: Some(revision.clone()),
        index: 0,
    };
    (app, seed, core, root)
}

pub fn with_tuple_caller(mut app: Module, namespace: &str) -> Module {
    let cell = format!("{namespace}.Cell");
    let pair = format!("{namespace}.Pair");
    let source = format!(
        r#"
.module TupleCaller
.type class {cell}
.field Number Int32
.method instance .ctor(Int32 value) -> void
ret
.end
.end
.type {pair}
.field Number Int32
.method instance byref .ctor(Int32 value) -> void
ret
.end
.end
.function {namespace}.Echo(tuple<{cell},{pair}> value) -> tuple<{cell},{pair}>
ldarg value
ret
.end
.function TupleMain() -> Int32
.local tuple<{cell},{pair}> original
.local tuple<{cell},{pair}> forwarded
ldc.i4 42
newobj instance {cell}::.ctor(Int32)
ldc.i4 17
newobj instance {pair}::.ctor(Int32)
newobj tuple<{cell},{pair}>
stloc original
ldloc original
call {namespace}.Echo(tuple<{cell},{pair}>)
stloc forwarded
ldloc original
ldfld 0
ldloc forwarded
ldfld 0
ref.eq
brfalse bad
ldloc forwarded
ldfld 1
ldfld 0
ldc.i4 17
ceq
brfalse bad
ldloc forwarded
ldfld 0
ldfld 0
ret
bad:
ldc.i4 0
ret
.end
"#
    );
    // Stubs provide names to the assembler only; persisted declarations and
    // constructors remain authoritative in the module used by both engines.
    let mut host = neoclr::assemble(&source).unwrap();
    host.functions.retain(|f| f.name == "TupleMain");
    for function in &mut host.functions {
        function.definition = None;
    }
    app.functions.extend(host.functions);
    app
}

/// Explicit test dependency matching the Raven reference assembly's public contract.
/// Its constructor must never run during metadata inspection or entry execution.
pub fn attribute_provider(app: &Module) -> Module {
    let reference = app
        .references
        .as_ref()
        .unwrap()
        .iter()
        .find(|r| r.name() == "AttributeDefinitions")
        .unwrap();
    let ModuleReference::Assembly {
        name,
        revision,
        assembly,
    } = reference
    else {
        panic!("assembly reference required")
    };
    let mut provider = neoclr::assemble(&format!(
        r#"
.module {name}
.revision {revision}
.references ()
.type class ModuleMarkerAttribute
.method instance .ctor(String message, Int32 code, Boolean enabled) -> void
fault "attribute constructor must not execute"
.end
.end
"#
    ))
    .unwrap();
    provider.assemblies.clear();
    provider.assemblies.push(serde_json::from_value(serde_json::json!({"name":name,"full_name":assembly,"modules":["AttributeDefinitions.dll"],"references":[]})).unwrap());
    provider
}

pub fn string_consumer(app: &Module) -> Module {
    let mut host = neoclr::assemble(
        ".module StringConsumer\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    host.references = Some(vec![ModuleReference::Name(app.name.clone())]);
    host.functions[0].body = vec![
        neoclr::metadata::Instruction::Call(neoclr::metadata::FunctionRef {
            name: "Text".into(),
            owner: None,
            instance: false,
            definition: None,
            generic_arguments: vec![],
            parameters: vec![],
            import: Some(neoclr::metadata::FunctionImport {
                no_result: None,
                module: app.name.clone(),
                revision: app.revision.clone().unwrap(),
                namespace: "".into(),
                returns: neoclr::metadata::Type::String,
            }),
        }),
        neoclr::metadata::Instruction::Call(
            neoclr::assembler::parse_function_ref("neoCLR.Runtime.StringByteCount(String)")
                .unwrap(),
        ),
        neoclr::metadata::Instruction::Return,
    ];
    host
}

pub fn string_seed() -> Module {
    neoclr::assemble(".module System\n.references ()\n.function neoCLR.Runtime.StringByteCount(String) -> Int32\n.methodimpl InternalCall\n.end").unwrap()
}

pub fn owned_root_context(image: &[u8]) -> (Module, Module, TypeDefId) {
    let app = metadata_container::decode(image).unwrap();
    let seed = neoclr::assembler::assemble(".module System\n.references ()\n").unwrap();
    let root = TypeDefId {
        module: app.name.clone(),
        revision: app.revision.clone(),
        index: app
            .types
            .iter()
            .position(|t| t.name == "System.Object")
            .unwrap() as u32,
    };
    (app, seed, root)
}

pub fn owned_root_consumer(app: &Module, namespace: &str) -> Module {
    let mut host = string_consumer(app);
    if let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[0] {
        call.name = if namespace.is_empty() {
            "RootValue".into()
        } else {
            format!("{namespace}.RootValue")
        };
        let import = call.import.as_mut().unwrap();
        import.namespace = namespace.into();
        import.returns = neoclr::metadata::Type::Int32;
    }
    host.functions[0].body.remove(1);
    host
}

pub fn grapheme_seed() -> Module {
    neoclr::assemble(".module System\n.references ()\n.function neoCLR.Runtime.CharFromString(String value) -> Char\n.methodimpl InternalCall\n.end\n.function neoCLR.Runtime.CharText(Char value) -> String\n.methodimpl InternalCall\n.end\n.function neoCLR.Runtime.StringByteCount(String value) -> Int32\n.methodimpl InternalCall\n.end").unwrap()
}

pub fn grapheme_consumer(app: &Module, namespace: &str) -> Module {
    let mut host = neoclr::assemble(".module GraphemeConsumer\n.entry Main\n.function Main() -> Int32\nldstr \"A\"\ncall neoCLR.Runtime.CharFromString(String)\nldstr \"é\"\ncall neoCLR.Runtime.CharFromString(String)\ncall GraphemeCopy(Char,Char)\ncall neoCLR.Runtime.CharText(Char)\ncall neoCLR.Runtime.StringByteCount(String)\nldc.i4 3\nceq\nbrfalse failed\nldc.i4 42\nret\nfailed:\nldc.i4 1\nret\n.end\n.function GraphemeCopy(Char first, Char second) -> Char\nldarg 1\nret\n.end").unwrap();
    host.functions.truncate(1);
    host.references = Some(vec![ModuleReference::Name(app.name.clone())]);
    if let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[4] {
        call.name = if namespace.is_empty() {
            "GraphemeCopy".into()
        } else {
            format!("{namespace}.GraphemeCopy")
        };
        call.import = Some(neoclr::metadata::FunctionImport {
            no_result: None,
            module: app.name.clone(),
            revision: app.revision.clone().unwrap(),
            namespace: namespace.into(),
            returns: neoclr::metadata::Type::Char,
        });
    } else {
        panic!("missing grapheme call");
    }
    host
}

pub fn imported_value_caller() -> Module {
    let mut host = neoclr::assemble(
        r#"
.module ImportedValueHost
.type Example.Payload
.field Number Int32
.method instance byref .ctor(Int32 value) -> void
ret
.end
.end
.function Forward(Example.Payload value) -> Example.Payload
ldarg value
ret
.end
.function ImportMain() -> Int32
ldc.i4 42
newobj instance Example.Payload::.ctor(Int32)
call Forward(Example.Payload)
ldfld 0
ret
.end
"#,
    )
    .unwrap();
    // Name-resolution stubs only; both actual definitions come from CLI images.
    host.types.clear();
    host.functions.retain(|f| f.name == "ImportMain");
    for function in &mut host.functions {
        function.definition = None;
    }
    host
}

pub fn imported_value_caller_for(name: &str, property: bool) -> Module {
    let mut host = imported_value_caller();
    for instruction in &mut host.functions[0].body {
        if let neoclr::metadata::Instruction::Call(call) = instruction {
            if call.name == "Forward" {
                call.name = name.into();
            }
        }
    }
    if property {
        use neoclr::metadata::{Instruction, Type};
        host.functions[0]
            .locals
            .push(Type::Named("Example.Payload".into()));
        host.functions[0].body.splice(
            3..4,
            [
                Instruction::Store(0),
                Instruction::LocalAddress(0),
                Instruction::Call(
                    neoclr::assembler::parse_function_ref("instance Example.Payload::get_Number()")
                        .unwrap(),
                ),
            ],
        );
    }
    host
}

pub fn imported_box_probes(probe: &str, object: neoclr::metadata::Type, boolean: bool) -> Module {
    use neoclr::metadata::Instruction as I;
    let mut host = imported_value_caller();
    let function = &mut host.functions[0];
    function.name = "ProbeMain".into();
    function.locals = vec![object.clone()];
    let mut call =
        neoclr::assembler::parse_function_ref(&format!("{probe}(System.Object)")).unwrap();
    call.parameters = vec![object.clone()];
    let mut body = vec![
        I::LocalAddress(0),
        I::InitializeObject(object.clone()),
        I::Load(0),
        I::Call(call.clone()),
    ];
    if !boolean {
        body.push(I::ReferenceIsNull);
    }
    let first = body.len();
    body.push(I::Branch(0));
    body.extend([
        I::String("wrong".into()),
        I::CastClass(object),
        I::Call(call),
    ]);
    if !boolean {
        body.push(I::ReferenceIsNull);
    }
    let second = body.len();
    body.push(I::Branch(0));
    body.extend([I::Int(42), I::Return]);
    let failed = body.len();
    body.extend([I::Int(0), I::Return]);
    for index in [first, second] {
        body[index] = if boolean {
            I::BranchTrue(failed)
        } else {
            I::BranchFalse(failed)
        };
    }
    function.body = body;
    host
}

pub fn imported_grapheme_consumer(app: &Module, namespace: &str) -> Module {
    let mut host = grapheme_consumer(app, namespace);
    if let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[4] {
        call.name = if namespace.is_empty() {
            "ImportedCopy".into()
        } else {
            format!("{namespace}.ImportedCopy")
        };
    }
    host
}

pub fn imported_grapheme_boxing_context(consumer: &[u8]) -> (Vec<Module>, Module, TypeDefId) {
    let root_image = include_bytes!("../fixtures/cli-imported-values/BoxingCore.dll").as_slice();
    let modules = metadata_container::decode_modules(&[consumer, root_image]).unwrap();
    let (_, _, root) = owned_root_context(root_image);
    (modules, grapheme_seed(), root)
}

pub fn generic_declaration_host(app: &Module, owner: &str, tuple: bool, arity: usize) -> Module {
    use neoclr::metadata::{FunctionImport, FunctionRef, Instruction, Type};
    let mut host = neoclr::assemble(if tuple {
        ".module GenericHost\n.entry Main\n.function Main() -> Int32\nldc.i4 42\nldc.i4 17\nnewobj tuple<Int32,Int32>\nret\n.end"
    } else {
        ".module GenericHost\n.entry Main\n.function Main() -> Int32\nldc.i4 42\nret\n.end"
    }).unwrap();
    host.functions[0].body.pop();
    let ty = if tuple {
        neoclr::assembler::parse_type("tuple<Int32,Int32>").unwrap()
    } else {
        Type::Int32
    };
    host.functions[0].body.push(Instruction::Call(FunctionRef {
        name: format!("Example.{owner}.Echo"),
        owner: Some(Type::Scoped {
            module: app.name.clone(),
            name: format!("Example.{owner}"),
            arguments: if arity == 1 {
                vec![ty.clone()]
            } else {
                vec![ty.clone(), Type::Boolean]
            },
        }),
        instance: false,
        definition: None,
        generic_arguments: vec![],
        parameters: vec![ty.clone()],
        import: Some(FunctionImport {
            no_result: None,
            module: app.name.clone(),
            revision: app.revision.clone().unwrap(),
            namespace: String::new(),
            returns: ty,
        }),
    }));
    if tuple {
        host.functions[0].body.push(Instruction::Field(0));
    }
    host.functions[0].body.push(Instruction::Return);
    host.references = Some(vec![ModuleReference::Assembly {
        name: app.name.clone(),
        revision: app.revision.clone().unwrap(),
        assembly: app.assemblies[0].full_name.clone(),
    }]);
    host
}

pub fn generic_storage_host(app: &Module) -> Module {
    use neoclr::metadata::{FunctionImport, Instruction, Type};
    let mut host = neoclr::assemble(".module GenericStorageHost\n.entry Main\n.type Example.Cell<T>\n.field Value T\n.method instance byref Get() -> T\nldarg this\nldfld 0\nret\n.end\n.end\n.function Main() -> Int32\n.local Example.Cell<Int32> cell\nldc.i4 42\nnewobj Example.Cell<Int32>\nstloc cell\nldloca cell\ncall instance Example.Cell<Int32>::Get()\nret\n.end").unwrap();
    host.types.clear();
    host.functions.retain(|f| f.name == "Main");
    host.functions[0].definition = None;
    let owner = Type::Scoped {
        module: app.name.clone(),
        name: "Example.Cell".into(),
        arguments: vec![Type::Int32],
    };
    host.functions[0].locals[0] = owner.clone();
    for op in &mut host.functions[0].body {
        match op {
            Instruction::New(ty) => *ty = owner.clone(),
            Instruction::Call(target) => {
                target.definition = None;
                target.owner = Some(owner.clone());
                target.import = Some(FunctionImport {
                    no_result: None,
                    module: app.name.clone(),
                    revision: app.revision.clone().unwrap(),
                    namespace: String::new(),
                    returns: Type::Int32,
                });
            }
            _ => (),
        }
    }
    host.references = Some(vec![ModuleReference::Assembly {
        name: app.name.clone(),
        revision: app.revision.clone().unwrap(),
        assembly: app.assemblies[0].full_name.clone(),
    }]);
    host
}

pub fn generic_both_arities_host(app: &Module) -> Module {
    let mut host = generic_declaration_host(app, "Identity", false, 1);
    let mut second = generic_declaration_host(app, "Identity", false, 2);
    host.functions[0].body.pop();
    second.functions[0].body.pop();
    host.functions[0].body.append(&mut second.functions[0].body);
    host.functions[0].body.extend([
        neoclr::metadata::Instruction::Add,
        neoclr::metadata::Instruction::Return,
    ]);
    host
}

/// Calls the actual extended CLI generic reset method with a non-default value.
pub fn generic_initialization_host(app: &Module, owner: &str, tuple: bool) -> Module {
    let mut host = generic_declaration_host(app, owner, tuple, 1);
    for op in &mut host.functions[0].body {
        if let neoclr::metadata::Instruction::Call(target) = op {
            target.name = format!("Example.{owner}.Reset");
        }
    }
    host
}

pub fn generic_reference_initialization_host(app: &Module, owner: &str) -> Module {
    use neoclr::metadata::{Instruction as I, Type};
    let mut host = generic_initialization_host(app, owner, false);
    let body = &mut host.functions[0].body;
    body[0] = I::String("previous value".into());
    if let I::Call(target) = &mut body[1] {
        if let Some(Type::Scoped { arguments, .. }) = &mut target.owner {
            arguments[0] = Type::String;
        }
        target.parameters = vec![Type::String];
        target.import.as_mut().unwrap().returns = Type::String;
    }
    body.pop();
    body.extend([
        I::ReferenceIsNull,
        I::BranchFalse(6),
        I::Int(0),
        I::Return,
        I::Int(1),
        I::Return,
    ]);
    host
}

pub fn generic_field_host(app: &Module, name: &str, tuple: bool) -> Module {
    use neoclr::metadata::{Instruction as I, Type};
    let mut host = generic_storage_host(app);
    let field_type = if tuple {
        neoclr::assembler::parse_type("tuple<Int32,Int32>").unwrap()
    } else {
        Type::Int32
    };
    let owner = Type::Scoped {
        module: app.name.clone(),
        name: format!("Example.{name}"),
        arguments: vec![field_type.clone()],
    };
    let mut get = host.functions[0]
        .body
        .iter()
        .find_map(|op| match op {
            I::Call(target) => Some(target.clone()),
            _ => None,
        })
        .unwrap();
    get.name = format!("Example.{name}.Get");
    get.owner = Some(owner.clone());
    get.import.as_mut().unwrap().returns = field_type.clone();
    let mut replace = get.clone();
    replace.name = format!("Example.{name}.Replace");
    replace.parameters = vec![field_type.clone()];
    let mut constructor = get.clone();
    constructor.name = format!("Example.{name}..ctor");
    constructor.parameters = vec![field_type.clone()];
    constructor.import.as_mut().unwrap().returns = Type::Void;
    let receiver = if name == "Cell" {
        I::LocalAddress(0)
    } else {
        I::Load(0)
    };
    host.functions[0].locals = vec![owner.clone()];
    let body = &mut host.functions[0].body;
    *body = vec![I::Int(17)];
    if tuple {
        body.extend([I::Int(19), I::New(field_type.clone())]);
    }
    body.extend([
        I::Construct(constructor),
        I::Store(0),
        receiver.clone(),
        I::Int(42),
    ]);
    if tuple {
        body.extend([I::Int(23), I::New(field_type)]);
    }
    body.extend([I::Call(replace), I::Pop, receiver, I::Call(get)]);
    if tuple {
        body.push(I::Field(0));
    }
    body.push(I::Return);
    host
}

pub fn generic_closed_field_host(app: &Module) -> Module {
    use neoclr::metadata::{Instruction as I, Type};
    let mut host = generic_field_host(app, "Identity", false);
    let mut target = host.functions[0]
        .body
        .iter()
        .rev()
        .find_map(|op| match op {
            I::Call(target) => Some(target.clone()),
            _ => None,
        })
        .unwrap();
    target.parameters = vec![host.functions[0].locals[0].clone()];
    target.instance = false;
    target.name = "Example.Probes.ReadClosed".into();
    target.owner = Some(Type::Scoped {
        module: app.name.clone(),
        name: "Example.Probes".into(),
        arguments: vec![],
    });
    let length = host.functions[0].body.len();
    host.functions[0].body[length - 2] = I::Call(target);
    host
}

pub fn generic_clear_field_host(app: &Module, name: &str, tuple: bool) -> Module {
    let mut host = generic_field_host(app, name, tuple);
    for op in host.functions[0].body.iter_mut().rev() {
        if let neoclr::metadata::Instruction::Call(target) = op {
            target.name = format!("Example.{name}.Clear");
            break;
        }
    }
    host
}

pub fn generic_call_tuple_host(app: &Module) -> Module {
    use neoclr::metadata::{FunctionImport, Instruction as I};
    let mut host = neoclr::assemble(".module TupleCallHost\n.entry Main\n.function Main() -> Int32\nldc.i4 42\nldc.i4 17\nnewobj tuple<Int32,Int32>\nldfld 0\nret\n.end").unwrap();
    host.functions[0].body.insert(
        3,
        I::Call(
            neoclr::assembler::parse_function_ref("Example.TupleRoundtrip(tuple<Int32,Int32>)")
                .unwrap(),
        ),
    );
    let tuple = neoclr::assembler::parse_type("tuple<Int32,Int32>").unwrap();
    for op in &mut host.functions[0].body {
        if let I::Call(target) = op {
            target.import = Some(FunctionImport {
                no_result: None,
                module: app.name.clone(),
                revision: app.revision.clone().unwrap(),
                namespace: "Example".into(),
                returns: tuple.clone(),
            });
        }
    }
    host.references = Some(vec![ModuleReference::Assembly {
        name: app.name.clone(),
        revision: app.revision.clone().unwrap(),
        assembly: app.assemblies[0].full_name.clone(),
    }]);
    host
}

/// Closed static-storage keys require primitive definition identities in the core.
/// The ordinary nominal fixture supplies only the Object/ValueType foundation.
pub fn static_storage_context(image: &[u8]) -> (Module, Module, Module, TypeDefId) {
    let (app, seed, mut core, root) = context(image);
    for (name, parent) in [
        ("System.Int32", "System.ValueType"),
        ("System.String", "System.Object"),
    ] {
        let mut ty = core.types[0].clone();
        ty.name = name.into();
        ty.is_reference_type = false;
        ty.representation = neoclr::metadata::Representation::Runtime;
        ty.is_abstract = false;
        ty.base = Some(neoclr::metadata::Type::Named(parent.into()));
        ty.origin = None;
        ty.definition = None;
        core.types.push(ty);
    }
    (app, seed, core, root)
}

pub fn static_root_context(image: &[u8]) -> (Module, Module, Module, Module, TypeDefId) {
    let root_image = include_bytes!("../fixtures/cli-nominal-extended/RavenObjectRoot.dll");
    let (root_module, seed, root) = owned_root_context(root_image);
    let mut modules = metadata_container::decode_modules(&[image, root_image]).unwrap();
    let app = modules.remove(0);
    let reference = app.references.as_ref().unwrap().iter().find(|reference| {
        matches!(reference, ModuleReference::Assembly { name, .. } if name == "NeoCLR.CoreProbe")
    }).unwrap();
    let ModuleReference::Assembly {
        name,
        revision,
        assembly,
    } = reference
    else {
        unreachable!()
    };
    let (_, mut core, _) = super::cli_nominal_fixture::context();
    core.name = name.clone();
    core.revision = Some(revision.clone());
    core.types.clear();
    core.functions.clear();
    core.assemblies[0].name = name.clone();
    core.assemblies[0].full_name = assembly.clone();
    (app, seed, core, root_module, root)
}

/// Supply the managed-array backing normally selected by the platform core.
/// Minimal nominal fixtures omit it because most CLI tests do not inspect array identity.
pub fn with_array_backing(mut core: Module) -> Module {
    let mut shape = neoclr::assemble(
        ".module ArrayBacking\n.type class ArrayStorage<T>\n.field private Storage arrayref<T>\n.end\n",
    ).unwrap().types.remove(0);
    let id = TypeDefId {
        module: core.name.clone(),
        revision: core.revision.clone(),
        index: core.types.len() as u32,
    };
    shape.definition = Some(id.clone());
    shape.origin = Some(serde_json::from_value(serde_json::json!({
        "assembly":core.assemblies[0].full_name,"module":core.assemblies[0].modules[0],"name":"ArrayStorage`1","token":33554433,
        "publicly_visible":true,"field_tokens":[67108865],"field_access":["Private"],"field_readonly":[false]
    })).unwrap());
    core.types.push(shape);
    core.assemblies[0].array_backing = Some(id);
    core
}

/// The bootstrap CLI reference owns nullable annotation markers. They are decoded
/// as metadata, so this consumer needs its assembly identity but no executable types.
pub fn nullable_annotation_scope() -> Module {
    let mut scope =
        neoclr::assemble(".module NeoCLR.CoreProbe\n.revision 0.0.0.0\n.references ()\n").unwrap();
    scope.assemblies.clear();
    scope.assemblies.push(
        serde_json::from_value(serde_json::json!({
            "name":"NeoCLR.CoreProbe",
            "full_name":"NeoCLR.CoreProbe, Version=0.0.0.0, Culture=neutral, PublicKeyToken=null",
            "modules":["annotation-scope"],"references":[]
        }))
        .unwrap(),
    );
    scope
}
