use neoclr::{
    Module,
    metadata::{FunctionImport, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-callbacks/Callbacks.dll");
pub fn host(nested: bool) -> Module {
    host_for(
        "Callbacks",
        "Example.CallbackConsumer",
        if nested { "RunNested" } else { "Run" },
    )
}
pub fn host_for(assembly: &str, namespace: &str, name: &str) -> Module {
    let mut module = neoclr::assemble(".module CallbackHost\n.entry Main\n.function External() -> Int32\nldc.i4 0\nret\n.end\n.function Main() -> Int32\ncall External()\nret\n.end").unwrap();
    for f in &mut module.functions {
        for op in &mut f.body {
            if let neoclr::metadata::Instruction::Call(target) = op {
                target.name = format!("{namespace}.{name}");
                target.import = Some(FunctionImport {
                    no_result: None,
                    module: assembly.into(),
                    revision: "1.0.0.0".into(),
                    namespace: namespace.into(),
                    returns: Type::Int32,
                });
            }
        }
    }
    module.references = Some(vec![ModuleReference::Assembly {
        name: assembly.into(),
        revision: "1.0.0.0".into(),
        assembly: format!("{assembly}, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null"),
    }]);
    module
}
