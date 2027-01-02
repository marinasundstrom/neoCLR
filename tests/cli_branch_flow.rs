use neoclr::{Limits, LoadedProgram, Value, metadata_container};

fn image(code: &[u8], max_stack: u16, init: bool) -> Vec<u8> {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-branches/flow-report.json")).unwrap();
    let body = report["BodyOffset"].as_u64().unwrap() as usize;
    let start = report["CodeOffset"].as_u64().unwrap() as usize;
    assert!(code.len() <= report["Capacity"].as_u64().unwrap() as usize);
    let mut image = include_bytes!("fixtures/cli-branches/flow.dll").to_vec();
    image[body] = (image[body] & !0x10) | if init { 0x10 } else { 0 };
    image[body + 2..body + 4].copy_from_slice(&max_stack.to_le_bytes());
    image[body + 4..body + 8].copy_from_slice(&(code.len() as u32).to_le_bytes());
    image[start..start + code.len()].copy_from_slice(code);
    image
}

#[test]
fn short_branches_nops_joins_and_dead_bytes_preserve_execution() {
    for (code, expected, init) in [
        // brtrue chooses a NOP target; both paths carry one I4 into ret.
        (
            vec![0x17, 0x2d, 4, 0x1f, 7, 0x2b, 3, 0, 0x1f, 42, 0x2a],
            42,
            false,
        ),
        // Branch over unreachable, valid instructions (including stack underflow).
        (vec![0x2b, 2, 0x26, 0x2a, 0x1f, 42, 0x2a], 42, false),
        // Explicit CLI initlocals remains effective across branch translation.
        (vec![0x2b, 0, 0x06, 0x2a], 0, true),
        // A backedge reuses the initialized local until it reaches three.
        (
            vec![
                0x16, 0x0a, 0x06, 0x17, 0x58, 0x0a, 0x06, 0x19, 0xfe, 4, 0x2d, 0xf6, 0x06, 0x2a,
            ],
            3,
            false,
        ),
    ] {
        let module = metadata_container::decode(&image(&code, 2, init)).unwrap();
        let program = LoadedProgram::new(&module).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
}

#[test]
fn verifier_rejects_branch_paths_that_read_an_unassigned_local() {
    for code in [
        // Only one predecessor assigns the local.
        vec![0x17, 0x2d, 2, 0x17, 0x0a, 0x06, 0x2a],
        // A backedge cannot initialize the first read.
        vec![0x06, 0x26, 0x17, 0x0a, 0x2b, 0xfa],
    ] {
        let module = metadata_container::decode(&image(&code, 1, false)).unwrap();
        let error = neoclr::verify(&module).unwrap_err();
        assert!(
            error
                .message
                .contains("local is not initialized on every incoming path"),
            "{code:?}: {error}"
        );
    }
}

#[test]
fn decoder_rejects_bad_joins_maxstack_and_fallthrough() {
    for (code, max_stack, message) in [
        // Same height, incompatible I4 and runtime type handle at a common pop.
        (
            vec![
                0x17, 0x2d, 3, 0x17, 0x2b, 5, 0xd0, 1, 0, 0, 0x1b, 0x26, 0x16, 0x2a,
            ],
            1,
            "branch join",
        ),
        (
            vec![0x17, 0x2d, 3, 0x17, 0x2b, 0, 0x26, 0x16, 0x2a],
            1,
            "underflow",
        ),
        (vec![0x17, 0x2d, 0, 0x16, 0x2a], 0, "maxstack"),
        (vec![0x17, 0x2d, 0, 0x00], 1, "fallthrough"),
        (vec![0x2d, 0, 0x16, 0x2a], 1, "underflow"),
        // Unsupported and invalid operands still reject in unreachable code.
        (
            vec![0x2b, 5, 0x28, 0xff, 0xff, 0, 6, 0x16, 0x2a],
            1,
            "method token",
        ),
        (vec![0x2b, 2, 0x11, 42, 0x16, 0x2a], 1, "local index"),
    ] {
        let error = metadata_container::decode(&image(&code, max_stack, false)).unwrap_err();
        assert!(error.message.contains(message), "{code:?}: {error}");
    }
}

#[test]
fn authored_long_branch_fixups_execute_after_round_trip() {
    let module = metadata_container::decode(include_bytes!(
        "fixtures/cli-branches/authored-branches.dll"
    ))
    .unwrap();
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn a_closed_loop_does_not_require_an_unreachable_return() {
    let module = metadata_container::decode(&image(&[0x2b, 0xfe], 0, false)).unwrap();
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    let error = program
        .run(Limits {
            instructions: 8,
            ..Limits::default()
        })
        .unwrap_err();
    assert!(error.message.contains("instruction"), "{error}");
}

#[test]
fn comparison_branches_consume_two_i4_values_in_both_encodings() {
    for (left, right) in [
        (-1i32, 0i32),
        (0, -1),
        (1, 1),
        (i32::MIN, i32::MAX),
        (i32::MAX, i32::MIN),
    ] {
        for (short, expected) in [
            (0x2e, left == right),
            (0x2f, left >= right),
            (0x30, left > right),
            (0x31, left <= right),
            (0x32, left < right),
            (0x33, left != right),
            (0x34, left as u32 >= right as u32),
            (0x35, left as u32 > right as u32),
            (0x36, left as u32 <= right as u32),
            (0x37, (left as u32) < right as u32),
        ] {
            for long in [false, true] {
                let mut code = vec![0x20];
                code.extend(left.to_le_bytes());
                code.push(0x20);
                code.extend(right.to_le_bytes());
                code.push(if long { short + 13 } else { short });
                if long {
                    code.extend(2i32.to_le_bytes());
                } else {
                    code.push(2);
                }
                code.extend([0x16, 0x2a, 0x17, 0x2a]);
                let module = metadata_container::decode(&image(&code, 2, false)).unwrap();
                let program = LoadedProgram::new(&module).unwrap();
                program.verify().unwrap();
                assert_eq!(
                    program.run(Limits::default()).unwrap().value,
                    Value::Int32(i32::from(expected)),
                    "{short:x} {long} {left} {right}"
                );
            }
        }
    }
    // Backward comparison branch: initialized counter reaches three.
    let module = metadata_container::decode(&image(
        &[
            0x16, 0x0a, 0x06, 0x17, 0x58, 0x0a, 0x06, 0x19, 0x32, 0xf8, 0x06, 0x2a,
        ],
        2,
        false,
    ))
    .unwrap();
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(3)
    );
    for code in [
        vec![0x17, 0x2e, 0, 0x16, 0x2a],
        vec![0xd0, 1, 0, 0, 0x1b, 0x17, 0x2e, 0, 0x16, 0x2a],
    ] {
        assert!(metadata_container::decode(&image(&code, 2, false)).is_err());
    }
}

#[test]
fn floating_branches_match_cli_ordered_and_unordered_predicates() {
    for (left, right) in [(f64::NAN, 0.0), (0.0, f64::NAN), (-0.0, 0.0)] {
        let unordered = left.is_nan() || right.is_nan();
        for (short, expected) in [
            (0x2e, left == right),
            (0x2f, left >= right),
            (0x30, left > right),
            (0x31, left <= right),
            (0x32, left < right),
            (0x33, left != right),
            (0x34, unordered || left >= right),
            (0x35, unordered || left > right),
            (0x36, unordered || left <= right),
            (0x37, unordered || left < right),
        ] {
            for single in [false, true] {
                for long in [false, true] {
                    let mut code = vec![];
                    for value in [left, right] {
                        if single {
                            code.push(0x22);
                            code.extend((value as f32).to_bits().to_le_bytes());
                        } else {
                            code.push(0x23);
                            code.extend(value.to_bits().to_le_bytes());
                        }
                    }
                    code.push(if long { short + 13 } else { short });
                    if long {
                        code.extend(2i32.to_le_bytes());
                    } else {
                        code.push(2);
                    }
                    code.extend([0x16, 0x2a, 0x17, 0x2a]);
                    let module = metadata_container::decode(&image(&code, 2, false)).unwrap();
                    let program = LoadedProgram::new(&module).unwrap();
                    program.verify().unwrap();
                    assert_eq!(
                        program.run(Limits::default()).unwrap().value,
                        Value::Int32(i32::from(expected)),
                        "{short:x} {single} {long} {left} {right}"
                    );
                }
            }
        }
    }
    // Integer and floating stack categories must not mix at a comparison.
    assert!(
        metadata_container::decode(&image(
            &[0x22, 0, 0, 0, 0, 0x16, 0x2e, 0, 0x16, 0x2a],
            2,
            false
        ))
        .is_err()
    );
    // Single and Double both load onto F, so this is a valid mixed-storage comparison.
    let module = metadata_container::decode(&image(
        &[
            0x22, 0, 0, 0, 0, 0x23, 0, 0, 0, 0, 0, 0, 0, 0, 0xfe, 1, 0x2a,
        ],
        2,
        false,
    ))
    .unwrap();
    assert_eq!(
        LoadedProgram::new(&module)
            .unwrap()
            .run(Limits::default())
            .unwrap()
            .value,
        Value::Int32(1)
    );
}
