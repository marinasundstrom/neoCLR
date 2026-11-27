use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-branches/Branches.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-branches/native/Branches.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, Option<i32>)> {
    vec![
        ("Choose", vec![0], Some(7)),
        ("Choose", vec![1], Some(42)),
        ("Sum", vec![-1], Some(0)),
        ("Sum", vec![0], Some(0)),
        ("Sum", vec![1], Some(0)),
        ("Sum", vec![5], Some(10)),
        ("Sum", vec![10], Some(45)),
        ("Scan", vec![0], Some(0)),
        ("Scan", vec![3], Some(4)),
        ("Scan", vec![10], Some(8)),
        ("Select", vec![4, 9], Some(9)),
        ("Select", vec![9, 4], Some(9)),
        ("Select", vec![4, 4], Some(4)),
        ("Nested", vec![-1], Some(-1)),
        ("Nested", vec![0], Some(0)),
        ("Nested", vec![1], Some(1)),
        ("ShortAnd", vec![0, 0], Some(0)),
        ("ShortOr", vec![1, 0], Some(1)),
        ("ShortAnd", vec![1, 5], Some(1)),
        ("ShortAnd", vec![1, 10], Some(0)),
        ("ShortOr", vec![0, 5], Some(1)),
        ("ShortOr", vec![0, 10], Some(0)),
        ("ShortAnd", vec![1, 0], None),
        ("ShortOr", vec![0, 0], None),
    ]
}
pub fn host(image: &[u8], name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module BranchesHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let boolean_argument = matches!(name, "Choose" | "ShortAnd" | "ShortOr");
    let returns = if name.starts_with("Short") {
        Type::Boolean
    } else {
        Type::Int32
    };
    let parameters = (0..arguments.len())
        .map(|i| {
            if i == 0 && boolean_argument {
                "Boolean"
            } else {
                "Int32"
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Branches.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Branches".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Branches".into(),
        returns: returns.clone(),
    });
    host.functions[0].body = arguments.iter().copied().map(Instruction::Int).collect();
    host.functions[0]
        .body
        .extend([Instruction::Call(target), Instruction::Return]);
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Branches".into(),
        revision: "1.0.0.0".into(),
        assembly: "Branches, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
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
                returns: returns.clone(),
            });
        }
    }
    host
}
