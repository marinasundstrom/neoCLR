#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-null-flows/Branches.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-null-flows/native/Branches.dll");
pub fn cases() -> Vec<(&'static str, usize, i32)> {
    ["Local", "Calls", "Join", "Loop"]
        .into_iter()
        .flat_map(|name| {
            (0..4)
                .map(move |scenario| (name, scenario, i32::from(scenario < 2 || scenario % 2 == 0)))
        })
        .collect()
}
pub fn host(image: &[u8], name: &str, scenario: usize) -> Module {
    let left = if scenario < 2 {
        "ldloca left\ninitobj arrayref<Int32>"
    } else {
        "ldc.i4 1\nnewarr Int32\nstloc left"
    };
    let scalar = if name == "Loop" { "Int32" } else { "Boolean" };
    let argument = if name == "Loop" {
        format!("ldc.i4 {}", scenario % 2)
    } else {
        format!("ldc.bool {}", scenario % 2 != 0)
    };
    let mut host = neoclr::assemble(&format!(".module NullHost\n.entry Main\n.function Main() -> Int32\n.local arrayref<Int32> left\n{left}\nldloc left\n{argument}\nldc.i4 0\nret\n.end")).unwrap();
    let parameters = format!("arrayref<Int32>,{scalar}");
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("Example.Branches.{name}({parameters})"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "Branches".into(),
        revision: "1.0.0.0".into(),
        namespace: "Example.Branches".into(),
        returns: Type::Int32,
    });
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
    let index = host.functions[0].body.len() - 2;
    host.functions[0].body[index] = Instruction::Call(target);
    host
}

pub fn raw_image(code: &[u8]) -> Vec<u8> {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/cli-null-flows/bodies.json")).unwrap();
    let offset = report[0]["Offset"].as_u64().unwrap() as usize;
    assert!(code.len() <= report[0]["Length"].as_u64().unwrap() as usize);
    let mut bytes = include_bytes!("../fixtures/cli-null-flows/flow.dll").to_vec();
    bytes[offset - 10..offset - 8].copy_from_slice(&4u16.to_le_bytes());
    bytes[offset - 8..offset - 4].copy_from_slice(&(code.len() as u32).to_le_bytes());
    bytes[offset..offset + code.len()].copy_from_slice(code);
    bytes
}

// ldnull; brfalse.s next; ldloc.0; ret. The reference local has no explicit store.
pub fn reference_local_image(init_locals: bool) -> Vec<u8> {
    let mut bytes = raw_image(&[0x14, 0x2c, 0, 0x06, 0x2a]);
    let report: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/cli-null-flows/bodies.json")).unwrap();
    let header = report[0]["Offset"].as_u64().unwrap() as usize - 12;
    let flags = u16::from_le_bytes(bytes[header..header + 2].try_into().unwrap());
    assert_eq!(
        flags & 0x10,
        0,
        "base fixture must leave InitLocals disabled"
    );
    if init_locals {
        bytes[header..header + 2].copy_from_slice(&(flags | 0x10).to_le_bytes());
    }
    bytes
}

pub fn raw_cases() -> Vec<(String, Vec<u8>, bool, bool)> {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/cli-null-flows/cases.json")).unwrap();
    cases
        .as_array()
        .unwrap()
        .iter()
        .map(|case| {
            (
                case["Name"].as_str().unwrap().to_owned(),
                case["Code"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| b.as_u64().unwrap() as u8)
                    .collect(),
                case["Choose"].as_bool().unwrap(),
                case["Null"].as_bool().unwrap(),
            )
        })
        .collect()
}

pub fn raw_host(choose: bool, null: bool) -> Module {
    let mut host = neoclr::assemble(&format!(".module RawNullHost\n.entry Main\n.function Main() -> Int32\n.local arrayref<Int32> original\nldc.i4 1\nnewarr Int32\nstloc original\nldloc original\nldc.bool {choose}\nldc.i4 0\nret\n.end")).unwrap();
    host.references = Some(vec![ModuleReference::Assembly {
        name: "NullFlows".into(),
        revision: "1.0.0.0".into(),
        assembly: "NullFlows, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into(),
    }]);
    let mut target =
        neoclr::assembler::parse_function_ref("Flow(arrayref<Int32>,Boolean)").unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "NullFlows".into(),
        revision: "1.0.0.0".into(),
        namespace: "".into(),
        returns: Type::ArrayRef(Box::new(Type::Int32)),
    });
    let body = &mut host.functions[0].body;
    body.truncate(body.len() - 2);
    body.push(Instruction::Call(target));
    if null {
        body.push(Instruction::ReferenceIsNull);
    } else {
        body.extend([Instruction::Load(0), Instruction::ReferenceEqual]);
    }
    let fail = body.len() + 3;
    body.extend([
        Instruction::BranchFalse(fail),
        Instruction::Int(42),
        Instruction::Return,
        Instruction::Int(1),
        Instruction::Return,
    ]);
    host
}

pub const AUTHORED: &[u8] = include_bytes!("../fixtures/cli-null-flows/flow.dll");
pub fn authored_host(name: &str) -> Module {
    let mut host = raw_host(false, true);
    let returns = if name == "Nested" {
        Type::ArrayRef(Box::new(Type::ArrayRef(Box::new(Type::Int32))))
    } else {
        Type::ArrayRef(Box::new(Type::Int32))
    };
    let parameters = if name == "Call" {
        "arrayref<Int32>"
    } else {
        ""
    };
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("{name}({parameters})")).unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: "NullFlows".into(),
        revision: "1.0.0.0".into(),
        namespace: "".into(),
        returns,
    });
    let body = &mut host.functions[0].body;
    // Keep the original allocation only for the call's non-null argument.
    body.truncate(if name == "Call" { 4 } else { 0 });
    body.push(Instruction::Call(target));
    body.push(Instruction::ReferenceIsNull);
    let fail = body.len() + 3;
    body.extend([
        Instruction::BranchFalse(fail),
        Instruction::Int(42),
        Instruction::Return,
        Instruction::Int(1),
        Instruction::Return,
    ]);
    host
}
