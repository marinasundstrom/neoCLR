use neoclr::{Limits, LoadedProgram, Value, metadata_container};
const IMAGE: &[u8] = include_bytes!("fixtures/cli-authoritative/scalar.dll");
fn report(key: &str) -> usize {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-authoritative/report.json")).unwrap();
    report[key].as_u64().unwrap() as usize
}
fn u32_at(data: &[u8], at: usize) -> usize {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize
}
fn stream(data: &[u8], wanted: &str) -> (usize, usize) {
    let root = report("MetadataOffset");
    let version = u32_at(data, root + 12);
    let count = u16::from_le_bytes(
        data[root + 18 + version..root + 20 + version]
            .try_into()
            .unwrap(),
    );
    let mut at = root + 20 + version;
    for _ in 0..count {
        let start = at + 8;
        let end = start + data[start..].iter().position(|b| *b == 0).unwrap();
        if &data[start..end] == wanted.as_bytes() {
            return (root + u32_at(data, at), at);
        }
        at = start + ((end - start + 4) & !3);
    }
    panic!("missing stream {wanted}")
}
fn run(data: &[u8]) -> Value {
    let module = metadata_container::load(data).unwrap();
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    program.run(Limits::default()).unwrap().value
}
fn rejects(data: &[u8], reason: &str) {
    let message = metadata_container::decode(data).unwrap_err().to_string();
    assert!(message.contains(reason), "{message}; expected {reason}");
}
#[test]
fn ordinary_cli_tables_and_bodies_execute_without_a_native_payload() {
    assert!(!IMAGE.windows(4).any(|bytes| bytes == b"#Neo"));
    let module = metadata_container::decode(IMAGE).unwrap();
    assert_eq!(module.name, "ScalarCli");
    assert_eq!(module.revision.as_deref(), Some("1.0.0.0"));
    assert_eq!(module.entry, "Main");
    assert_eq!(
        module.functions[0].origin.as_ref().unwrap().token,
        0x06000001
    );
    assert_eq!(
        module.functions[1].origin.as_ref().unwrap().token,
        0x06000002
    );
    assert_eq!(run(IMAGE), Value::Int32(42));
    let modules = neoclr::assembler::read_modules(
        &[neoclr::assembler::ModuleInput::MetadataPe(IMAGE)],
        neoclr::library::system().unwrap(),
    )
    .unwrap();
    assert_eq!(modules[0].functions.len(), 2);
}
#[test]
fn cli_body_bytes_are_authoritative() {
    let mut image = IMAGE.to_vec();
    image[report("MainCodeOffset") + 1] = 43;
    assert_eq!(run(&image), Value::Int32(43));
}
#[test]
fn signatures_and_declared_stack_are_enforced_before_execution() {
    let mut image = IMAGE.to_vec();
    let blob = stream(&image, "#Blob").0;
    // Blob length, default convention, parameter count, return type.
    image[blob + report("MainSignatureOffset") + 3] = 1;
    rejects(&image, "return stack");
    let mut image = IMAGE.to_vec();
    image[report("MainBodyOffset") + 2..report("MainBodyOffset") + 4].fill(0);
    rejects(&image, "maxstack");
    let mut image = IMAGE.to_vec();
    image[report("MainCodeOffset")] = 0x26;
    rejects(&image, "underflow");
}
#[test]
fn local_initialization_is_cli_semantics_not_an_implicit_runtime_default() {
    let mut image = IMAGE.to_vec();
    let body = report("MainBodyOffset");
    image[body + 4..body + 8].copy_from_slice(&2u32.to_le_bytes());
    image[body + 12..body + 14].copy_from_slice(&[0x06, 0x2a]);
    assert_eq!(run(&image), Value::Int32(0));
    image[body] &= !0x10;
    rejects(&image, "uninitialized");
}
#[test]
fn tokens_and_heap_bounds_are_checked() {
    let mut image = IMAGE.to_vec();
    image[report("MainCodeOffset") + 3..report("MainCodeOffset") + 7]
        .copy_from_slice(&0x06000003u32.to_le_bytes());
    rejects(&image, "unknown method token");
    let mut image = IMAGE.to_vec();
    // Independent fixture uses small heaps: 5 row counts, a Module row, a TypeDef row.
    let method = stream(&image, "#~").0 + 24 + 5 * 4 + 10 + 14;
    image[method + 8..method + 10].copy_from_slice(&u16::MAX.to_le_bytes());
    rejects(&image, "string index");
    let mut image = IMAGE.to_vec();
    image[method + 10..method + 12].copy_from_slice(&u16::MAX.to_le_bytes());
    rejects(&image, "blob index");
}
#[test]
fn unsupported_semantics_are_rejected_instead_of_silently_ignored() {
    let mut image = IMAGE.to_vec();
    let tables = stream(&image, "#~").0;
    image[tables + 8] |= 1 << 3; // FieldPtr: unoptimized indirection is outside this #~ profile.
    rejects(&image, "unsupported table");
    let mut image = IMAGE.to_vec();
    let directory = stream(&image, "#US").1;
    image[directory + 8..directory + 11].copy_from_slice(b"#XX");
    rejects(&image, "unsupported metadata stream");
    let mut image = IMAGE.to_vec();
    let directory = stream(&image, "#GUID").1;
    image[directory + 8..directory + 14].copy_from_slice(b"#Neo\0\0");
    // A recognized extension stream must never be retried as ordinary CLI.
    assert!(metadata_container::decode(&image).is_err());
}
#[test]
fn all_truncations_and_overlapping_streams_fail() {
    for count in 0..IMAGE.len() {
        assert!(
            metadata_container::decode(&IMAGE[..count]).is_err(),
            "{count}"
        );
    }
    let mut image = IMAGE.to_vec();
    let (_, directory) = stream(&image, "#Blob");
    image[directory..directory + 4].fill(0);
    rejects(&image, "overlapping");
}
#[test]
fn command_line_accepts_the_same_ordinary_cli_image() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_neoclr"))
        .arg("run")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/cli-authoritative/scalar.dll"
        ))
        .args(["--execution", "interpreter", "--show-result"])
        .output()
        .unwrap();
    assert!(
        result.status.code() == Some(42),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("42"),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn cli_void_is_no_result_rather_than_an_inhabited_unit_return() {
    let mut image = IMAGE.to_vec();
    let blob = stream(&image, "#Blob").0;
    image[blob + report("MainSignatureOffset") + 3] = 1;
    let body = report("MainBodyOffset");
    image[body + 4..body + 8].copy_from_slice(&1u32.to_le_bytes());
    image[body + 12] = 0x2a;
    let module = metadata_container::load(&image).unwrap();
    assert!(module.functions[1].no_result);
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    assert_eq!(program.run(Limits::default()).unwrap().value, Value::Void);
}

#[test]
fn ordinary_cli_arithmetic_uses_the_same_wrapping_lowering() {
    for (operations, expected) in [
        (vec![0x1f, 20, 0x1f, 22, 0x58, 0x2a], 42),
        (vec![0x1f, 50, 0x1e, 0x59, 0x2a], 42),
        (vec![0x1c, 0x1d, 0x5a, 0x2a], 42),
        (vec![0x1f, 214, 0x65, 0x2a], 42),
        (vec![0x20, 255, 255, 255, 127, 0x17, 0x58, 0x2a], i32::MIN),
    ] {
        let mut image = IMAGE.to_vec();
        let body = report("MainBodyOffset");
        let code = report("MainCodeOffset");
        image[body + 2..body + 4].copy_from_slice(&2u16.to_le_bytes());
        image[body + 4..body + 8].copy_from_slice(&(operations.len() as u32).to_le_bytes());
        image[code..code + operations.len()].copy_from_slice(&operations);
        assert_eq!(run(&image), Value::Int32(expected));
    }
}

#[test]
fn ordinary_cli_bitwise_uses_the_same_lowering() {
    for (operations, expected) in [
        (vec![0x1f, 63, 0x1f, 42, 0x5f, 0x2a], 42),
        (vec![0x1f, 32, 0x1f, 10, 0x60, 0x2a], 42),
        (vec![0x1f, 63, 0x1f, 21, 0x61, 0x2a], 42),
        (vec![0x16, 0x66, 0x2a], -1),
    ] {
        let mut image = IMAGE.to_vec();
        let body = report("MainBodyOffset");
        let code = report("MainCodeOffset");
        image[body + 2..body + 4].copy_from_slice(&2u16.to_le_bytes());
        image[body + 4..body + 8].copy_from_slice(&(operations.len() as u32).to_le_bytes());
        image[code..code + operations.len()].copy_from_slice(&operations);
        assert_eq!(run(&image), Value::Int32(expected));
    }
}

#[test]
fn ordinary_cli_shifts_preserve_sign_and_mask_counts() {
    for (operations, expected) in [
        (vec![0x1f, 21, 0x17, 0x62, 0x2a], 42),
        (vec![0x1f, 253, 0x17, 0x63, 0x2a], -2),
        (vec![0x17, 0x15, 0x62, 0x2a], i32::MIN),
        (vec![0x1f, 214, 0x1f, 32, 0x63, 0x2a], -42),
    ] {
        let mut image = IMAGE.to_vec();
        let body = report("MainBodyOffset");
        let code = report("MainCodeOffset");
        image[body + 2..body + 4].copy_from_slice(&2u16.to_le_bytes());
        image[body + 4..body + 8].copy_from_slice(&(operations.len() as u32).to_le_bytes());
        image[code..code + operations.len()].copy_from_slice(&operations);
        assert_eq!(run(&image), Value::Int32(expected));
    }
}

#[test]
fn ordinary_cli_signed_division_preserves_results_and_faults() {
    for (operations, expected) in [
        (vec![0x1f, 249, 0x19, 0x5b, 0x2a], Ok(Value::Int32(-2))),
        (vec![0x1f, 249, 0x19, 0x5d, 0x2a], Ok(Value::Int32(-1))),
        (
            vec![0x17, 0x16, 0x5b, 0x2a],
            Err(neoclr::FaultCode::DivideByZero),
        ),
        (
            vec![0x17, 0x16, 0x5d, 0x2a],
            Err(neoclr::FaultCode::DivideByZero),
        ),
    ] {
        let mut image = IMAGE.to_vec();
        let body = report("MainBodyOffset");
        let code = report("MainCodeOffset");
        image[body + 2..body + 4].copy_from_slice(&2u16.to_le_bytes());
        image[body + 4..body + 8].copy_from_slice(&(operations.len() as u32).to_le_bytes());
        image[code..code + operations.len()].copy_from_slice(&operations);
        let module = metadata_container::decode(&image).unwrap();
        let program = LoadedProgram::new(&module).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .run(Limits::default())
                .map(|execution| execution.value)
                .map_err(|fault| fault.code),
            expected
        );
    }
}
