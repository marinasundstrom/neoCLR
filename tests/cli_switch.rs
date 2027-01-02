#[path = "support/cli_switch.rs"]
mod fixture;
#[path = "support/cli_null_flows.rs"]
mod null_fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_consumes_switch_tables_in_both_formats() {
    for (consumer, library) in [
        (fixture::CONSUMER, fixture::LIBRARY),
        (fixture::NATIVE_CONSUMER, fixture::NATIVE_LIBRARY),
    ] {
        let decode = |image: &[u8]| {
            if image.starts_with(b"NEOX") {
                metadata_container::decode_envelope(image)
            } else {
                metadata_container::decode(image)
            }
            .unwrap()
        };
        for (name, input, expected) in fixture::cases() {
            let host = fixture::host(consumer, name, input);
            let program = LoadedProgram::with_modules(
                &host,
                neoclr::library::system().unwrap(),
                &[decode(consumer), decode(library)],
            )
            .unwrap();
            program.verify().unwrap();
            assert_eq!(
                program.run(Limits::default()).unwrap().value,
                Value::Int32(expected),
                "{name}({input})"
            );
        }
    }
}

#[test]
fn switch_edges_reconcile_live_null_reference_stacks() {
    for (code, choose, null) in fixture::null_switch_cases() {
        let module = metadata_container::decode(&null_fixture::raw_image(&code)).unwrap();
        let program = LoadedProgram::with_modules(
            &null_fixture::raw_host(choose, null),
            neoclr::library::system().unwrap(),
            &[module],
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for code in [
        vec![0x14, 0x45, 0, 0, 0, 0, 0x02, 0x2a], // reference index
        vec![0x45, 0, 0, 0, 0, 0x02, 0x2a],       // underflow
        vec![0x16, 0x45, 0, 0, 0, 0],             // fallthrough outside body
    ] {
        assert!(
            metadata_container::decode(&null_fixture::raw_image(&code)).is_err(),
            "{code:?}"
        );
    }
}

#[test]
fn verifier_rejects_switch_edge_that_skips_local_assignment() {
    let code = [0x16, 0x45, 1, 0, 0, 0, 2, 0, 0, 0, 0x14, 0x0a, 0x06, 0x2a];
    let module = metadata_container::decode(&null_fixture::raw_image(&code)).unwrap();
    let error = neoclr::verify(&module).unwrap_err();
    assert!(
        error
            .message
            .contains("local is not initialized on every incoming path"),
        "{error}"
    );
}

#[test]
fn native_switch_authoring_preserves_table_behavior() {
    let module = metadata_container::decode_envelope(fixture::NATIVE_LIBRARY).unwrap();
    for (name, input, expected) in fixture::cases().into_iter().filter(|c| c.0 != "Combined") {
        let name = match name {
            "Choose" => "Select",
            "EmptyTable" => "Empty",
            _ => "Loop",
        };
        let program = LoadedProgram::with_modules(
            &fixture::host(fixture::NATIVE_LIBRARY, name, input),
            neoclr::library::system().unwrap(),
            std::slice::from_ref(&module),
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
}
