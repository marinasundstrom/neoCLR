#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-authoritative/tuple-library.dll");
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-authoritative/tuple-consumer.dll");
pub fn wrapper() -> Module {
    let mut app = neoclr::assemble(".module TupleHost\n.entry Main\n.function Main() -> Int32\n.local tuple<tuple<Int32,Int32>,Int32> result\nldc.i4 20\nldc.i4 22\nnewobj tuple<Int32,Int32>\nldc.i4 42\nnewobj tuple<tuple<Int32,Int32>,Int32>\nstloc result\nldloc result\nldfld 0\nldfld 0\nldloc result\nldfld 0\nldfld 1\nadd\nldloc result\nldfld 1\nadd\nret\n.end").unwrap();
    let ty = Type::Tuple(
        vec![
            Type::Tuple(vec![Type::Int32, Type::Int32].into()),
            Type::Int32,
        ]
        .into(),
    );
    let mut target = neoclr::assembler::parse_function_ref(
        "Example.App.Forward(tuple<tuple<Int32,Int32>,Int32>)",
    )
    .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "TupleConsumer".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.App".into(),
        returns: ty,
    });
    app.functions[0].body.insert(5, Instruction::Call(target));
    app.references = Some(vec![ModuleReference::Assembly {
        name: "TupleConsumer".into(),
        revision: "1.0.0.0".into(),
        assembly: "TupleConsumer, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    app
}
#[allow(dead_code)]
pub fn report() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../fixtures/cli-authoritative/tuple-report.json"
    ))
    .unwrap()
}
