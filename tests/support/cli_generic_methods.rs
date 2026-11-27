use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};

pub fn tuple_caller(library: &Module, prefix: &str) -> Module {
    let mut host = neoclr::assemble(".module GenericTupleHost\n.entry TupleHostMain\n.function TupleHostMain() -> Int32\n.local tuple<Int32,Int32> result\nldc.i4 20\nldc.i4 22\nnewobj tuple<Int32,Int32>\nstloc result\nldloc result\nldfld 0\nldloc result\nldfld 1\nadd\nret\n.end").unwrap();
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("{prefix}TupleForward(tuple<Int32,Int32>)"))
            .unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: library.name.clone(),
        revision: library.revision.clone().unwrap(),
        namespace: prefix.trim_end_matches('.').into(),
        returns: Type::Tuple(vec![Type::Int32, Type::Int32].into()),
    });
    host.functions[0].body.insert(3, Instruction::Call(target));
    host.references = Some(vec![ModuleReference::Assembly {
        name: library.name.clone(),
        revision: library.revision.clone().unwrap(),
        assembly: library.assemblies[0].full_name.clone(),
    }]);
    host
}
