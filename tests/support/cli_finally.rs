use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-finally/Cleanup.dll");
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-finally/Consumer.dll");
pub fn cases() -> Vec<(&'static str, i32, i32)> {
    [-1, 0, 1, 3]
        .into_iter()
        .flat_map(|i| {
            [
                ("Run", i, i + 10),
                ("Choose", i, if i == 0 { 17 } else { i + 10 }),
                ("Loop", i, i.max(0) + 10),
            ]
        })
        .collect()
}
pub fn host(name: &str, input: i32) -> Module {
    let mut host = neoclr::assemble(
        ".module FinallyHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.FinallyConsumer.Use{name}(Int32)"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Consumer".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.FinallyConsumer".into(),
        returns: Type::Int32,
    });
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Consumer".into(),
        revision: "1.0.0.0".into(),
        assembly: "Consumer, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    host.functions[0].body = vec![
        Instruction::Int(input),
        Instruction::Call(target),
        Instruction::Return,
    ];
    host
}

pub const AUTHORED_LIBRARY: &[u8] = include_bytes!("../fixtures/cli-finally-authored/Cleanup.dll");
pub const AUTHORED_CONSUMER: &[u8] =
    include_bytes!("../fixtures/cli-finally-authored/Consumer.dll");
