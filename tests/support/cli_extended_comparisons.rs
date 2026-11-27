use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-comparisons/Comparisons.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-comparisons/native/Comparisons.dll");
pub fn cases() -> Vec<(&'static str, Vec<i32>, bool)> {
    vec![
        ("Equal", vec![42, 42], true),
        ("Equal", vec![i32::MIN, i32::MAX], false),
        ("Less", vec![i32::MIN, i32::MAX], true),
        ("Less", vec![i32::MAX, i32::MIN], false),
        ("Less", vec![42, 42], false),
        ("Greater", vec![i32::MAX, i32::MIN], true),
        ("Greater", vec![i32::MIN, i32::MAX], false),
        ("Greater", vec![42, 42], false),
        ("EqualBoolean", vec![0, 0], true),
        ("EqualBoolean", vec![0, 1], false),
        ("EqualBoolean", vec![1, 0], false),
        ("EqualBoolean", vec![1, 1], true),
        ("ThroughLocal", vec![-1, 1], true),
        ("ThroughLocal", vec![1, -1], false),
    ]
}
pub fn host(image: &[u8], name: &str, arguments: &[i32]) -> Module {
    let mut host = neoclr::assemble(
        ".module ComparisonsHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let boolean = name == "EqualBoolean";
    let parameters = vec![if boolean { "Boolean" } else { "Int32" }; arguments.len()].join(",");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Comparisons.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Comparisons".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Comparisons".into(),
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
        name: "Comparisons".into(),
        revision: "1.0.0.0".into(),
        assembly: "Comparisons, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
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

// Exercise ordinary CLI int32 comparison results, including arithmetic consumption
// and an unrelated stack value underneath the comparison operands.
pub fn scalar_cases() -> Vec<(Vec<u8>, i32)> {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/cli-authoritative/report.json")).unwrap();
    let body = report["MainBodyOffset"].as_u64().unwrap() as usize;
    let code = report["MainCodeOffset"].as_u64().unwrap() as usize;
    let metadata = report["MetadataOffset"].as_u64().unwrap() as usize;
    [
        (1, -1i8, -1i8, 41),
        (1, -1, 1, 40),
        (4, -1, 1, 41),
        (4, 1, -1, 40),
        (2, 1, -1, 41),
        (2, -1, 1, 40),
    ]
    .into_iter()
    .map(|(opcode, left, right, expected)| {
        let mut image = include_bytes!("../fixtures/cli-authoritative/scalar.dll").to_vec();
        let bytes = [
            0x1f,
            40,
            0x1f,
            left as u8,
            0x1f,
            right as u8,
            0xfe,
            opcode,
            0x58,
            0x2a,
        ];
        assert!(code + bytes.len() <= metadata);
        image[body + 2..body + 4].copy_from_slice(&3u16.to_le_bytes());
        image[body + 4..body + 8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        image[code..code + bytes.len()].copy_from_slice(&bytes);
        (image, expected)
    })
    .collect()
}
