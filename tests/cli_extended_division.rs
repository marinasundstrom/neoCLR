#[path = "support/cli_extended_division.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_division_preserves_native_results_and_faults() {
    for image in [fixture::CONSUMER, fixture::NATIVE] {
        let consumer = if image.starts_with(b"NEOX") {
            metadata_container::decode_envelope(image)
        } else {
            metadata_container::decode(image)
        }
        .unwrap();
        for (name, arguments, expected) in fixture::cases() {
            let host = fixture::host(image, name, &arguments);
            let program = LoadedProgram::with_modules(
                &host,
                neoclr::library::system().unwrap(),
                std::slice::from_ref(&consumer),
            )
            .unwrap();
            program.verify().unwrap();
            assert_eq!(
                program
                    .run(Limits::default())
                    .map(|execution| execution.value)
                    .map_err(|fault| fault.code),
                expected.map(Value::Int32),
                "{name} {arguments:?}"
            );
        }
    }
}

#[test]
fn division_supports_unsigned_operations_and_rejects_malformed_operands() {
    // Locate the emitted method sequence, independently of PE file offsets.
    let sequence = [0xfe, 9, 0, 0, 0xfe, 9, 1, 0, 0x5b, 0x2a];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(sequence.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == sequence).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    let at = positions[0];
    // The high bit distinguishes unsigned evaluation from signed arithmetic.
    for (opcode, expected) in [(0x5c, i32::MAX), (0x5e, 1)] {
        let mut image = fixture::CONSUMER.to_vec();
        image[at + 8] = opcode;
        let consumer = metadata_container::decode(&image).unwrap();
        let host = fixture::host(&image, "Divide", &[-1, 2]);
        let program =
            LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &[consumer])
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected),
            "opcode {opcode:#x}"
        );
    }

    let mut unknown = fixture::CONSUMER.to_vec();
    unknown[at + 8] = 0x24; // Reserved opcode.
    assert!(metadata_container::decode(&unknown).is_err());
    let mut bad = fixture::CONSUMER.to_vec();
    bad[at + 4..at + 8].fill(0);
    assert!(metadata_container::decode(&bad).is_err());

    // Shared binary signature: blob length, default call convention, two arguments,
    // Int32 return and two Int32 parameters. String cannot participate in integer evaluation.
    let signature = [5, 0, 2, 8, 8, 8];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(signature.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == signature).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    for operand in [4, 5] {
        let mut bad = fixture::CONSUMER.to_vec();
        bad[positions[0] + operand] = 0x0e;
        assert!(metadata_container::decode(&bad).is_err());
    }
}
