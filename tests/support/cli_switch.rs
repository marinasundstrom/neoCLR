use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-switch/Switches.dll");
pub const NATIVE_LIBRARY: &[u8] = include_bytes!("../fixtures/cli-switch/native/Switches.dll");
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-switch/Consumer.dll");
pub const NATIVE_CONSUMER: &[u8] = include_bytes!("../fixtures/cli-switch/native/Consumer.dll");
pub fn cases() -> Vec<(&'static str, i32, i32)> {
    [-1, 0, 1, 2, 3, i32::MIN, i32::MAX]
        .into_iter()
        .flat_map(|input| {
            let selected = match input {
                0 => 10,
                1 | 2 => 20,
                _ => 99,
            };
            let iterated = match input {
                0 | 1 => 2,
                _ => input,
            };
            [
                ("Choose", input, selected),
                ("EmptyTable", input, 7),
                ("Iterate", input, iterated),
                (
                    "Combined",
                    input,
                    if selected == 99 {
                        7
                    } else {
                        selected + iterated
                    },
                ),
            ]
        })
        .collect()
}
pub fn host(image: &[u8], name: &str, input: i32) -> Module {
    let mut host = neoclr::assemble(
        ".module SwitchHost\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
    )
    .unwrap();
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.SwitchConsumer.{name}(Int32)"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Consumer".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.SwitchConsumer".into(),
        returns: Type::Int32,
    });
    host.references = Some(vec![ModuleReference::Assembly {
        name: "Consumer".into(),
        revision: "1.0.0.0".into(),
        assembly: "Consumer, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    if image.starts_with(b"NEOX") {
        let module = neoclr::metadata_container::decode_envelope(image).unwrap();
        let function = module
            .functions
            .iter()
            .find(|f| f.origin.as_ref().is_some_and(|o| o.name == name))
            .unwrap();
        let revision = module.revision.clone().unwrap();
        target.name = function.name.clone();
        target.import = Some(FunctionImport {
            no_result: None,
            module: module.name.clone(),
            revision: revision.clone(),
            namespace: function.namespace.clone(),
            returns: Type::Int32,
        });
        host.references = Some(vec![ModuleReference::Exact {
            name: module.name,
            revision,
        }]);
    }
    host.functions[0].body = vec![
        Instruction::Int(input),
        Instruction::Call(target),
        Instruction::Return,
    ];
    host
}

pub fn null_switch_cases() -> Vec<(Vec<u8>, bool, bool)> {
    vec![
        (
            vec![0x14, 0x03, 0x45, 1, 0, 0, 0, 2, 0, 0, 0, 0x26, 0x02, 0x2a],
            false,
            true,
        ),
        (
            vec![0x14, 0x03, 0x45, 1, 0, 0, 0, 2, 0, 0, 0, 0x26, 0x02, 0x2a],
            true,
            false,
        ),
        (
            vec![
                0x14, 0x03, 0x45, 2, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 0x26, 0x02, 0x2a,
            ],
            true,
            true,
        ),
    ]
}
