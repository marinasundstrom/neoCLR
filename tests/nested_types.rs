use neoclr::{
    Limits, LoadedProgram, Value, assemble,
    assembler::{assemble_modules, parse_type},
};
const SAMPLE: &str = include_str!("../examples/nested_types.neoil");

#[test]
fn nested_generic_case_round_trip_execution_and_host_identity() {
    let module = assemble(SAMPLE).unwrap();
    let module = neoclr::load(&serde_json::to_string(&module).unwrap()).unwrap();
    let companion = module
        .type_definition(&parse_type("Demo.Result").unwrap())
        .unwrap();
    let case = module
        .type_definition(&parse_type("Demo.Result.Ok<Int32>").unwrap())
        .unwrap();
    assert_eq!(case.declaring_type, companion.definition);
    assert_eq!(case.generic_parameters, vec![Some("T".into())]);
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(program.run(Limits::default()).unwrap().output, ["42"]);
    let read = program
        .resolve_function(
            &neoclr::assembler::parse_function_ref("instance Demo.Result.Ok<Int32>::Read()")
                .unwrap(),
        )
        .unwrap();
    assert_eq!(
        read.invoke_instance(
            Value::Object {
                ty: parse_type("Demo.Result.Ok<Int32>").unwrap(),
                fields: vec![Value::Int32(73)]
            },
            vec![],
            Limits::default()
        )
        .unwrap()
        .value,
        Value::Int32(73)
    );

    assert_ne!(
        program
            .resolve_type_identity(&parse_type("Demo.Result.Ok<Int32>").unwrap())
            .unwrap(),
        program
            .resolve_type_identity(&parse_type("Demo.Result<Int32,Int32>").unwrap())
            .unwrap()
    );
    assert_eq!(
        neoclr::memory::layout(&module, &parse_type("Demo.Result.Ok<Int32>").unwrap())
            .unwrap()
            .size,
        4
    );
}

#[test]
fn multiple_levels_distinct_owners_and_void_payload() {
    let source = ".module Nested\n.type A\n.type B\n.type Case<T>\n.field Value T\n.end\n.end\n.end\n.type B\n.type Case<T>\n.field Value T\n.end\n.end\n.function Main() -> A.B.Case<Void>\nldvoid\nnewobj A.B.Case<Void>\nret\n.end\n.entry Main";
    let module = assemble(source).unwrap();
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Object {
            ty: parse_type("A.B.Case<Void>").unwrap(),
            fields: vec![Value::Void]
        }
    );
    assert_ne!(
        module.types[0].declaring_type,
        module.types[3].declaring_type
    );
}

#[test]
fn enclosing_visibility_is_effective_across_module_linking() {
    let library =
        ".module Cases\n.type public Outer\n.type public Case<T>\n.field Value T\n.end\n.end";
    let app = ".module App\n.references (Cases)\n.entry Main\n.function Main() -> [Cases]Outer.Case<Int32>\nldc.i4 42\nnewobj [Cases]Outer.Case<Int32>\nret\n.end";
    let modules = assemble_modules(&[app, library]).unwrap();
    let program = LoadedProgram::with_modules(
        &modules[0],
        neoclr::library::system().unwrap(),
        &modules[1..],
    )
    .unwrap();
    program.verify().unwrap();
    program.run(Limits::default()).unwrap();
    assert!(
        assemble_modules(&[app, &library.replace("public Outer", "internal Outer")])
            .unwrap_err()
            .message
            .contains("access denied")
    );
}

#[test]
fn malformed_ownership_and_invalid_declarations_are_rejected() {
    let module = assemble(SAMPLE).unwrap();
    for mode in 0..4 {
        let mut bad = module.clone();
        let index = bad
            .types
            .iter()
            .position(|d| d.name == "Demo.Result.Ok")
            .unwrap();
        match mode {
            0 => bad.types[index].declaring_type.as_mut().unwrap().index = 999,
            1 => bad.types[index].declaring_type = bad.types[index].definition.clone(),
            2 => bad.types[index].name = "Unrelated.Case".into(),
            _ => bad.types[index].declaring_type.as_mut().unwrap().module = "Other".into(),
        }
        assert!(
            neoclr::load(&serde_json::to_string(&bad).unwrap()).is_err(),
            "mode {mode}"
        );
    }
    for source in [
        ".module Bad\n.type Outer\n.type A.B\n.end\n.end",
        ".module Bad\n.type Outer\n.type private Case\n.end\n.end",
    ] {
        assert!(assemble(source).is_err());
    }
}

#[test]
fn generic_lexical_owner_preserves_explicit_nested_parameters() {
    let source = r#"
.module GenericNested
.type Outer<T>
.type Case<T,U>
.field Value U
.end
.end
.function Main() -> Outer.Case<String,Int32>
ldc.i4 42
newobj Outer.Case<String,Int32>
ret
.end
.entry Main
"#;
    let module = assemble(source).unwrap();
    let module = neoclr::load(&serde_json::to_string(&module).unwrap()).unwrap();
    let owner = module.types.iter().find(|d| d.name == "Outer").unwrap();
    let nested = module
        .types
        .iter()
        .find(|d| d.name == "Outer.Case")
        .unwrap();
    assert_eq!(nested.declaring_type, owner.definition);
    assert_eq!(
        nested.generic_parameters,
        vec![Some("T".into()), Some("U".into())]
    );
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Object {
            ty: parse_type("Outer.Case<String,Int32>").unwrap(),
            fields: vec![Value::Int32(42)],
        }
    );
}

#[test]
fn nested_callers_access_enclosing_private_members_without_opening_them_to_peers() {
    let source = r#"
.module NestedAccess
.entry Main
.type Outer
.field private Value Int32
.method private static Secret() -> Int32
ldc.i4 2
ret
.end
.method static Create() -> Outer
ldc.i4 40
newobj Outer
ret
.end
.type Inner
.method static Read(Outer) -> Int32
ldarg 0
ldfld 0
call Outer::Secret()
add
ret
.end
.end
.end
.function Main() -> Int32
call Outer::Create()
call Outer.Inner::Read(Outer)
ret
.end
"#;
    let module = assemble(source).unwrap();
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    let unrelated = source
        .replace(".type Inner", ".end\n.type OuterLookalike")
        .replace(".end\n.end\n.function", ".end\n.function")
        .replace("Outer.Inner::Read", "OuterLookalike::Read");
    assert!(
        assemble(&unrelated)
            .unwrap_err()
            .message
            .contains("access denied")
    );
}

#[test]
fn enclosing_cli_arity_must_match_the_declaring_definition() {
    let source = ".module Names\n.type Outer<T>\n.type Case<U>\n.end\n.end";
    let original = assemble(source).unwrap();
    for (name, accepted) in [
        ("Outer`1.Case", true),
        ("Outer`2.Case", false),
        ("Other`1.Case", false),
        ("Outer`1.Middle.Case", false),
    ] {
        let mut module = original.clone();
        module
            .types
            .iter_mut()
            .find(|t| t.name == "Outer.Case")
            .unwrap()
            .name = name.into();
        assert_eq!(
            neoclr::load(&serde_json::to_string(&module).unwrap()).is_ok(),
            accepted,
            "{name}"
        );
    }
}
