#[path = "support/cli_intersection.rs"]
mod intersection;
#[path = "support/cli_extended.rs"]
mod tuple;
#[path = "support/cli_union.rs"]
mod union;
use neoclr::{
    Limits, LoadedProgram, Value, metadata::Instruction, metadata_container as container,
};

const TUPLE: &[u8] = include_bytes!("fixtures/cli-typespec/tuple-library.dll");
const UNION: &[u8] = include_bytes!("fixtures/cli-typespec/union-library.dll");
const INTERSECTION: &[u8] = include_bytes!("fixtures/cli-typespec/intersection-library.dll");

#[test]
fn structural_typespec_tokens_recover_inline_identity_and_execute() {
    for (host, image, dependency, expected) in [
        (tuple::wrapper(), TUPLE, Some(tuple::CONSUMER), 84),
        (union::wrapper(false), UNION, Some(union::CONSUMER), 42),
        (union::wrapper(true), UNION, Some(union::CONSUMER), 42),
        (intersection::wrapper(), INTERSECTION, None, 42),
    ] {
        let library = container::decode(image).unwrap();
        let method = &library.functions[0];
        for index in [0, 2] {
            assert!(
                matches!(&method.body[index], Instruction::LoadTypeToken(ty) if ty == &method.parameters[0])
            );
        }
        let mut libraries = vec![library];
        if let Some(dependency) = dependency {
            libraries.push(container::decode(dependency).unwrap());
        }
        let program =
            LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &libraries)
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
}

#[test]
fn malformed_typespec_rows_blobs_and_instruction_tokens_are_rejected() {
    for (image, report) in [
        (
            TUPLE,
            include_str!("fixtures/cli-typespec/tuple-typespec-report.json"),
        ),
        (
            UNION,
            include_str!("fixtures/cli-typespec/union-typespec-report.json"),
        ),
        (
            INTERSECTION,
            include_str!("fixtures/cli-typespec/intersection-typespec-report.json"),
        ),
    ] {
        let report: serde_json::Value = serde_json::from_str(report).unwrap();
        let row = report["RowOffset"].as_u64().unwrap() as usize;
        let blob = report["BlobOffset"].as_u64().unwrap() as usize;
        let code = report["CodeOffset"].as_u64().unwrap() as usize;
        for (offset, value) in [
            (row, 0),
            (blob + 1, 1),
            (blob + 2, 0),
            (code + 1, 0),
            (code + 1, 2),
            (code + 4, 2),
        ] {
            let mut bad = image.to_vec();
            bad[offset] = value;
            assert!(container::decode(&bad).is_err(), "accepted offset {offset}");
        }
    }
}

#[test]
fn decoded_typespec_handles_match_existing_introspection_descriptors() {
    for (mut host, image, dependency) in [
        (tuple::wrapper(), TUPLE, Some(tuple::CONSUMER)),
        (union::wrapper(false), UNION, Some(union::CONSUMER)),
        (intersection::wrapper(), INTERSECTION, None),
    ] {
        let library = container::decode(image).unwrap();
        let ty = library.functions[0].parameters[0].clone();
        // Execute the actual decoded token operation through a native-format observer.
        // Returning RuntimeTypeHandle from a CLI signature is outside this writer slice.
        let observer = host
            .functions
            .iter_mut()
            .find(|f| f.name == "Main")
            .unwrap();
        observer.returns = neoclr::metadata::Type::RuntimeTypeHandle;
        observer.locals.clear();
        observer.local_names.clear();
        observer.body = vec![library.functions[0].body[0].clone(), Instruction::Return];
        let mut libraries = vec![library];
        if let Some(dependency) = dependency {
            libraries.push(container::decode(dependency).unwrap());
        }
        let program =
            LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &libraries)
                .unwrap();
        program.verify().unwrap();
        let expected = program.describe_type(&ty).unwrap();
        let Value::RuntimeTypeHandle(handle) = program.run(Limits::default()).unwrap().value else {
            panic!("expected handle");
        };
        assert_eq!(*handle, expected);
    }
}
