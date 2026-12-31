use neoclr::cil::{MAX_CODE_BYTES, Operation as Op, decode};

#[test]
fn static_corpus_preserves_byte_offsets_and_tokens() {
    let body = decode(&[0x00, 0x72, 1, 0, 0, 0x70, 0x28, 2, 0, 0, 0x0a, 0x00, 0x2a]).unwrap();
    assert_eq!(
        body.iter().map(|i| i.offset).collect::<Vec<_>>(),
        [0, 1, 6, 11, 12]
    );
    assert_eq!(
        body.iter().map(|i| i.operation.clone()).collect::<Vec<_>>(),
        [
            Op::Nop,
            Op::LoadString(0x70000001),
            Op::Call(0x0a000002),
            Op::Nop,
            Op::Return
        ]
    );
    assert_eq!(
        decode(&[0x28, 1, 0, 0, 6, 0x2a]).unwrap()[0].operation,
        Op::Call(0x06000001)
    );
}

#[test]
fn integer_forms_preserve_signed_values() {
    for opcode in 0x15..=0x1e {
        assert_eq!(
            decode(&[opcode]).unwrap()[0].operation,
            Op::Int32(i32::from(opcode) - 0x16)
        );
    }
    for value in [i8::MIN, -1, 0, 42, i8::MAX] {
        assert_eq!(
            decode(&[0x1f, value as u8]).unwrap()[0].operation,
            Op::Int32(i32::from(value))
        );
    }
    for value in [i32::MIN, -1000, 0, i32::MAX] {
        let mut code = vec![0x20];
        code.extend(value.to_le_bytes());
        assert_eq!(decode(&code).unwrap()[0].operation, Op::Int32(value));
    }
}

#[test]
fn slot_encodings_normalize_without_losing_offsets() {
    let body = decode(&[
        0x02, 0x09, 0x0d, 0x0e, 255, 0x11, 254, 0x13, 253, 0xfe, 0x09, 0, 1, 0xfe, 0x0c, 1, 1,
        0xfe, 0x0e, 0xff, 0xff,
    ])
    .unwrap();
    assert_eq!(
        body.iter().map(|i| i.operation.clone()).collect::<Vec<_>>(),
        [
            Op::LoadArgument(0),
            Op::LoadLocal(3),
            Op::StoreLocal(3),
            Op::LoadArgument(255),
            Op::LoadLocal(254),
            Op::StoreLocal(253),
            Op::LoadArgument(256),
            Op::LoadLocal(257),
            Op::StoreLocal(65535)
        ]
    );
    assert_eq!(body.last().unwrap().offset, 17);
}

#[test]
fn truncated_operands_report_the_start_of_the_instruction() {
    for instruction in [
        vec![0x20, 1, 2, 3, 4],
        vec![0x28, 1, 0, 0, 6],
        vec![0x72, 1, 0, 0, 0x70],
        vec![0xfe, 0x09, 0, 1],
        vec![0xfe, 0x0a, 0, 1],
        vec![0xfe, 0x0d, 0, 1],
        vec![0x0f, 1],
        vec![0x12, 1],
        vec![0xfe, 0x06, 1, 0, 0, 6],
        vec![0x6f, 1, 0, 0, 10],
        vec![0x1f, 42],
        vec![0x0e, 1],
        vec![0x11, 1],
        vec![0x13, 1],
    ] {
        for length in 1..instruction.len() {
            let mut code = vec![0x00];
            code.extend(&instruction[..length]);
            let error = decode(&code).unwrap_err();
            assert_eq!(error.offset, 1);
            assert!(error.message.contains("truncated"));
        }
    }
}

#[test]
fn invalid_tokens_unsupported_code_and_limits_are_rejected() {
    for (opcode, token) in [
        (0x28, 0x06000000u32),
        (0x28, 0x04000001),
        (0x28, 0x2b000000),
        (0x72, 0x70000000),
        (0x72, 0x01000001),
    ] {
        let mut code = vec![opcode];
        code.extend(token.to_le_bytes());
        assert!(decode(&code).unwrap_err().message.contains("token"));
    }
    // Also reject unsupported instructions in unreachable bytes after ret.
    for code in [vec![0x2a, 0x27], vec![0xfe, 0x14], vec![0xff]] {
        assert!(decode(&code).unwrap_err().message.contains("unsupported"));
    }
    assert!(decode(&[]).is_err());
    assert_eq!(
        decode(&vec![0x00; MAX_CODE_BYTES]).unwrap().len(),
        MAX_CODE_BYTES
    );
    assert!(decode(&vec![0x00; MAX_CODE_BYTES + 1]).is_err());
}

