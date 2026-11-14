#[path = "support/cli_intersection.rs"]
mod fixture;
use neoclr::{
    Limits, LoadedProgram, Value,
    metadata::{Representation, Type},
    metadata_container as container,
};

#[test]
fn cli_interface_intersection_preserves_reference_and_reordered_identity() {
    let library = container::decode(fixture::LIBRARY).unwrap();
    assert_eq!(library.types.len(), 2);
    assert!(
        library
            .types
            .iter()
            .all(|t| t.representation == Representation::Interface && t.base.is_none())
    );
    assert_eq!(
        library.functions[0].returns,
        library.functions[0].parameters[0]
    );
    assert!(matches!(
        library.functions[0].returns,
        Type::Intersection(_)
    ));
    let host = fixture::wrapper();
    let program =
        LoadedProgram::with_modules(&host, neoclr::library::system().unwrap(), &[library]).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn malformed_intersections_and_interface_declarations_fail_closed() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-authoritative/intersection-report.json"
    ))
    .unwrap();
    let sig = report["SignatureOffset"].as_u64().unwrap() as usize;
    let td = report["TypeOffset"].as_u64().unwrap() as usize;
    let ext = fixture::LIBRARY
        .windows(4)
        .position(|w| w == b"NXMD")
        .unwrap();
    for (offset, value) in [
        (sig + 4, 1),
        (sig + 5, 8),
        (sig + 6, 4),
        (td, 1),
        (ext + 8, 3),
    ] {
        let mut image = fixture::LIBRARY.to_vec();
        image[offset] = value;
        assert!(
            container::decode(&image).is_err(),
            "accepted offset {offset}"
        );
    }
}

#[test]
fn duplicate_intersection_constituents_keep_existing_normalization() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-authoritative/intersection-report.json"
    ))
    .unwrap();
    let sig = report["SignatureOffset"].as_u64().unwrap() as usize;
    let mut image = fixture::LIBRARY.to_vec();
    // [length, callconv, argc, intersection, count, CLASS, token, CLASS, token, ...]
    image[sig + 6] = 8;
    image[sig + 8] = 8;
    image[sig + 12] = 8;
    image[sig + 14] = 8;
    let library = container::decode(&image).unwrap();
    assert_eq!(
        library.functions[0].returns,
        Type::Named("Example.ILeft".into())
    );
}
