use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-bitwise/Bitwise.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, i32)> {
    vec![
        ("And", vec![63, 42], 42),
        ("Or", vec![32, 10], 42),
        ("Xor", vec![63, 21], 42),
        ("Complement", vec![-43], 42),
        ("And", vec![i32::MIN, -1], i32::MIN),
        ("Or", vec![i32::MIN, i32::MAX], -1),
        ("Xor", vec![i32::MIN, -1], i32::MAX),
        ("Complement", vec![0], -1),
        ("Complement", vec![-1], 0),
        ("Complement", vec![i32::MIN], i32::MAX),
    ]
}
pub fn host(name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module BitwiseHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let parameters = vec!["Int32"; arguments.len()].join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Bitwise.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Bitwise".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Bitwise".into(),
        returns: Type::Int32,
    });
    host.functions[0].body = arguments.iter().copied().map(Instruction::Int).collect();
    host.functions[0]
        .body
        .extend([Instruction::Call(target), Instruction::Return]);
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Bitwise".into(),
        revision: "1.0.0.0".into(),
        assembly: "Bitwise, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    host
}

// Convert only at the host boundary, keeping the imported method's Boolean
// signature and operands intact. This also makes native results explicit 0/1.
pub fn boolean_host(name: &str, left: bool, right: bool) -> Module {
    let mut host = host("And", &[0, 0]);
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Bitwise.{name}(Boolean,Boolean)"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Bitwise".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Bitwise".into(),
        returns: Type::Boolean,
    });
    let template = neoclr::assemble(".module Host\n.entry Main\n.function Main() -> Int32\nldc.bool true\nbrfalse no\nldc.i4 1\nret\nno:\nldc.i4 0\nret\n.end").unwrap();
    host.functions[0].body = template.functions[0].body.clone();
    host.functions[0].body.splice(
        0..1,
        [
            Instruction::Bool(left),
            Instruction::Bool(right),
            Instruction::Call(target),
        ],
    );
    // Branch targets in the template are instruction indices.
    if let Instruction::BranchFalse(target) = &mut host.functions[0].body[3] {
        *target += 2;
    }
    host
}
