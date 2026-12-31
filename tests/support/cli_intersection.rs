#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-authoritative/intersection-library.dll");

pub fn wrapper() -> Module {
    // Author against equivalent interfaces, then bind their definitions from the CLI library.
    let mut host = neoclr::assemble(
        r#"
.module IntersectionHost
.entry Main
.type class abstract System.Object
.end
.interface Example.ILeft
.end
.interface Example.IRight
.end
.type class Both
.implements Example.ILeft
.implements Example.IRight
.field Number Int32
.method instance .ctor(Int32 number) -> void
ldarg this
ldarg number
stfld Both::Number
ret
.end
.end
.function Main() -> Int32
.local Both original
.local Both result
ldc.i4 42
newobj instance Both::.ctor(Int32)
stloc original
ldloc original
castclass intersection<Example.ILeft,Example.IRight>
castclass Both
stloc result
ldloc original
ldloc result
ref.eq
brfalse bad
ldloc result
ldfld Both::Number
ret
bad:
ldc.i4 0
ret
.end
"#,
    )
    .unwrap();
    host.types.retain(|t| !t.name.starts_with("Example."));
    for ty in &mut host.types {
        ty.definition = None;
    }
    let mut target = neoclr::assembler::parse_function_ref(
        "Example.Views.Echo(intersection<Example.ILeft,Example.IRight>)",
    )
    .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "IntersectionLibrary".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Views".into(),
        returns: Type::Intersection(vec![
            Type::Named("Example.ILeft".into()),
            Type::Named("Example.IRight".into()),
        ]),
    });
    let main = host
        .functions
        .iter_mut()
        .find(|f| f.name == "Main")
        .unwrap();
    for op in &mut main.body {
        if let Instruction::BranchFalse(target) = op {
            *target += 1;
        }
    }
    main.body.insert(5, Instruction::Call(target));
    host.references = Some(vec![ModuleReference::Assembly {
        name: "IntersectionLibrary".into(),
        revision: "1.0.0.0".into(),
        assembly: "IntersectionLibrary, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null"
            .into(),
    }]);
    host
}
