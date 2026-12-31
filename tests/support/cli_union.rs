#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-authoritative/union-library.dll");
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-authoritative/union-consumer.dll");
pub fn wrapper(boolean: bool) -> Module {
    let body = if boolean {
        "ldc.bool true\nbox Boolean\ncastclass union<Boolean,Int32>\nstloc value\nldloc value\nunbox.any Boolean\nbrfalse bad\nldc.i4 42\nret\nbad:\nldc.i4 0\nret"
    } else {
        "ldc.i4 42\nbox Int32\ncastclass union<Boolean,Int32>\nstloc value\nldloc value\nunbox.any Int32\nret"
    };
    let mut host = neoclr::assemble(&format!(".module UnionHost\n.entry Main\n.type class abstract System.Object\n.end\n.function Main() -> Int32\n.local union<Boolean,Int32> value\n{body}\n.end")).unwrap();
    let mut target =
        neoclr::assembler::parse_function_ref("Example.App.ForwardUnion(union<Boolean,Int32>)")
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "UnionConsumer".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.App".into(),
        returns: Type::Union(vec![Type::Boolean, Type::Int32]),
    });
    for op in &mut host.functions[0].body {
        if let Instruction::BranchFalse(target) = op {
            *target += 1;
        }
    }
    host.functions[0].body.insert(3, Instruction::Call(target));
    host.references = Some(vec![ModuleReference::Assembly {
        name: "UnionConsumer".into(),
        revision: "1.0.0.0".into(),
        assembly: "UnionConsumer, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    host
}
