#[path = "support/cli_functions.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
#[test]
fn raven_forwards_structural_callables_without_changing_targets() {
    let library = metadata_container::decode(fixture::LIBRARY).unwrap();
    for function in &library.functions {
        assert!(
            matches!(&function.body[0], neoclr::metadata::Instruction::LoadTypeToken(ty) if ty == &function.parameters[0])
        );
    }
    for nested in [false, true] {
        let host = fixture::host(nested);
        let program = LoadedProgram::with_modules(
            &host,
            neoclr::library::system().unwrap(),
            &[
                library.clone(),
                metadata_container::decode(fixture::CONSUMER).unwrap(),
            ],
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}
#[test]
fn function_signature_contract_rejects_invalid_encodings() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-functions/report.json")).unwrap();
    let blob = report["Blob"].as_u64().unwrap() as usize;
    let feature = report["Feature"].as_u64().unwrap() as usize;
    for (offset, value) in [
        (blob + 2, 0x10),
        (blob + 3, 17),
        (blob + 5, 1),
        (feature, fixture::LIBRARY[feature] & !32),
    ] {
        let mut image = fixture::LIBRARY.to_vec();
        image[offset] = value;
        assert!(metadata_container::decode(&image).is_err());
    }
}
