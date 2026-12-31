#[path = "support/cli_callbacks.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
#[test]
fn raven_binds_and_invokes_local_and_imported_callbacks() {
    let consumer = metadata_container::decode(fixture::CONSUMER).unwrap();
    let library =
        metadata_container::decode(include_bytes!("fixtures/cli-functions/Functions.dll")).unwrap();
    for nested in [false, true] {
        let host = fixture::host(nested);
        let program = LoadedProgram::with_modules(
            &host,
            neoclr::library::system().unwrap(),
            &[consumer.clone(), library.clone()],
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn callback_contracts_admit_no_result_and_call_invoke() {
    let original = include_bytes!("fixtures/cli-callbacks/Contracts.dll");
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-callbacks/report.json")).unwrap();
    for call in [false, true] {
        let mut bytes = original.to_vec();
        if call {
            bytes[report["Invoke"].as_u64().unwrap() as usize] = 0x28;
        }
        let mut module = metadata_container::decode(&bytes).unwrap();
        module.entry = "Example.Run".into();
        let program =
            LoadedProgram::with_modules(&module, neoclr::library::system().unwrap(), &[]).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn malformed_callback_sequences_and_members_are_rejected() {
    let original = include_bytes!("fixtures/cli-callbacks/Contracts.dll");
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-callbacks/report.json")).unwrap();
    let offset = |name: &str| report[name].as_u64().unwrap() as usize;
    let (code, bind, invoke, signature) = (
        offset("Code"),
        offset("Bind"),
        offset("Invoke"),
        offset("Signature"),
    );
    let mut cases = vec![];
    // Enter either internal instruction of the binding sequence.
    for target in [bind + 1, bind + 7] {
        let mut bytes = original.to_vec();
        bytes[code] = 0x38;
        bytes[code + 1..code + 5].copy_from_slice(&((target - code - 5) as i32).to_le_bytes());
        cases.push(bytes);
    }
    for (position, value) in [
        (bind, 0x00),                       // escaped ldftn without null receiver
        (bind + 3, 2),                      // well-formed target token with mismatched result
        (bind + 3, 0xff),                   // nonexistent target
        (bind + 7, 0x28),                   // constructor called instead of newobj
        (invoke + 1, 1),                    // invoking .ctor rather than Invoke
        (offset("InvokeSignature") + 3, 8), // Invoke result differs from owner
        (offset("MaxStack"), 1),            // insufficient transient binding stack
        (signature + 1, 0),                 // constructor lacking HASTHIS
    ] {
        let mut bytes = original.to_vec();
        bytes[position] = value;
        cases.push(bytes);
    }
    for bytes in cases {
        assert!(metadata_container::decode(&bytes).is_err());
    }
}