#[test]
fn dotnet_emitted_static_calls_decode_and_execute_in_neoclr() {
    use neoclr::metadata::Instruction as RuntimeOp;
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../docs/experiments/cil-decoder/result.json")).unwrap();
    let mut module = neoclr::assemble(".module Calls\n.entry Main\n.function Answer() -> Int32\nldc.i4 0\nret\n.end\n.function Main() -> Int32\ncall Answer()\nret\n.end").unwrap();
    let target = match &module.functions[1].body[0] {
        RuntimeOp::Call(target) => target.clone(),
        _ => unreachable!(),
    };
    let answer_token = fixture["Methods"][0]["Token"].as_u64().unwrap() as u32;
    // Test-only binding for this closed fixture, not a general metadata loader.
    for (function, method) in module
        .functions
        .iter_mut()
        .zip(fixture["Methods"].as_array().unwrap())
    {
        assert_eq!(function.name, method["Name"].as_str().unwrap());
        let bytes = method["Bytes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
            .collect::<Vec<_>>();
        function.body = decode(&bytes)
            .unwrap()
            .into_iter()
            .filter_map(|instruction| match instruction.operation {
                Op::Nop => None,
                Op::Int32(value) => Some(RuntimeOp::Int(value)),
                Op::Call(token) => {
                    assert_eq!(token, answer_token);
                    Some(RuntimeOp::Call(target.clone()))
                }
                Op::Return => Some(RuntimeOp::Return),
                other => panic!("unexpected fixture operation: {other:?}"),
            })
            .collect();
    }
    neoclr::verify(&module).unwrap();
    assert_eq!(
        neoclr::run(&module, neoclr::Limits::default())
            .unwrap()
            .value,
        neoclr::Value::Int32(fixture["Result"].as_i64().unwrap() as i32)
    );
}

#[test]
fn constructor_and_field_operands_preserve_standard_tokens() {
    let body = decode(&[0x73, 1, 0, 0, 6, 0x7b, 2, 0, 0, 4, 0x7d, 3, 0, 0, 0x0a]).unwrap();
    assert_eq!(
        body.iter().map(|i| i.operation.clone()).collect::<Vec<_>>(),
        [
            Op::Construct(0x06000001),
            Op::LoadField(0x04000002),
            Op::StoreField(0x0a000003)
        ]
    );
    for opcode in [0x73, 0x7b, 0x7d] {
        for len in 1..5 {
            assert!(
                decode(&[opcode, 1, 0, 0, 6][..len])
                    .unwrap_err()
                    .message
                    .contains("truncated")
            );
        }
        assert!(
            decode(&[opcode, 0, 0, 0, 0])
                .unwrap_err()
                .message
                .contains("token")
        );
    }
    assert!(decode(&[0x7d, 1, 0, 0, 6]).is_err());
    assert!(decode(&[0x73, 1, 0, 0, 4]).is_err());
}

#[test]
fn ordinary_and_checked_arithmetic_decode_standard_opcodes() {
    use neoclr::cil::{Operation, decode};
    let operations: Vec<_> = decode(&[0x58, 0x59, 0x5a, 0x65])
        .unwrap()
        .into_iter()
        .map(|i| i.operation)
        .collect();
    assert_eq!(
        operations,
        vec![
            Operation::Add,
            Operation::Subtract,
            Operation::Multiply,
            Operation::Negate
        ]
    );
    let checked: Vec<_> = decode(&[0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xdb])
        .unwrap()
        .into_iter()
        .map(|i| i.operation)
        .collect();
    assert_eq!(
        checked,
        vec![
            Operation::AddChecked,
            Operation::AddCheckedUnsigned,
            Operation::MultiplyChecked,
            Operation::MultiplyCheckedUnsigned,
            Operation::SubtractChecked,
            Operation::SubtractCheckedUnsigned
        ]
    );
}

#[test]
fn standard_bitwise_opcodes_decode() {
    use neoclr::cil::{Operation, decode};
    let operations: Vec<_> = decode(&[0x5f, 0x60, 0x61, 0x66])
        .unwrap()
        .into_iter()
        .map(|i| i.operation)
        .collect();
    assert_eq!(
        operations,
        vec![
            Operation::BitAnd,
            Operation::BitOr,
            Operation::BitXor,
            Operation::BitNot
        ]
    );
}

#[test]
fn standard_signed_and_unsigned_shift_opcodes_decode() {
    use neoclr::cil::{Operation, decode};
    let operations: Vec<_> = decode(&[0x62, 0x63])
        .unwrap()
        .into_iter()
        .map(|i| i.operation)
        .collect();
    assert_eq!(
        operations,
        vec![Operation::ShiftLeft, Operation::ShiftRight]
    );
    assert_eq!(
        decode(&[0x64]).unwrap()[0].operation,
        Operation::ShiftRightUnsigned
    );
}

#[test]
fn signed_and_unsigned_division_and_remainder_decode() {
    use neoclr::cil::{Operation, decode};
    let operations: Vec<_> = decode(&[0x5b, 0x5d])
        .unwrap()
        .into_iter()
        .map(|i| i.operation)
        .collect();
    assert_eq!(operations, vec![Operation::Divide, Operation::Remainder]);
    assert_eq!(
        decode(&[0x5c, 0x5e])
            .unwrap()
            .iter()
            .map(|i| i.operation.clone())
            .collect::<Vec<_>>(),
        [Operation::DivideUnsigned, Operation::RemainderUnsigned]
    );
}

#[test]
fn signed_comparisons_decode_with_two_byte_offsets() {
    use neoclr::cil::{Operation, decode};
    let instructions = decode(&[0xfe, 1, 0xfe, 4, 0xfe, 2]).unwrap();
    assert_eq!(
        instructions.iter().map(|i| i.offset).collect::<Vec<_>>(),
        vec![0, 2, 4]
    );
    assert_eq!(
        instructions
            .into_iter()
            .map(|i| i.operation)
            .collect::<Vec<_>>(),
        vec![Operation::Equal, Operation::Less, Operation::Greater]
    );
    assert!(decode(&[0xfe]).is_err());
    assert_eq!(
        decode(&[0xfe, 3, 0xfe, 5])
            .unwrap()
            .into_iter()
            .map(|i| i.operation)
            .collect::<Vec<_>>(),
        vec![Operation::GreaterUnsigned, Operation::LessUnsigned]
    );
}

#[test]
fn branches_resolve_signed_displacements_from_the_end_of_the_operand() {
    for (short, long, expected) in [
        (0x2b, 0x38, Op::Branch(0)),
        (0x2c, 0x39, Op::BranchFalse(0)),
        (0x2d, 0x3a, Op::BranchTrue(0)),
    ] {
        assert_eq!(decode(&[short, 0xfe]).unwrap()[0].operation, expected);
        assert_eq!(
            decode(&[long, 0xfb, 0xff, 0xff, 0xff]).unwrap()[0].operation,
            expected
        );
        let forward = decode(&[short, 0, 0x2a]).unwrap();
        assert_eq!(forward[1].offset, 2);
    }
}

#[test]
fn branches_reject_truncation_overflow_and_non_instruction_targets() {
    for code in [
        vec![0x2b],
        vec![0x38, 0, 0, 0],
        vec![0x2b, 0],    // One past end.
        vec![0x2b, 0xfd], // Before start.
        vec![0x38, 0xff, 0xff, 0xff, 0x7f, 0x2a],
        vec![0x2b, 1, 0x20, 0, 0, 0, 0, 0x2a], // Into ldc.i4 operand.
        vec![0x2a, 0x2b, 1, 0xfe, 1, 0x2a],    // Unreachable branch into opcode suffix.
    ] {
        assert!(decode(&code).is_err(), "{code:?}");
    }
}

#[test]
fn comparison_branches_validate_both_forms_and_backward_boundaries() {
    use neoclr::cil::{Comparison, Operation, decode};
    for (opcode, comparison) in [
        (0x2e, Comparison::Equal),
        (0x2f, Comparison::GreaterOrEqual),
        (0x30, Comparison::Greater),
        (0x31, Comparison::LessOrEqual),
        (0x32, Comparison::Less),
        (0x33, Comparison::NotEqual),
        (0x34, Comparison::GreaterOrEqualUnsigned),
        (0x35, Comparison::GreaterUnsigned),
        (0x36, Comparison::LessOrEqualUnsigned),
        (0x37, Comparison::LessUnsigned),
    ] {
        assert_eq!(
            decode(&[opcode, 0xfe]).unwrap()[0].operation,
            Operation::BranchCompare(comparison, 0)
        );
        let mut long = vec![opcode + 13];
        long.extend((-5i32).to_le_bytes());
        assert_eq!(
            decode(&long).unwrap()[0].operation,
            Operation::BranchCompare(comparison, 0)
        );
        assert!(decode(&[opcode]).is_err());
        assert!(decode(&[opcode, 0]).is_err());
        assert!(decode(&[opcode, 0xff]).is_err());
        assert!(decode(&[opcode + 13, 0, 0, 0]).is_err());
        assert!(decode(&[opcode + 13, 0xff, 0xff, 0xff, 0x7f]).is_err());
    }
}

#[test]
fn floating_constants_preserve_bits_and_reject_truncation() {
    use neoclr::cil::{Operation, decode};
    for bits in [0x80000000u32, 0x7fc00123, 0x7f800000] {
        let mut code = vec![0x22];
        code.extend(bits.to_le_bytes());
        assert_eq!(
            decode(&code).unwrap()[0].operation,
            Operation::Float32(bits)
        );
        for end in 1..code.len() {
            assert!(decode(&code[..end]).is_err());
        }
    }
    for bits in [
        0x8000000000000000u64,
        0x7ff8000000000123,
        0x7ff0000000000000,
    ] {
        let mut code = vec![0x23];
        code.extend(bits.to_le_bytes());
        assert_eq!(
            decode(&code).unwrap()[0].operation,
            Operation::Float64(bits)
        );
        for end in 1..code.len() {
            assert!(decode(&code[..end]).is_err());
        }
    }
}

#[test]
fn ldnull_has_standard_single_byte_encoding() {
    assert_eq!(decode(&[0x14]).unwrap()[0].operation, Op::LoadNull);
}

#[test]
fn switch_offsets_share_the_end_of_the_table_and_require_instruction_boundaries() {
    use neoclr::cil::{Operation, decode};
    let code = [
        0x16, 0x45, 2, 0, 0, 0, 0, 0, 0, 0, 0xf2, 0xff, 0xff, 0xff, 0x2a,
    ];
    assert_eq!(
        decode(&code).unwrap()[1].operation,
        Operation::Switch(vec![14, 0])
    );
    assert_eq!(
        decode(&[0x45, 0, 0, 0, 0, 0x2a]).unwrap()[0].operation,
        Operation::Switch(vec![])
    );
    for bytes in [
        vec![0x45],
        vec![0x45, 0xff, 0xff, 0xff, 0xff],
        vec![0x45, 1, 0, 0, 0, 0, 0, 0],
        vec![0x45, 1, 0, 0, 0, 0, 0, 0, 0], // target past method
        vec![0x45, 1, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0x2a], // into table
        vec![0x2a, 0x45, 1, 0, 0, 0, 0, 0, 0, 0], // invalid unreachable switch
    ] {
        assert!(decode(&bytes).is_err(), "{bytes:?}");
    }
}

#[test]
fn leave_forms_preserve_targets_and_endfinally() {
    assert_eq!(decode(&[0xde, 0, 0xdc]).unwrap()[0].operation, Op::Leave(2));
    assert_eq!(
        decode(&[0xdd, 0, 0, 0, 0, 0xdc]).unwrap()[0].operation,
        Op::Leave(5)
    );
    assert_eq!(decode(&[0xdc]).unwrap()[0].operation, Op::EndFinally);
    for code in [&[0xdd, 0][..], &[0xde, 255], &[0xde, 1, 0xdc]] {
        assert!(decode(code).is_err());
    }
}

#[test]
fn callable_instructions_preserve_standard_tokens() {
    let code = decode(&[
        0x14, 0xfe, 6, 1, 0, 0, 6, 0x73, 1, 0, 0, 10, 0x6f, 2, 0, 0, 10, 0x2a,
    ])
    .unwrap();
    assert_eq!(
        code.iter().map(|i| i.offset).collect::<Vec<_>>(),
        [0, 1, 7, 12, 17]
    );
    assert_eq!(code[1].operation, Op::LoadFunction(0x06000001));
    assert_eq!(code[3].operation, Op::CallVirtual(0x0a000002));
    for token in [0x06000000u32, 0x04000001, 0x2b000000] {
        for opcode in [&[0xfe, 6][..], &[0x6f][..]] {
            let mut bytes = opcode.to_vec();
            bytes.extend(token.to_le_bytes());
            assert!(decode(&bytes).is_err());
        }
    }
    assert_eq!(
        decode(&[0x28, 1, 0, 0, 0x2b]).unwrap()[0].operation,
        Op::Call(0x2b000001)
    );
    assert_eq!(
        decode(&[0x6f, 1, 0, 0, 0x2b]).unwrap()[0].operation,
        Op::CallVirtual(0x2b000001)
    );
    assert_eq!(
        decode(&[0xfe, 6, 1, 0, 0, 0x2b]).unwrap()[0].operation,
        Op::LoadFunction(0x2b000001)
    );
    assert_eq!(decode(&[0x7a]).unwrap()[0].operation, Op::Throw);
}

#[test]
fn managed_slot_address_encodings_preserve_offsets_and_indices() {
    let body = decode(&[
        0x0f, 255, 0x12, 254, 0xfe, 0x0a, 0, 1, 0xfe, 0x0d, 0xff, 0xff,
    ])
    .unwrap();
    assert_eq!(
        body.iter().map(|i| i.offset).collect::<Vec<_>>(),
        [0, 2, 4, 8]
    );
    assert_eq!(
        body.iter().map(|i| i.operation.clone()).collect::<Vec<_>>(),
        [
            Op::LoadArgumentAddress(255),
            Op::LoadLocalAddress(254),
            Op::LoadArgumentAddress(256),
            Op::LoadLocalAddress(65535),
        ]
    );
}

#[test]
fn castclass_requires_a_complete_non_nil_type_token() {
    assert_eq!(
        decode(&[0x74, 2, 0, 0, 2]).unwrap()[0].operation,
        Op::CastClass(0x02000002)
    );
    for bytes in [
        &[0x74, 2, 0, 0][..],
        &[0x74, 0, 0, 0, 2],
        &[0x74, 1, 0, 0, 6],
    ] {
        assert!(decode(bytes).is_err());
    }
}

#[test]
fn narrow_conversions_preserve_standard_opcode_offsets() {
    let body = decode(&[0x67, 0xd2, 0x68, 0xd1, 0x69, 0x2a]).unwrap();
    assert_eq!(
        body.iter().map(|i| i.offset).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5]
    );
    assert_eq!(
        body.iter().map(|i| i.operation.clone()).collect::<Vec<_>>(),
        [
            Op::ConvertInt8,
            Op::ConvertUInt8,
            Op::ConvertInt16,
            Op::ConvertUInt16,
            Op::ConvertInt32,
            Op::Return
        ]
    );
}

