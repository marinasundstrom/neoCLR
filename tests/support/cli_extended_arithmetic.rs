use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-arithmetic/Arithmetic.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, i32)> {
    vec![
        ("Add", vec![20, 22], 42),
        ("Subtract", vec![50, 8], 42),
        ("Multiply", vec![6, 7], 42),
        ("Negate", vec![-42], 42),
        ("Add", vec![i32::MAX, 1], i32::MIN),
        ("Subtract", vec![i32::MIN, 1], i32::MAX),
        ("Multiply", vec![i32::MAX, 2], -2),
        ("Negate", vec![i32::MIN], i32::MIN),
    ]
}
pub fn host(name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module ArithmeticHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let parameters = vec!["Int32"; arguments.len()].join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Arithmetic.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Arithmetic".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Arithmetic".into(),
        returns: Type::Int32,
    });
    host.functions[0].body = arguments.iter().copied().map(Instruction::Int).collect();
    host.functions[0]
        .body
        .extend([Instruction::Call(target), Instruction::Return]);
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Arithmetic".into(),
        revision: "1.0.0.0".into(),
        assembly: "Arithmetic, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    host
}
