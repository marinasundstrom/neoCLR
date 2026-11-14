#[path = "cli_extended.rs"]
mod tuple;
#[path = "cli_union.rs"]
mod union;
use neoclr::{Module, metadata::Instruction};
pub const TUPLE: &[u8] = include_bytes!("../fixtures/raven-extended-cli/TupleConsumer.dll");
pub const UNION: &[u8] = include_bytes!("../fixtures/raven-extended-cli/UnionConsumer.dll");
pub const TUPLE_LIBRARY: &[u8] = include_bytes!("../fixtures/cli-typespec/tuple-library.dll");
pub const UNION_LIBRARY: &[u8] = include_bytes!("../fixtures/cli-typespec/union-library.dll");

fn global(mut host: Module) -> Module {
    for f in &mut host.functions {
        for op in &mut f.body {
            if let Instruction::Call(target) = op {
                if let Some(import) = &mut target.import {
                    target.name = target.name.strip_prefix("Example.App.").unwrap().to_owned();
                    import.namespace.clear();
                }
            }
        }
    }
    host
}
pub fn tuple_host() -> Module {
    global(tuple::wrapper())
}
pub fn union_host(boolean: bool) -> Module {
    global(union::wrapper(boolean))
}
