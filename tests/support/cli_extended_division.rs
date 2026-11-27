use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-division/Division.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-division/native/Division.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, Result<i32, neoclr::FaultCode>)> {
    use neoclr::FaultCode::{ArithmeticOverflow, DivideByZero};
    vec![
        ("Divide", vec![84, 2], Ok(42)),
        ("Divide", vec![7, 3], Ok(2)),
        ("Divide", vec![-7, 3], Ok(-2)),
        ("Divide", vec![7, -3], Ok(-2)),
        ("Divide", vec![-7, -3], Ok(2)),
        ("Divide", vec![i32::MIN, 1], Ok(i32::MIN)),
        ("Remainder", vec![7, 3], Ok(1)),
        ("Remainder", vec![-7, 3], Ok(-1)),
        ("Remainder", vec![7, -3], Ok(1)),
        ("Remainder", vec![-7, -3], Ok(-1)),
        ("Remainder", vec![i32::MIN, 1], Ok(0)),
        ("Divide", vec![1, 0], Err(DivideByZero)),
        ("Remainder", vec![1, 0], Err(DivideByZero)),
        ("Divide", vec![i32::MIN, -1], Err(ArithmeticOverflow)),
        ("Remainder", vec![i32::MIN, -1], Err(ArithmeticOverflow)),
    ]
}
pub fn host(image: &[u8], name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module DivisionHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let parameters = vec!["Int32"; arguments.len()].join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Division.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Division".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Division".into(),
        returns: Type::Int32,
    });
    host.functions[0].body = arguments.iter().copied().map(Instruction::Int).collect();
    host.functions[0]
        .body
        .extend([Instruction::Call(target), Instruction::Return]);
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Division".into(),
        revision: "1.0.0.0".into(),
        assembly: "Division, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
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
                returns: Type::Int32,
            });
        }
    }
    host
}
