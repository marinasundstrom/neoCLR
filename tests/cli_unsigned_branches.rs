#[path = "support/cli_unsigned_branches.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_unsigned_branches_preserve_integer_ordering() {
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
                expected
                    .map(Value::Int32)
                    .ok_or(neoclr::FaultCode::DivideByZero),
                "{name} {arguments:?}"
            );
        }
    }
}

#[test]
fn raven_bodies_contain_direct_comparison_branches() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-unsigned-branches/bodies.json")).unwrap();
    let mut unsigned = false;
    for body in report.as_array().unwrap() {
        if body["Name"] == "Echo" {
            continue;
        }
        let offset = body["Offset"].as_u64().unwrap() as usize;
        let length = body["Length"].as_u64().unwrap() as usize;
        let instructions =
            neoclr::cil::decode(&fixture::CONSUMER[offset..offset + length]).unwrap();
        unsigned |= instructions.iter().any(|instruction| {
            matches!(
                instruction.operation,
                neoclr::cil::Operation::BranchCompare(
                    neoclr::cil::Comparison::LessUnsigned
                        | neoclr::cil::Comparison::LessOrEqualUnsigned
                        | neoclr::cil::Comparison::GreaterUnsigned
                        | neoclr::cil::Comparison::GreaterOrEqualUnsigned,
                    _
                )
            )
        });
        assert!(
            instructions.iter().any(|instruction| matches!(
                instruction.operation,
                neoclr::cil::Operation::BranchCompare(_, _)
            )),
            "{}",
            body["Name"]
        );
    }
    assert!(unsigned, "Raven emitted no unsigned comparison branch");
}

#[test]
fn uint32_declarations_survive_both_formats() {
    for image in [fixture::CONSUMER, fixture::NATIVE] {
        let consumer = if image.starts_with(b"NEOX") {
            metadata_container::decode_envelope(image)
        } else {
            metadata_container::decode(image)
        }
        .unwrap();
        assert!(
            consumer
                .functions
                .iter()
                .any(|f| f.returns == neoclr::metadata::Type::UInt32
                    && f.parameters == vec![neoclr::metadata::Type::UInt32])
        );
        assert!(
            consumer
                .functions
                .iter()
                .any(|f| f.locals.contains(&neoclr::metadata::Type::UInt32))
        );
    }
}
