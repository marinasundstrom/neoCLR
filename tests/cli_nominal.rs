#[path = "support/cli_nominal.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata::Type, metadata_container};
#[test]
fn cli_classes_and_structs_preserve_ancestry_and_execute() {
    let app = metadata_container::decode(fixture::IMAGE).unwrap();
    assert_eq!(app.types.len(), 2);
    assert!(app.types[0].is_reference_type);
    assert!(!app.types[1].is_reference_type);
    for (i, name) in [(0, "System.Object"), (1, "System.ValueType")] {
        assert!(matches!(&app.types[i].base,Some(Type::Scoped{name:n,..}) if n==name));
        assert_eq!(
            app.types[i].origin.as_ref().unwrap().token,
            0x02000002 + i as u32
        );
        assert_eq!(app.types[i].fields[0].ty, Type::Int32);
    }
    let (seed, core, root) = fixture::context();
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["ClassMain()", "StructMain()"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}
#[test]
fn external_core_identity_and_selected_foundation_are_required() {
    let app = metadata_container::decode(fixture::IMAGE).unwrap();
    let (seed, core, root) = fixture::context();
    assert!(LoadedProgram::with_modules_and_object_root(&app, &seed, &[], &root).is_err());
    let mut wrong = core.clone();
    wrong.assemblies[0].full_name.push_str("-wrong");
    assert!(
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[wrong], &root)
            .unwrap_err()
            .message
            .contains("identity mismatch")
    );
    let mut wrong = core.clone();
    wrong.types[1].base = None;
    assert!(LoadedProgram::with_modules_and_object_root(&app, &seed, &[wrong], &root).is_err());
    assert!(LoadedProgram::with_modules(&app, &seed, &[core]).is_err());
}

fn offset(key: &str) -> usize {
    fixture::report()[key].as_u64().unwrap() as usize
}
fn rejects(bytes: &[u8], reason: &str) {
    let error = metadata_container::decode(bytes).unwrap_err();
    assert!(error.message.contains(reason), "{}", error.message);
}
#[test]
fn signatures_must_agree_with_class_and_value_declarations() {
    for (method, tag) in [(2, 0x11), (3, 0x12)] {
        let mut bytes = fixture::IMAGE.to_vec();
        let sig = fixture::report()["Methods"][method]["Signature"]
            .as_u64()
            .unwrap() as usize;
        bytes[offset("BlobOffset") + sig + 3] = tag;
        rejects(&bytes, "CLASS/VALUETYPE");
    }
}
#[test]
fn field_tokens_retain_declaring_type_identity() {
    let mut bytes = fixture::IMAGE.to_vec();
    let code = fixture::report()["Methods"][0]["CodeOffset"]
        .as_u64()
        .unwrap() as usize;
    bytes[code + 15] = 2; // ClassMain ldfld: Pair.Number instead of Cell.Number (same ordinal/type).
    rejects(&bytes, "owner differs");
}
#[test]
fn malformed_bases_ranges_scopes_and_constructor_references_are_rejected() {
    let td = offset("TypeDefOffset");
    let width = offset("TypeDefRowSize");
    let mut bytes = fixture::IMAGE.to_vec();
    bytes[td + 2 * width + 1] &= !1; // struct is no longer sealed
    rejects(&bytes, "must be sealed");
    let mut bytes = fixture::IMAGE.to_vec();
    bytes[td + width + 8..td + width + 10].copy_from_slice(&8u16.to_le_bytes()); // self TypeDef base
    rejects(&bytes, "cyclic/deep/sealed class ancestry");
    let mut bytes = fixture::IMAGE.to_vec();
    bytes[td + width + 10..td + width + 12].fill(0);
    rejects(&bytes, "ownership ranges");
    let mut bytes = fixture::IMAGE.to_vec();
    bytes[offset("TypeRefOffset")..offset("TypeRefOffset") + 2]
        .copy_from_slice(&10u16.to_le_bytes());
    rejects(
        &bytes,
        "unsupported external type in nominal profile: System.Object",
    );
    let mut bytes = fixture::IMAGE.to_vec();
    bytes[offset("MemberRefOffset")..offset("MemberRefOffset") + 2]
        .copy_from_slice(&17u16.to_le_bytes());
    rejects(&bytes, "Object/Attribute constructor");
}
#[test]
fn assembly_identity_requirement_survives_native_transport_round_trip() {
    let app = metadata_container::decode(fixture::IMAGE).unwrap();
    let bytes = metadata_container::write_module(&app).unwrap();
    let decoded = metadata_container::decode_envelope(&bytes).unwrap();
    assert_eq!(decoded.references, app.references);
    assert!(matches!(
        &decoded.references.as_ref().unwrap()[0],
        neoclr::metadata::ModuleReference::Assembly { .. }
    ));
    let (seed, mut core, root) = fixture::context();
    core.assemblies[0].full_name.push_str("-wrong");
    assert!(LoadedProgram::with_modules_and_object_root(&decoded, &seed, &[core], &root).is_err());
}
