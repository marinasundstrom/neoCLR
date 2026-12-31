#[path = "support/cli_reference_branches.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
#[test]
fn raven_reference_branches_preserve_identity_and_null_behavior() {
    for image in [fixture::CONSUMER, fixture::NATIVE] {
        let consumer = if image.starts_with(b"NEOX") {
            metadata_container::decode_envelope(image)
        } else {
            metadata_container::decode(image)
        }
        .unwrap();
        for (name, scenario, expected) in fixture::cases() {
            let host = fixture::host(image, name, scenario);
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
                "{name} scenario {scenario}"
            );
        }
    }
}

fn image(code: &[u8]) -> Vec<u8> {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-reference-branches/bodies.json")).unwrap();
    let offset = report[0]["Offset"].as_u64().unwrap() as usize;
    assert!(code.len() <= report[0]["Length"].as_u64().unwrap() as usize);
    let mut bytes = include_bytes!("fixtures/cli-reference-branches/flow.dll").to_vec();
    bytes[offset - 10..offset - 8].copy_from_slice(&2u16.to_le_bytes());
    bytes[offset - 8..offset - 4].copy_from_slice(&(code.len() as u32).to_le_bytes());
    bytes[offset..offset + code.len()].copy_from_slice(code);
    bytes
}
fn execute(code: &[u8], scenario: usize) -> i32 {
    let bytes = image(code);
    let consumer = metadata_container::decode(&bytes).unwrap();
    let host = fixture::host(&bytes, "Same", scenario);
    let program =
        LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &[consumer])
            .unwrap();
    program.verify().unwrap();
    match program.run(Limits::default()).unwrap().value {
        Value::Int32(value) => value,
        other => panic!("{other:?}"),
    }
}
#[test]
fn cli_reference_branches_and_literal_null_follow_identity_semantics() {
    for scenario in 0..5 {
        let same = scenario == 0 || scenario == 2;
        let null = scenario == 2 || scenario == 3;
        for short in [0x2e, 0x33] {
            for long in [false, true] {
                let mut code = vec![0x02, 0x03, if long { short + 13 } else { short }];
                if long {
                    code.extend(2i32.to_le_bytes());
                } else {
                    code.push(2);
                }
                code.extend([0x16, 0x2a, 0x17, 0x2a]);
                assert_eq!(
                    execute(&code, scenario),
                    i32::from(if short == 0x2e { same } else { !same })
                );
            }
        }
        assert_eq!(
            execute(&[0x02, 0x03, 0xfe, 1, 0x2a], scenario),
            i32::from(same)
        );
        assert_eq!(
            execute(&[0x02, 0x14, 0xfe, 1, 0x2a], scenario),
            i32::from(null)
        );
        assert_eq!(
            execute(&[0x14, 0x02, 0xfe, 1, 0x2a], scenario),
            i32::from(null)
        );
        assert_eq!(
            execute(&[0x02, 0x14, 0xfe, 3, 0x2a], scenario),
            i32::from(!null)
        );
        for branch in [0x2c, 0x2d] {
            assert_eq!(
                execute(&[0x02, branch, 2, 0x16, 0x2a, 0x17, 0x2a], scenario),
                i32::from(if branch == 0x2c { null } else { !null })
            );
        }
    }
    assert_eq!(execute(&[0x14, 0x25, 0xfe, 1, 0x2a], 0), 1);
    assert_eq!(execute(&[0x14, 0x26, 0x17, 0x2a], 0), 1);
    assert_eq!(execute(&[0x14, 0x2c, 2, 0x16, 0x2a, 0x17, 0x2a], 0), 1);
    for code in [
        vec![0x02, 0x03, 0x30, 0, 0x16, 0x2a], // Object ordering is invalid.
        vec![0x02, 0x16, 0xfe, 1, 0x2a],       // Integer zero isn't null.
        vec![0x02, 0x03, 0xfe, 3, 0x2a], // General cgt.un object pairs outside bounded profile.
        vec![0x14, 0x2a],
    ] {
        // This fixture returns Int32; literal null is not a value-type default.
        assert!(
            metadata_container::decode(&image(&code)).is_err(),
            "{code:?}"
        );
    }
}
