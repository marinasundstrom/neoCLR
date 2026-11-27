use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};
pub const CONSUMER: &[u8] = include_bytes!("../fixtures/cli-reference-branches/Branches.dll");
pub const NATIVE: &[u8] = include_bytes!("../fixtures/cli-reference-branches/native/Branches.dll");
pub fn cases() -> Vec<(&'static str, usize, i32)> {
    let mut cases = vec![];
    for scenario in 0..5 {
        cases.push(("Same", scenario, i32::from(scenario == 0 || scenario == 2)));
        cases.push((
            "Different",
            scenario,
            i32::from(scenario != 0 && scenario != 2),
        ));
        cases.push((
            "IsNull",
            scenario,
            i32::from(scenario == 2 || scenario == 3),
        ));
    }
    cases
}
pub fn host(image: &[u8], name: &str, scenario: usize) -> Module {
    let left = if scenario == 2 || scenario == 3 {
        "ldloca left\ninitobj arrayref<Int32>"
    } else {
        "ldc.i4 1\nnewarr Int32\nstloc left"
    };
    let right = if scenario == 0 {
        "ldloc left\nstloc right"
    } else if scenario == 2 || scenario == 4 {
        "ldloca right\ninitobj arrayref<Int32>"
    } else {
        "ldc.i4 1\nnewarr Int32\nstloc right"
    };
    let mut host = neoclr::assemble(&format!(".module ReferenceHost\n.entry Main\n.function Main() -> Int32\n.local arrayref<Int32> left\n.local arrayref<Int32> right\n{left}\n{right}\nldloc left\n{}ldc.i4 0\nret\n.end", if name == "IsNull" { "" } else { "ldloc right\n" })).unwrap();
    let parameters = if name == "IsNull" {
        "arrayref<Int32>"
    } else {
        "arrayref<Int32>,arrayref<Int32>"
    };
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
