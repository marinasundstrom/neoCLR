use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-booleans/Booleans.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-booleans/native/Booleans.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, bool)> {
    let mut cases = vec![("True", vec![], true), ("False", vec![], false)];
    for value in [0, 1] {
        cases.extend([
            ("Negate", vec![value], value == 0),
            ("WithLocal", vec![value], value != 0),
            ("WithCall", vec![value], value != 0),
            ("WithFalse", vec![value], value != 0),
        ]);
        for right in [0, 1] {
            cases.push(("Combine", vec![value, right], value != 0 && right != 0));
        }
    }
    for (left, right) in [(i32::MIN, i32::MAX), (42, 42), (i32::MAX, i32::MIN)] {
        cases.extend([
            ("NotEqual", vec![left, right], left != right),
            ("AtMost", vec![left, right], left <= right),
            ("AtLeast", vec![left, right], left >= right),
        ]);
    }
    cases
}
pub fn host(image: &[u8], name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module BooleansHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let boolean = !matches!(name, "NotEqual" | "AtMost" | "AtLeast");
    let parameters = vec![if boolean { "Boolean" } else { "Int32" }; arguments.len()].join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Booleans.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Booleans".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Booleans".into(),
        returns: Type::Boolean,
    });
    host.functions[0].body = arguments
        .iter()
        .copied()
        .map(|v| {
            if boolean {
                Instruction::Bool(v != 0)
            } else {
                Instruction::Int(v)
            }
        })
        .collect();
    host.functions[0].body.extend([
        Instruction::Call(target),
        Instruction::BranchFalse(arguments.len() + 4),
        Instruction::Int(1),
        Instruction::Return,
        Instruction::Int(0),
        Instruction::Return,
    ]);
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Booleans".into(),
        revision: "1.0.0.0".into(),
        assembly: "Booleans, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    if image.starts_with(b"NEOX") {
        let module = neoclr::metadata_container::decode_envelope(image).unwrap();
        let function = module
            .functions
            .iter()
            .find(|f| f.origin.as_ref().is_some_and(|origin| origin.name == name))
            .unwrap();
        let revision = module.revision.clone().unwrap();
        host.references = Some(vec![ModuleReference::Exact {
            name: module.name.clone(),
            revision: revision.clone(),
        }]);
        if let Instruction::Call(target) = &mut host.functions[0].body[arguments.len()] {
            target.name = function.name.clone();
            target.import = Some(FunctionImport {
                no_result: None,
                module: module.name,
                revision,
                namespace: function.namespace.clone(),
                returns: Type::Boolean,
            });
        }
    }
    host
}
