#[path = "support/cli_booleans.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn raven_booleans_preserve_language_semantics() {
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
                Ok(Value::Int32(i32::from(expected))),
                "{name} {arguments:?}"
            );
        }
    }
}
