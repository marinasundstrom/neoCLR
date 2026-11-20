#[path = "support/cli_self.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
#[test]
fn persisted_self_contracts_use_existing_substitution_and_dispatch() {
    for (image, namespace) in [
        (fixture::CONTRACTS, "Example"),
        (
            include_bytes!("fixtures/cli-self/RavenSelf.dll").as_slice(),
            "Example.SelfContracts",
        ),
    ] {
        for module in [
            fixture::with_implementation(image, namespace),
            fixture::with_direct_implementation(image, namespace),
        ] {
            let program =
                LoadedProgram::with_modules(&module, neoclr::library::system().unwrap(), &[])
                    .unwrap();
            program.verify().unwrap();
            assert_eq!(
                program.run(Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}
#[test]
fn self_requires_interface_ownership_and_feature_admission() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-self/report.json")).unwrap();
    let offset = |s: &str| report[s].as_u64().unwrap() as usize;
    for (pos, value) in [
        (
            offset("Feature"),
            fixture::CONTRACTS[offset("Feature")] & !64,
        ),
        (offset("GlobalBlob") + 3, 0x54),
        (offset("Blob") + 1, 0x20),
        (offset("Method"), 1),
        (offset("Method") + 7, 1),
    ] {
        let mut bytes = fixture::CONTRACTS.to_vec();
        bytes[pos] = value;
        assert!(metadata_container::decode(&bytes).is_err());
    }
}

#[test]
fn persisted_self_conformance_rejects_missing_and_mismatched_members() {
    for missing in [false, true] {
        let mut module = fixture::with_implementation(fixture::CONTRACTS, "Example");
        if missing {
            module.functions.retain(|f| f.name != "Count.Many");
        } else {
            module
                .functions
                .iter_mut()
                .find(|f| f.name == "Count.Copy")
                .unwrap()
                .returns = neoclr::metadata::Type::Int32;
        }
        let result = LoadedProgram::with_modules(&module, neoclr::library::system().unwrap(), &[])
            .and_then(|p| p.verify());
        assert!(result.is_err());
    }
}
