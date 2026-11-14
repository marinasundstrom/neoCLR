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
                &[consumer.clone()],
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
fn division_rejects_wrong_types_underflow_and_unsigned_opcodes() {
    // Locate the emitted method sequence, independently of PE file offsets.
    let sequence = [0xfe, 9, 0, 0, 0xfe, 9, 1, 0, 0x5b, 0x2a];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(sequence.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == sequence).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    let at = positions[0];
    for opcode in [0x5c, 0x5e] {
        let mut bad = fixture::CONSUMER.to_vec();
        bad[at + 8] = opcode;
        assert!(metadata_container::decode(&bad).is_err());
    }
    let mut bad = fixture::CONSUMER.to_vec();
    bad[at + 4..at + 8].fill(0);
    assert!(metadata_container::decode(&bad).is_err());

    // Shared binary signature: blob length, default call convention, two arguments,
    // Int32 return and two Int32 parameters. Boolean is valid metadata but cannot
    // participate in this bounded Int32 division contract.
    let signature = [5, 0, 2, 8, 8, 8];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(signature.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == signature).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    for operand in [4, 5] {
        let mut bad = fixture::CONSUMER.to_vec();
        bad[positions[0] + operand] = 2;
        assert!(metadata_container::decode(&bad).is_err());
    }
}
