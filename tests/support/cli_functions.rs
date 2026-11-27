use neoclr::{
    Module,
    metadata::{FunctionImport, ModuleReference},
};
pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-functions/Functions.dll");
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-functions/Consumer.dll");
pub fn host(nested: bool) -> Module {
    let shape = "fn<Int32,Int32>";
    let signature = if nested {
        "fn<fn<Int32,Int32>,fn<Int32,Int32>>"
    } else {
        shape
    };
    let name = if nested { "ForwardNested" } else { "Forward" };
    let body = if nested {
        "function.bind fn<fn<Int32,Int32>,fn<Int32,Int32>> = Echo(fn<Int32,Int32>)\ncall External(fn<fn<Int32,Int32>,fn<Int32,Int32>>)\nfunction.bind fn<Int32,Int32> = Increment(Int32)\ncall instance fn<fn<Int32,Int32>,fn<Int32,Int32>>::Invoke(fn<Int32,Int32>)\nldc.i4 40\ncall instance fn<Int32,Int32>::Invoke(Int32)"
    } else {
        "function.bind fn<Int32,Int32> = Increment(Int32)\ncall External(fn<Int32,Int32>)\nldc.i4 40\ncall instance fn<Int32,Int32>::Invoke(Int32)"
    };
    let mut module = neoclr::assemble(&format!(".module FunctionHost\n.entry Main\n.function Increment(Int32) -> Int32\nldarg 0\nldc.i4 2\nadd\nret\n.end\n.function Echo(fn<Int32,Int32>) -> fn<Int32,Int32>\nldarg 0\nret\n.end\n.function External({signature}) -> {signature}\nldarg 0\nret\n.end\n.function Main() -> Int32\n{body}\nret\n.end")).unwrap();
    let result = neoclr::assembler::parse_type(signature).unwrap();
    for f in &mut module.functions {
        for op in &mut f.body {
            if let neoclr::metadata::Instruction::Call(target) = op {
                if target.name == "External" {
                    target.name = format!("Example.FunctionConsumer.{name}");
                    target.import = Some(FunctionImport {
                        no_result: None,
                        module: "Consumer".into(),
                        revision: "1.0.0.0".into(),
                        namespace: "Example.FunctionConsumer".into(),
                        returns: result.clone(),
                    });
                }
            }
        }
    }
    module.references = Some(vec![ModuleReference::Assembly {
        name: "Consumer".into(),
        revision: "1.0.0.0".into(),
        assembly: "Consumer, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    module
}
