#[path = "support/boolean_stack.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value};
#[test]
fn cli_boolean_storage_and_stack_categories_are_distinct() {
    for (name, source, expected) in fixture::cases() {
        let module = neoclr::assemble(source).unwrap();
        let program = LoadedProgram::new(&module).unwrap();
        program
            .verify()
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected),
            "{name}"
        );
    }
}
#[test]
fn host_returns_retain_boolean_identity_and_noncanonical_bytes() {
    for (bits, expected) in [
        (0, Value::Boolean(false)),
        (1, Value::Boolean(true)),
        (258, Value::BooleanBits(2)),
        (-1, Value::BooleanBits(255)),
    ] {
        let module = neoclr::assemble(&format!(
            ".module B\n.entry Main\n.function Main() -> Boolean\nldc.i4 {bits}\nret\n.end"
        ))
        .unwrap();
        let program = LoadedProgram::new(&module).unwrap();
        program.verify().unwrap();
        assert_eq!(program.run(Limits::default()).unwrap().value, expected);
    }
}

#[test]
fn boolean_array_pointer_and_box_storage_preserve_the_low_byte() {
    for body in [
        ".local arrayref<Boolean> values\nldc.i4 1\nnewarr Boolean\nstloc values\nldloc values\nldc.i4 0\nldc.i4 258\nstelem Boolean\nldloc values\nldc.i4 0\nldelem Boolean",
        ".local Boolean* pointer\nldc.i4 1\nheap.alloc Boolean\nstloc pointer\nldloc pointer\nldc.i4 258\nstobj Boolean\nldloc pointer\nldobj Boolean\nldloc pointer\nheap.free\npop",
        "ldc.i4 258\nbox Boolean\nunbox.any Boolean",
    ] {
        let module = neoclr::assemble(&format!(
            ".module B\n.entry Main\n.type class System.Object\n.end\n.function Main() -> Int32\n{body}\nret\n.end"
        )).unwrap();
        let program = LoadedProgram::new(&module).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(2)
        );
    }
}

#[test]
fn conditional_output_result_can_be_stored_as_boolean() {
    let mut module = neoclr::assemble(
        ".module B\n.entry Main\n.function Try(Int32& value) -> Boolean\nldarg value\nldc.i4 42\nstobj Int32\nldc.i4 2\nret\n.end\n.function Main() -> Boolean\n.local Int32 value\n.local Boolean result\nldloca value\ncall Try(Int32&)\nstloc result\nldloc result\nret\n.end",
    ).unwrap();
    module.functions[0].out_when_true = vec![0];
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::BooleanBits(2)
    );
}
