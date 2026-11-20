#[path = "support/cli_inheritance.rs"]
mod fixture;
#[path = "support/cli_self.rs"]
mod self_fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn inherited_self_contracts_preserve_transitive_conformance() {
    for (image, namespace) in fixture::images() {
        let module = fixture::with_implementation(image, namespace);
        let program =
            LoadedProgram::with_modules(&module, neoclr::library::system().unwrap(), &[]).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let mut missing = module.clone();
        missing.functions.retain(|f| f.name != "Count.Copy");
        assert!(
            LoadedProgram::with_modules(&missing, neoclr::library::system().unwrap(), &[])
                .and_then(|p| p.verify())
                .is_err()
        );
    }
}

#[test]
fn invalid_interface_relationships_are_rejected() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-inheritance/report.json")).unwrap();
    let edges = report["Edges"].as_u64().unwrap() as usize;
    for (offset, value) in [(0, 1), (2, 12), (2, 20), (14, 12), (2, 9)] {
        let mut bad = fixture::CONTRACTS.to_vec();
        bad[edges + offset] = value;
        assert!(
            metadata_container::decode(&bad).is_err(),
            "mutation {offset}/{value}"
        );
    }
}
