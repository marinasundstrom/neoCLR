use neoclr::{
    Module,
    metadata::{FunctionImport, FunctionRef, Instruction, ModuleReference, Type},
};

pub fn caller(library: &Module, prefix: &str, name: &str) -> Module {
    let mut source = String::from(
        ".module PointerEqualityHost\n.entry PointerHostMain\n.function PointerHostMain() -> Int32\n",
    );
    for (left, right) in [(0, 0), (1, 1), (1, 2), (0, 1), (1, 0)] {
        let expected = (left == right) != (name == "BranchNotEqual");
        source.push_str(&format!("ldc.i4 {left}\nconv.u\nptr.fromint Int32\nldc.i4 {right}\nconv.u\nptr.fromint Int32\nceq\n{} fail\n",
            if expected { "brfalse" } else { "brtrue" }));
    }
    source.push_str("ldc.i4 42\nret\nfail:\nldc.i4 0\nret\n.end\n");
    let mut host = neoclr::assemble(&source).unwrap();
    let target = FunctionRef {
        import: Some(FunctionImport {
            no_result: None,
            module: library.name.clone(),
            revision: library.revision.clone().unwrap(),
            namespace: prefix.trim_end_matches('.').into(),
            returns: Type::Boolean,
        }),
        definition: None,
        name: format!("{prefix}{name}"),
        owner: None,
        instance: false,
        generic_arguments: vec![],
        parameters: vec![Type::Ptr(Box::new(Type::Int32)); 2],
    };
    for instruction in &mut host.functions[0].body {
        if matches!(instruction, Instruction::Equal) {
            *instruction = Instruction::Call(target.clone());
        }
    }
    host.references = Some(vec![ModuleReference::Assembly {
        name: library.name.clone(),
        revision: library.revision.clone().unwrap(),
        assembly: library.assemblies[0].full_name.clone(),
    }]);
    host
}
