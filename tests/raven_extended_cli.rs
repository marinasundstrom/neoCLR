#[path = "support/raven_extended_cli.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_main_emits_executable_structural_forwarders_with_parameter_names() {
    for (host, image, dependency, expected) in [
        (
            fixture::tuple_host(),
            fixture::TUPLE,
            fixture::TUPLE_LIBRARY,
            84,
        ),
        (
            fixture::union_host(false),
            fixture::UNION,
            fixture::UNION_LIBRARY,
            42,
        ),
        (
            fixture::union_host(true),
            fixture::UNION,
            fixture::UNION_LIBRARY,
            42,
        ),
    ] {
        let consumer = metadata_container::decode(image).unwrap();
        assert_eq!(
            consumer.functions[0].parameter_names,
            vec![Some("value".into())]
        );
        assert!(consumer.functions[0].namespace.is_empty());
        assert_eq!(
            consumer.functions[0].parameters[0],
            consumer.functions[0].returns
        );
        let library = metadata_container::decode(dependency).unwrap();
        let program = LoadedProgram::with_modules(
            &host,
            neoclr::library::system().unwrap(),
            &[consumer, library],
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
}
