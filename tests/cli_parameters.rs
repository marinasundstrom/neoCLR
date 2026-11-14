use neoclr::{Limits, LoadedProgram, Value, assembler::parse_function_ref, metadata_container};
const IMAGE: &[u8] = include_bytes!("fixtures/cli-authoritative/parameters.dll");

#[test]
fn sparse_parameter_names_and_tokens_follow_method_ownership() {
    let module = metadata_container::decode(IMAGE).unwrap();
    assert_eq!(
        module.functions[0].parameter_names,
        vec![None, Some("second".into())]
    );
    assert_eq!(
        module.functions[0]
            .origin
            .as_ref()
            .unwrap()
            .parameter_tokens,
        vec![0, 0x08000001]
    );
    assert_eq!(
        module.functions[1].parameter_names,
        vec![Some("value".into())]
    );
    assert_eq!(
        module.functions[1]
            .origin
            .as_ref()
            .unwrap()
            .parameter_tokens,
        vec![0x08000002]
    );
    let program = LoadedProgram::new(&module).unwrap();
    program.verify().unwrap();
    let function = program
        .resolve_function(&parse_function_ref("Example.Second(Int32,Int32)").unwrap())
        .unwrap();
    assert_eq!(
        function
            .invoke(vec![Value::Int32(1), Value::Int32(42)], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn invalid_param_flags_sequences_and_ownership_are_rejected() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-authoritative/parameters-report.json"
    ))
    .unwrap();
    let param = report["ParamOffset"].as_u64().unwrap() as usize;
    let method = report["MethodOffset"].as_u64().unwrap() as usize;
    let size = report["MethodSize"].as_u64().unwrap() as usize;
    for (offset, value) in [
        (param, 1),
        (param + 2, 0),
        (param + 2, 3),
        (method + size - 2, 2),
        (method + size - 2, 0),
        (method + 2 * size - 2, 0),
    ] {
        let mut bad = IMAGE.to_vec();
        bad[offset] = value;
        assert!(
            metadata_container::decode(&bad).is_err(),
            "accepted offset {offset}"
        );
    }
}