#[test]
fn typed_storage_opcodes_preserve_tokens_and_reject_truncation() {
    for (opcode, operation) in [
        (0x71, Op::LoadObject(0x02000002)),
        (0x81, Op::StoreObject(0x02000002)),
    ] {
        let bytes = [opcode, 2, 0, 0, 2];
        assert_eq!(decode(&bytes).unwrap()[0].operation, operation);
        for length in 1..5 {
            assert!(decode(&bytes[..length]).is_err());
        }
    }
}

#[test]
fn isinst_requires_a_complete_non_nil_type_token() {
    for table in [1, 2, 0x1b] {
        assert_eq!(
            decode(&[0x75, 2, 0, 0, table]).unwrap()[0].operation,
            Op::IsInstance(((table as u32) << 24) | 2)
        );
    }
    for bytes in [
        &[0x75, 2, 0, 0][..],
        &[0x75, 0, 0, 0, 2],
        &[0x75, 1, 0, 0, 6],
    ] {
        assert!(decode(bytes).is_err());
    }
}

#[test]
fn boxing_opcodes_require_non_nil_type_tokens() {
    assert_eq!(
        decode(&[0x8c, 2, 0, 0, 2]).unwrap()[0].operation,
        Op::BoxValue(0x02000002)
    );
    assert_eq!(
        decode(&[0xa5, 2, 0, 0, 2]).unwrap()[0].operation,
        Op::UnboxAny(0x02000002)
    );
    for opcode in [0x8c, 0xa5] {
        assert!(decode(&[opcode, 2, 0, 0]).is_err());
        assert!(decode(&[opcode, 0, 0, 0, 2]).is_err());
        assert!(decode(&[opcode, 2, 0, 0, 6]).is_err());
    }
}

