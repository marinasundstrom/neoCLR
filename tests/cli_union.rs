#[path = "support/cli_union.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container as container};
#[test]
fn union_alternatives_round_trip_across_assemblies_with_existing_value_semantics() {
    for boolean in [false, true] {
        let host = fixture::wrapper(boolean);
        let consumer = container::decode(fixture::CONSUMER).unwrap();
        let library = container::decode(fixture::LIBRARY).unwrap();
        assert_eq!(
            library.functions[0].parameters[0],
            library.functions[0].returns
        );
        let p = LoadedProgram::with_modules(
            &host,
            neoclr::library::system().unwrap(),
            &[consumer, library],
        )
        .unwrap();
        p.verify().unwrap();
        assert_eq!(p.run(Limits::default()).unwrap().value, Value::Int32(42));
    }
}
#[test]
fn union_arity_invalid_operands_and_missing_required_feature_are_rejected() {
    let info: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-authoritative/union-report.json")).unwrap();
    let sig = info["SignatureOffset"].as_u64().unwrap() as usize;
    for (offset, value) in [(sig + 4, 1), (sig + 5, 1), (sig + 5, 0x50)] {
        let mut image = fixture::LIBRARY.to_vec();
        image[offset] = value;
        assert!(container::decode(&image).is_err());
    }
    let ext = fixture::LIBRARY
        .windows(4)
        .position(|w| w == b"NXMD")
        .unwrap();
    let mut image = fixture::LIBRARY.to_vec();
    image[ext + 8] = 3;
    assert!(container::decode(&image).is_err());
}
#[test]
fn duplicate_union_alternatives_normalize_using_existing_identity_rules() {
    let info: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-authoritative/union-report.json")).unwrap();
    let sig = info["SignatureOffset"].as_u64().unwrap() as usize;
    let mut image = fixture::LIBRARY.to_vec();
    // Both parameter and result become union<Int32,Int32> and normalize to Int32.
    image[sig + 5] = 8;
    image[sig + 6] = 8;
    image[sig + 9] = 8;
    image[sig + 10] = 8;
    let module = container::decode(&image).unwrap();
    assert_eq!(module.functions[0].returns, neoclr::metadata::Type::Int32);
}
