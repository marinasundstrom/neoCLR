#[path = "support/cli_extended_bitwise.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_int32_bitwise_preserves_all_bits() {
    let consumer = metadata_container::decode(fixture::CONSUMER).unwrap();
    for (name, arguments, expected) in fixture::cases() {
        let host = fixture::host(name, &arguments);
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
            "{name} {arguments:?}"
        );
    }
}

#[test]
fn bitwise_rejects_mixed_types_underflow_and_unsupported_opcodes() {
    // Locate the emitted method sequence, independently of PE file offsets.
    let sequence = [0xfe, 9, 0, 0, 0xfe, 9, 1, 0, 0x5f, 0x2a];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(sequence.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == sequence).then_some(i))
        .collect();
    // Int32 and Boolean And use the same CIL bytes. Corrupt each separately.
    assert_eq!(positions.len(), 2);
    for at in positions {
        for opcode in [0x24, 0x77] {
            let mut bad = fixture::CONSUMER.to_vec();
            bad[at + 8] = opcode;
            assert!(metadata_container::decode(&bad).is_err());
        }
        let mut bad = fixture::CONSUMER.to_vec();
        bad[at + 4..at + 8].fill(0);
        assert!(metadata_container::decode(&bad).is_err());
    }

    // Shared binary signature: blob length, default call convention, two arguments,
    // Int32 return and two Int32 parameters; replace one with String.
    let signature = [5, 0, 2, 8, 8, 8];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(signature.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == signature).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    let mut bad = fixture::CONSUMER.to_vec();
    bad[positions[0] + 4] = 0x0e; // String cannot be an integer stack operand.
    assert!(metadata_container::decode(&bad).is_err());
}

#[test]
fn raven_boolean_bitwise_truth_tables() {
    let consumer = metadata_container::decode(fixture::CONSUMER).unwrap();
    for left in [false, true] {
        for right in [false, true] {
            for (name, expected) in [
                ("AndBoolean", left & right),
                ("OrBoolean", left | right),
                ("XorBoolean", left ^ right),
            ] {
                let host = fixture::boolean_host(name, left, right);
                let program = LoadedProgram::with_modules(
                    &host,
                    neoclr::library::system().unwrap(),
                    std::slice::from_ref(&consumer),
                )
                .unwrap();
                program.verify().unwrap();
                assert_eq!(
                    program.run(Limits::default()).unwrap().value,
                    Value::Int32(i32::from(expected)),
                    "{name} {left} {right}"
                );
            }
        }
    }
}

#[test]
fn complement_accepts_boolean_storage_as_int32_stack_operands() {
    let signature = [4, 0, 1, 8, 8];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(signature.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == signature).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    let mut bad = fixture::CONSUMER.to_vec();
    bad[positions[0] + 3] = 2;
    bad[positions[0] + 4] = 2;
    assert!(metadata_container::decode(&bad).is_ok());
}