#[test]
fn array_length_preserves_the_standard_cli_opcode() {
    assert_eq!(
        decode(&[0x8e, 0x69, 0x2a])
            .unwrap()
            .iter()
            .map(|i| i.operation.clone())
            .collect::<Vec<_>>(),
        [Op::ArrayLength, Op::ConvertInt32, Op::Return]
    );
}

#[test]
fn floating_conversion_opcodes_decode() {
    assert_eq!(
        decode(&[0x6b, 0x6c, 0x76])
            .unwrap()
            .iter()
            .map(|i| i.operation.clone())
            .collect::<Vec<_>>(),
        [
            Op::ConvertFloat32,
            Op::ConvertFloat64,
            Op::ConvertFloatUnsigned
        ]
    );
}

#[test]
fn checked_conversion_opcodes_preserve_target_and_source_signedness() {
    use neoclr::cil::{Operation, decode};
    assert_eq!(
        decode(&[0xb3]).unwrap()[0].operation,
        Operation::CheckedInt8
    );
    assert_eq!(
        decode(&[0xb4]).unwrap()[0].operation,
        Operation::CheckedUInt8
    );
    assert_eq!(
        decode(&[0xb5]).unwrap()[0].operation,
        Operation::CheckedInt16
    );
    assert_eq!(
        decode(&[0xb6]).unwrap()[0].operation,
        Operation::CheckedUInt16
    );
    assert_eq!(
        decode(&[0xb7]).unwrap()[0].operation,
        Operation::CheckedInt32
    );
    assert_eq!(
        decode(&[0xb8]).unwrap()[0].operation,
        Operation::CheckedUInt32
    );
    assert_eq!(
        decode(&[0xb9]).unwrap()[0].operation,
        Operation::CheckedInt64
    );
    assert_eq!(
        decode(&[0xba]).unwrap()[0].operation,
        Operation::CheckedUInt64
    );
    assert_eq!(
        decode(&[0xd4]).unwrap()[0].operation,
        Operation::CheckedNativeInt
    );
    assert_eq!(
        decode(&[0xd5]).unwrap()[0].operation,
        Operation::CheckedNativeUInt
    );
    assert_eq!(
        decode(&[0x82]).unwrap()[0].operation,
        Operation::CheckedInt8Unsigned
    );
    assert_eq!(
        decode(&[0x86]).unwrap()[0].operation,
        Operation::CheckedUInt8Unsigned
    );
    assert_eq!(
        decode(&[0x83]).unwrap()[0].operation,
        Operation::CheckedInt16Unsigned
    );
    assert_eq!(
        decode(&[0x87]).unwrap()[0].operation,
        Operation::CheckedUInt16Unsigned
    );
    assert_eq!(
        decode(&[0x84]).unwrap()[0].operation,
        Operation::CheckedInt32Unsigned
    );
    assert_eq!(
        decode(&[0x88]).unwrap()[0].operation,
        Operation::CheckedUInt32Unsigned
    );
    assert_eq!(
        decode(&[0x85]).unwrap()[0].operation,
        Operation::CheckedInt64Unsigned
    );
    assert_eq!(
        decode(&[0x89]).unwrap()[0].operation,
        Operation::CheckedUInt64Unsigned
    );
    assert_eq!(
        decode(&[0x8a]).unwrap()[0].operation,
        Operation::CheckedNativeIntUnsigned
    );
    assert_eq!(
        decode(&[0x8b]).unwrap()[0].operation,
        Operation::CheckedNativeUIntUnsigned
    );
}

#[test]
fn constrained_calls_preserve_atomic_prefix_boundaries() {
    for opcode in [0x28, 0x6f] {
        let bytes = [0xfe, 0x16, 1, 0, 0, 0x1b, opcode, 1, 0, 0, 6, 0x2a];
        let body = decode(&bytes).unwrap();
        assert_eq!(
            body[0].operation,
            Op::ConstrainedCall {
                implementing_type: 0x1b000001,
                method: 0x06000001,
                instance: opcode == 0x6f,
            }
        );
        assert_eq!(body[1].offset, 11);
        let mut branch = vec![0x2b, 6]; // Targets call inside prefix, not its start.
        branch.extend_from_slice(&bytes);
        assert!(decode(&branch).is_err());

        for end in 1..11 {
            assert!(decode(&bytes[..end]).is_err());
        }
        let mut invalid = bytes;
        invalid[6] = 0; // A prefix cannot be separated from its call.
        assert!(decode(&invalid).is_err());
        invalid = bytes;
        invalid[2] = 0; // Nil implementing type.
        assert!(decode(&invalid).is_err());
        invalid = bytes;
        invalid[7] = 0; // Nil target.
        assert!(decode(&invalid).is_err());
    }
}
