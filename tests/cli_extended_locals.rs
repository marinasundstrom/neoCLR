#[path = "support/cli_extended_locals.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata::Type, metadata_container};
const SCALARS: &[u8] = include_bytes!("fixtures/cli-locals/local-library.dll");

#[test]
fn raven_scalar_and_tuple_locals_preserve_values_across_imported_calls() {
    let consumer = metadata_container::decode(fixture::CONSUMER).unwrap();
    let forward = consumer
        .functions
        .iter()
        .find(|f| f.name == "Example.App.Forward")
        .unwrap();
    assert!(!forward.locals.is_empty());
    assert!(forward.locals.iter().all(|t| t == &forward.parameters[0]));
    let answer = consumer
        .functions
        .iter()
        .find(|f| f.name == "Example.App.Answer")
        .unwrap();
    assert_eq!(answer.locals, vec![Type::Int32]);
    for (answer, expected) in [(false, 84), (true, 42)] {
        let host = fixture::host(answer);
        let library = metadata_container::decode(fixture::LIBRARY).unwrap();
        let program = LoadedProgram::with_modules(
            &host,
            neoclr::library::system().unwrap(),
            &[consumer.clone(), library],
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
}

#[test]
fn local_signatures_keep_scalar_tuple_and_vector_types() {
    let module = metadata_container::decode(SCALARS).unwrap();
    assert_eq!(module.functions[0].locals, vec![Type::Int32]);
    for method in &module.functions[1..] {
        assert_eq!(method.locals, method.parameters);
    }
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    let method = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Answer()").unwrap())
        .unwrap();
    assert_eq!(
        method.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn invalid_local_metadata_indices_and_uninitialized_loads_are_rejected() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-locals/local-report.json")).unwrap();
    let blob = report["BlobOffset"].as_u64().unwrap() as usize;
    let code = report["CodeOffset"].as_u64().unwrap() as usize;
    let body = report["BodyOffset"].as_u64().unwrap() as usize;
    for (offset, value) in [
        (blob + 1, 0),
        (blob + 2, 2),
        (blob + 3, 1),
        (body + 8, 255),
        (body + 11, 2),
        (code + 6, 0x0c),
        (code + 7, 1),
        (code + 11, 1),
    ] {
        let mut bad = SCALARS.to_vec();
        bad[offset] = value;
        assert!(
            metadata_container::decode(&bad).is_err(),
            "accepted {offset}/{value}"
        );
    }
}
