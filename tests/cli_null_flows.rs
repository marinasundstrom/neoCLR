#[path = "support/cli_null_flows.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
#[test]
fn raven_null_flows_preserve_null_and_identity() {
    for image in [fixture::CONSUMER, fixture::NATIVE] {
        let consumer = if image.starts_with(b"NEOX") {
            metadata_container::decode_envelope(image)
        } else {
            metadata_container::decode(image)
        }
        .unwrap();
        for (name, scenario, expected) in fixture::cases() {
            let host = fixture::host(image, name, scenario);
            let program = LoadedProgram::with_modules(
                &host,
                neoclr::library::system().unwrap(),
                std::slice::from_ref(&consumer),
            )
            .unwrap();
            program.verify().unwrap();
            assert_eq!(
                program.run(Limits::default()).unwrap().value,
                Value::Int32(expected),
                "{name} scenario {scenario}"
            );
        }
    }
}

#[test]
fn literal_null_flows_through_storage_calls_returns_and_live_stack_joins() {
    for (name, code, choose, null) in fixture::raw_cases() {
        let module = metadata_container::decode(&fixture::raw_image(&code)).unwrap();
        let host = fixture::raw_host(choose, null);
        let program =
            LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &[module])
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42),
            "{name} {choose}"
        );
    }
    for code in [
        vec![0x14, 0x02, 0x14, 0x28, 2, 0, 0, 6, 0x2a], // Null cannot fill an Int32 argument.
        vec![0x14, 0x0b, 0x02, 0x2a],                   // Null cannot initialize an Int32 local.
        vec![0x16, 0x2a],                               // Integer zero is not a null reference.
        vec![0x03, 0x2c, 3, 0x14, 0x2b, 1, 0x16, 0x2a], // null/I4 merge.
        vec![0x14, 0x16, 0x58, 0x2a],                   // null arithmetic.
    ] {
        assert!(
            metadata_container::decode(&fixture::raw_image(&code)).is_err(),
            "{code:?}"
        );
    }
}

#[test]
fn authored_null_defaults_execute_with_the_destination_reference_type() {
    let module = metadata_container::decode(fixture::AUTHORED).unwrap();
    for name in ["Null", "Store", "Call", "Nested"] {
        let program = LoadedProgram::with_modules(
            &fixture::authored_host(name),
            neoclr::library::system().unwrap(),
            std::slice::from_ref(&module),
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42),
            "{name}"
        );
    }
}

#[test]
fn reference_local_initialization_is_checked_by_verification() {
    for init_locals in [false, true] {
        let module =
            metadata_container::decode(&fixture::reference_local_image(init_locals)).unwrap();
        let program = LoadedProgram::with_modules(
            &fixture::raw_host(false, true),
            neoclr::library::system().unwrap(),
            &[module],
        )
        .unwrap();
        if init_locals {
            program.verify().unwrap();
            assert_eq!(
                program.run(Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        } else {
            let error = program.verify().unwrap_err();
            assert!(
                error
                    .message
                    .contains("local is not initialized on every incoming path"),
                "{error:?}"
            );
        }
    }
}
