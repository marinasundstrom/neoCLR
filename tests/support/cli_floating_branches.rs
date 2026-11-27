use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-floating-branches/Branches.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-floating-branches/native/Branches.dll");
pub fn cases() -> Vec<(&'static str, Vec<f64>, Option<i32>)> {
    let mut cases = vec![];
    for (left, right) in [
        (f64::NAN, 0.0),
        (0.0, f64::NAN),
        (f64::NAN, f64::NAN),
        (0.0, -0.0),
        (f64::NEG_INFINITY, f64::INFINITY),
        (1.0, 1.0),
        (-1.0, 0.0),
        (f64::INFINITY, 1.0),
    ] {
        let result = i32::from(left == right)
            | (i32::from(left != right) << 1)
            | (i32::from(left < right) << 2)
            | (i32::from(left <= right) << 3)
            | (i32::from(left > right) << 4)
            | (i32::from(left >= right) << 5);
        for name in ["Single", "Double"] {
            cases.push((name, vec![left, right], Some(result)));
        }
    }
    cases
}

pub fn host(image: &[u8], name: &str, arguments: &[f64]) -> Module {
    let mut host = neoclr::assemble(
        ".module BranchesHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let returns = Type::Int32;
    let parameters = vec![name; arguments.len()].join(",");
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
    host.functions[0].body = arguments
        .iter()
        .map(|v| {
            if name == "Single" {
                Instruction::Float32 {
                    bits: (*v as f32).to_bits(),
                }
            } else {
                Instruction::Float64 { bits: v.to_bits() }
            }
        })
        .collect();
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
