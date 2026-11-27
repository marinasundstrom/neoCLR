use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-shifts/Shifts.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-shifts/native/Shifts.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, i32)> {
    vec![
        ("Left", vec![21, 1], 42),
        ("Right", vec![84, 1], 42),
        ("Right", vec![-3, 1], -2),
        ("Left", vec![i32::MAX, 1], -2),
        ("Left", vec![i32::MIN, 1], 0),
        ("Left", vec![1, 31], i32::MIN),
        ("Right", vec![i32::MIN, 31], -1),
        ("Left", vec![42, 32], 42),
        ("Right", vec![-42, 32], -42),
        ("Left", vec![21, 33], 42),
        ("Right", vec![84, 33], 42),
        ("Left", vec![1, -1], i32::MIN),
        ("Right", vec![i32::MIN, -1], -1),
        ("Right", vec![-42, i32::MIN], -42),
    ]
}
pub fn host(image: &[u8], name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module ShiftsHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let parameters = vec!["Int32"; arguments.len()].join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Shifts.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Shifts".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Shifts".into(),
        returns: Type::Int32,
    });
    host.functions[0].body = arguments.iter().copied().map(Instruction::Int).collect();
    host.functions[0]
        .body
        .extend([Instruction::Call(target), Instruction::Return]);
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Shifts".into(),
        revision: "1.0.0.0".into(),
        assembly: "Shifts, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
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
