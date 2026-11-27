#[path = "cli_extended.rs"]
mod tuple;
use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-locals/TupleConsumer.dll");
pub const LIBRARY: &[u8] = tuple::LIBRARY;
pub fn host(answer: bool) -> Module {
    let mut host = tuple::wrapper();
    if answer {
        let mut target = neoclr::assembler::parse_function_ref("Example.App.Answer()").unwrap();
        target.import = Some(FunctionImport {
            no_result: None,
            module: "TupleConsumer".into(),
            revision: "1.0.0.0".into(),
            namespace: "Example.App".into(),
            returns: Type::Int32,
        });
        host.functions[0].locals.clear();
        host.functions[0].local_names.clear();
        host.functions[0].body = vec![Instruction::Call(target), Instruction::Return];
    }
    host
}
