use neoclr::{
    Module,
    metadata::{FunctionImport, Instruction, ModuleReference, Type},
};

pub const LIBRARY: &[u8] = include_bytes!("../fixtures/cli-arrays/array-library.dll");
pub const RAVEN: &[u8] = include_bytes!("../fixtures/cli-arrays/ArrayConsumer.dll");

pub fn host(jagged: bool, raven: bool) -> Module {
    let array = Type::ArrayRef(Box::new(Type::Int32));
    let ty = if jagged {
        Type::ArrayRef(Box::new(array))
    } else {
        array
    };
    let setup = if jagged {
        "ldc.i4 1\nnewarr arrayref<Int32>\nstloc outer\nldloc outer\nldc.i4 0\nldloc original\nstelem arrayref<Int32>\nldloc outer\n"
    } else {
        "ldloc original\n"
    };
    // Replacing an outer slot detects a copied jagged wrapper as well as a copied vector.
    let observe = if jagged {
        "ldc.i4 0\nldc.i4 1\nnewarr Int32\nstloc replacement\nldloc replacement\nldc.i4 0\nldc.i4 42\nstelem Int32\nldloc replacement\nstelem arrayref<Int32>\nldloc outer\nldc.i4 0\nldelem arrayref<Int32>\nldc.i4 0\nldelem Int32\n"
    } else {
        "ldc.i4 0\nldc.i4 42\nstelem Int32\nldloc original\nldc.i4 0\nldelem Int32\n"
    };
    let source = format!(
        ".module ArrayHost\n.entry Main\n.function Main() -> Int32\n.local arrayref<Int32> original\n.local arrayref<Int32> replacement\n.local arrayref<arrayref<Int32>> outer\nldc.i4 1\nnewarr Int32\nstloc original\n{setup}dup\n{observe}ret\n.end"
    );
    let mut host = neoclr::assemble(&source).unwrap();
    let (assembly, namespace, name) = if raven {
        (
            "ArrayConsumer",
            "",
            if jagged {
                "ForwardJagged"
            } else {
                "ForwardArray"
            },
        )
    } else {
        (
            "ArrayLibrary",
            "Example.Arrays",
            if jagged { "EchoJagged" } else { "Echo" },
        )
    };
    let prefix = if namespace.is_empty() {
        String::new()
    } else {
        format!("{namespace}.")
    };
    let parameter = if jagged {
        "arrayref<arrayref<Int32>>"
    } else {
        "arrayref<Int32>"
    };
    let mut target =
        neoclr::assembler::parse_function_ref(&format!("{prefix}{name}({parameter})")).unwrap();
    target.import = Some(FunctionImport {
        no_result: None,
        module: assembly.into(),
        revision: "1.0.0.0".into(),
        namespace: namespace.into(),
        returns: ty,
    });
    let body = &mut host.functions[0].body;
    let slot = body
        .iter()
        .position(|op| matches!(op, Instruction::Dup))
        .unwrap();
    body[slot] = Instruction::Call(target);
    host.references = Some(vec![ModuleReference::Assembly {
        name: assembly.into(),
        revision: "1.0.0.0".into(),
        assembly: format!("{assembly}, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null"),
    }]);
    host
}
