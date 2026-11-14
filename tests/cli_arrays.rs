#[path = "support/cli_arrays.rs"]
mod fixture;
use neoclr::{
    Limits, LoadedProgram, Value,
    metadata::{Instruction, Type},
    metadata_container,
};

#[test]
fn extended_vectors_and_raven_forwarders_preserve_array_identity() {
    for jagged in [false, true] {
        for raven in [false, true] {
            if jagged && raven {
                continue; // Raven nested-array callable imports remain outside its profile.
            }
            let host = fixture::host(jagged, raven);
            let mut libraries = vec![metadata_container::decode(fixture::LIBRARY).unwrap()];
            if raven {
                libraries.push(metadata_container::decode(fixture::RAVEN).unwrap());
            }
            let program =
                LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &libraries)
                    .unwrap();
            program.verify().unwrap();
            assert_eq!(
                program.run(Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn array_typespec_tokens_keep_shape_and_introspection_identity() {
    let library = metadata_container::decode(fixture::LIBRARY).unwrap();
    for method in &library.functions {
        assert!(matches!(&method.parameters[0], Type::ArrayRef(_)));
        assert!(
            matches!(&method.body[0], Instruction::LoadTypeToken(ty) if ty == &method.parameters[0])
        );
        let mut host = neoclr::assemble(
            ".module Observer\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end",
        )
        .unwrap();
        host.functions[0].returns = Type::RuntimeTypeHandle;
        host.functions[0].body = vec![method.body[0].clone(), Instruction::Return];
        let program = LoadedProgram::new(&host).unwrap();
        program.verify().unwrap();
        let Value::RuntimeTypeHandle(actual) = program.run(Limits::default()).unwrap().value else {
            panic!("expected type handle")
        };
        assert_eq!(
            *actual,
            program.describe_type(&method.parameters[0]).unwrap()
        );
    }
}

#[test]
fn malformed_and_multidimensional_array_signatures_are_rejected() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-arrays/array-report.json")).unwrap();
    let blob = report["BlobOffset"].as_u64().unwrap() as usize;
    for (offset, value) in [(blob + 1, 0x14), (blob + 2, 1), (blob + 2, 0x1d)] {
        let mut bad = fixture::LIBRARY.to_vec();
        bad[offset] = value;
        assert!(metadata_container::decode(&bad).is_err());
    }
}
