#[path = "support/cli_extended_comparisons.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_comparisons_preserve_boolean_results() {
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
                Ok(Value::Int32(i32::from(expected))),
                "{name} {arguments:?}"
            );
        }
    }
}

#[test]
fn ordinary_cli_comparison_results_remain_int32_values() {
    for (image, expected) in fixture::scalar_cases() {
        let module = metadata_container::decode(&image).unwrap();
        let program = LoadedProgram::new(&module).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
}

#[test]
fn comparisons_support_unsigned_order_and_reject_invalid_instructions() {
    let sequence = [0xfe, 9, 0, 0, 0xfe, 9, 1, 0, 0xfe, 1, 0x2a];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(sequence.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == sequence).then_some(i))
        .collect();
    assert_eq!(positions.len(), 2); // Int32 and Boolean equality share CIL bytes.
    for (opcode, greater) in [(0x03, true), (0x05, false)] {
        let mut image = fixture::CONSUMER.to_vec();
        for &at in &positions {
            image[at + 9] = opcode;
        }
        let consumer = metadata_container::decode(&image).unwrap();
        // -1 sorts above 1 as UInt32. Boolean operands load as 0 and 1.
        for (name, args, expected) in [
            ("Equal", [-1, 1], greater),
            ("EqualBoolean", [0, 1], !greater),
        ] {
            let host = fixture::host(&image, name, &args);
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
                "{name} opcode {opcode:#x}"
            );
        }
    }
    for at in positions {
        let mut unknown = fixture::CONSUMER.to_vec();
        unknown[at + 9] = 0xff; // Reserved two-byte opcode.
        assert!(metadata_container::decode(&unknown).is_err());
        let mut bad = fixture::CONSUMER.to_vec();
        bad[at + 4..at + 8].fill(0);
        assert!(metadata_container::decode(&bad).is_err());
    }
}

#[test]
fn comparisons_accept_boolean_integer_operands() {
    let signature = [5, 0, 2, 2, 8, 8];
    let positions: Vec<_> = fixture::CONSUMER
        .windows(signature.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == signature).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    for operands in [[2, 8], [8, 2], [2, 2]] {
        let mut image = fixture::CONSUMER.to_vec();
        image[positions[0] + 4..positions[0] + 6].copy_from_slice(&operands);
        // Boolean storage loads share the Int32 evaluation category.
        metadata_container::decode(&image).unwrap();
    }
}
