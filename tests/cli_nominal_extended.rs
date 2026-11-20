#[path = "support/cli_nominal.rs"]
mod cli_nominal_fixture;
#[path = "support/cli_nominal_extended.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn extended_cli_nominal_types_execute_with_selected_core_ancestry() {
    for (image, namespace) in fixture::images() {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.types
                .iter()
                .any(|t| t.name.ends_with(".Cell") && t.is_reference_type)
        );
        assert!(
            app.types
                .iter()
                .any(|t| t.name.ends_with(".Pair") && !t.is_reference_type)
        );
        for function in app.functions.iter().filter(|f| {
            f.name.ends_with(".ReadInstance") || f.name.ends_with(".Set")
        }) {
            assert!(function.instance);
            assert_eq!(function.receiver_byref, function.name.contains(".Pair."));
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for method in [
            "ClassMain",
            "StructMain",
            "ClassInstanceMain",
            "StructInstanceMain",
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{namespace}.{method}()"))
                        .unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn nominal_metadata_rejects_inconsistent_storage_and_signature_flags() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-nominal-extended/report.json")).unwrap();
    let offset = |s: &str| report[s].as_u64().unwrap() as usize;
    for (position, value) in [
        (offset("MethodRows") + 6, 0x86),
        (offset("ReadSignature") + 4, 0x12),
        (offset("ReadCode") + 2, 2),
        (offset("FieldRows"), 0x16),
        (offset("TypeRows") + 2 * offset("TypeRowSize") + 1, 0),
    ] {
        let mut image = fixture::IMAGE.to_vec();
        image[position] = value;
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn nominal_tuple_forwarding_preserves_reference_identity_and_struct_contents() {
    for (image, namespace) in fixture::images() {
        let (app, seed, core, root) = fixture::context(image);
        let app = fixture::with_tuple_caller(app, namespace);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("TupleMain()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}
