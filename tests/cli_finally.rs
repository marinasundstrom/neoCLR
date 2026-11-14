#[path = "support/cli_finally.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
#[test]
fn raven_imports_normal_exit_finally() {
    for (consumer, library) in [
        (fixture::CONSUMER, fixture::LIBRARY),
        (fixture::AUTHORED_CONSUMER, fixture::AUTHORED_LIBRARY),
    ] {
        for (name, input, expected) in fixture::cases() {
            let host = fixture::host(name, input);
            let program = LoadedProgram::with_modules(
                &host,
                neoclr::library::system().unwrap(),
                &[
                    metadata_container::decode(consumer).unwrap(),
                    metadata_container::decode(library).unwrap(),
                ],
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
fn rejects_invalid_or_unimplemented_cleanup_without_guest_exceptions() {
    let reports: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-finally/bodies.json")).unwrap();
    let row = &reports[0];
    let code = row["Code"].as_u64().unwrap() as usize;
    let section = row["Section"].as_u64().unwrap() as usize;
    let handler = row["Handler"].as_u64().unwrap() as usize;
    for (offset, replacement) in [
        (code + 4, 0x2b),           // branch cannot replace leave across a boundary
        (code + 4, 0x2a),           // ret in try
        (code + handler + 3, 0x5b), // division could fault
        (code + handler + 5, 0x00), // missing endfinally
        (code + handler + 4, 0x00), // cleanup leaves a value on the stack
        (section + 4, 4),           // fault clause: inspectable, not executable
        (section + 8, 5),           // try ends inside an instruction
        (section + 11, 0),          // zero handler length
        (section + 1, 15),          // incomplete small clause
    ] {
        let mut image = fixture::LIBRARY.to_vec();
        image[offset] = replacement;
        assert!(
            metadata_container::decode(&image).is_err(),
            "offset {offset}, byte {replacement}"
        );
    }
}

#[test]
fn exposes_small_and_fat_cli_finally_clauses() {
    use neoclr::pe::{ExceptionKind, Image, Profile};
    let image = Image::parse(fixture::LIBRARY, Profile::StaticCallsV1).unwrap();
    let reports: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-finally/bodies.json")).unwrap();
    for row in reports.as_array().unwrap() {
        let body = image
            .method_body(row["Rva"].as_u64().unwrap() as u32)
            .unwrap();
        assert_eq!(body.exception_regions.len(), 1);
        let region = &body.exception_regions[0];
        assert_eq!(region.kind, ExceptionKind::Finally);
        assert_eq!(region.try_offset, 0);
        assert_eq!(region.handler_length, 6);
    }
}

#[test]
fn metadata_inspection_preserves_other_clause_kinds_and_chained_sections() {
    use neoclr::pe::{ExceptionKind, Image, Profile};
    let row: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-finally/bodies.json")).unwrap();
    let section = row[0]["Section"].as_u64().unwrap() as usize;
    let rva = row[0]["Rva"].as_u64().unwrap() as u32;
    for (flag, payload, expected) in [
        (0u16, 0x01000001u32, ExceptionKind::Catch(0x01000001)),
        (1, 0, ExceptionKind::Filter(0)),
        (4, 0, ExceptionKind::Fault),
    ] {
        let mut bytes = fixture::LIBRARY.to_vec();
        bytes[section + 4..section + 6].copy_from_slice(&flag.to_le_bytes());
        bytes[section + 12..section + 16].copy_from_slice(&payload.to_le_bytes());
        let image = Image::parse(&bytes, Profile::StaticCallsV1).unwrap();
        assert_eq!(
            image.method_body(rva).unwrap().exception_regions[0].kind,
            expected
        );
        assert!(metadata_container::decode(&bytes).is_err());
    }
    let mut bytes = fixture::LIBRARY.to_vec();
    bytes.copy_within(section..section + 16, section + 16);
    bytes[section] |= 0x80;
    let image = Image::parse(&bytes, Profile::StaticCallsV1).unwrap();
    assert_eq!(image.method_body(rva).unwrap().exception_regions.len(), 2);
    assert!(metadata_container::decode(&bytes).is_err());
}
