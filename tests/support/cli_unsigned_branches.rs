use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-unsigned-branches/Branches.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-unsigned-branches/native/Branches.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, Option<i32>)> {
    let mut cases = vec![];
    for (left, right) in [
        (-1, 0),
        (0, -1),
        (1, 1),
        (i32::MIN, i32::MAX),
        (i32::MAX, i32::MIN),
        (0, 0),
    ] {
        let (left, right) = (left as u32, right as u32);
        for (name, value) in [
            ("Eq", left == right),
            ("Ne", left != right),
            ("Lt", left < right),
            ("Le", left <= right),
            ("Gt", left > right),
            ("Ge", left >= right),
        ] {
            cases.push((
                name,
                vec![left as i32, right as i32],
                Some(i32::from(value)),
            ));
        }
    }
    cases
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
                "UInt32"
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
