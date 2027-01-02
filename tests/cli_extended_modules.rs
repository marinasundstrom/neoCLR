#[path = "support/cli_extended.rs"]
mod tuple;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};
const LIBRARY: &[u8] = include_bytes!("fixtures/cli-modules/module-library.dll");
const RAVEN: &[u8] = include_bytes!("fixtures/cli-modules/TupleConsumer.dll");

#[test]
fn explicit_modules_survive_csharp_and_raven_persistence() {
    let library = metadata_container::decode(LIBRARY).unwrap();
    let names = &library.assemblies[0]
        .declaration_modules
        .as_ref()
        .unwrap()
        .names;
    assert_eq!(names, &["", "Example.Empty.Child", "Example.Values"]);
    let consumer = metadata_container::decode(RAVEN).unwrap();
    let names = &consumer.assemblies[0]
        .declaration_modules
        .as_ref()
        .unwrap()
        .names;
    assert!(names.contains(&"Example.App".to_owned()));
    assert!(names.contains(&"Example.Empty".to_owned()));
    assert!(!names.contains(&"Example".to_owned()));
    assert_eq!(consumer.functions[0].namespace, "Example.App");
    let host = tuple::wrapper();
    let library = metadata_container::decode(tuple::LIBRARY).unwrap();
    let program = LoadedProgram::with_modules(
        &host,
        neoclr::library::system().unwrap(),
        &[consumer, library],
    )
    .unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(84)
    );
}

#[test]
fn invalid_manifest_features_counts_names_and_ownership_are_rejected() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-modules/module-report.json")).unwrap();
    let extension = report["ExtensionOffset"].as_u64().unwrap() as usize;
    let count = report["CountOffset"].as_u64().unwrap() as usize;
    let unrelated = report["UnrelatedName"].as_u64().unwrap() as u32;
    let features = u32::from_le_bytes(LIBRARY[extension + 8..extension + 12].try_into().unwrap());
    // The callable feature (bit 5) is supported even when no signature uses it.
    let mut callable = LIBRARY.to_vec();
    callable[extension + 8..extension + 12].copy_from_slice(&(features | (1 << 5)).to_le_bytes());
    metadata_container::decode(&callable).unwrap();

    for (offset, value) in [
        (extension + 8, 3u32),
        (extension + 8, features | (1 << 31)), // Unknown required feature.
        (count, 4097),
        (count + 8, 0),
        (count + 12, 0),
        (count + 8, u32::MAX),
        (count + 12, unrelated),
    ] {
        let mut bad = LIBRARY.to_vec();
        bad[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(
            metadata_container::decode(&bad).is_err(),
            "accepted {offset}/{value}"
        );
    }
}
