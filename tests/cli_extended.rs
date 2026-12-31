#[path = "support/cli_extended.rs"]
mod fixture;
use neoclr::{
    Limits, LoadedProgram, Value,
    metadata::{Instruction, Type, Visibility},
    metadata_container as container,
};
fn modules() -> (neoclr::Module, neoclr::Module) {
    (
        container::decode(fixture::CONSUMER).unwrap(),
        container::decode(fixture::LIBRARY).unwrap(),
    )
}
#[test]
fn namespace_functions_and_nested_named_tuples_cross_assemblies() {
    let (consumer, library) = modules();
    assert!(consumer.types.is_empty() && library.types.is_empty());
    assert_eq!(library.functions[0].namespace, "Example.Values");
    assert_eq!(library.functions[0].name, "Example.Values.Echo");
    assert!(library.functions[0].owner.is_none());
    let Type::Tuple(parts) = &library.functions[0].returns else {
        panic!()
    };
    assert_eq!(parts.names(), &[Some("pair".into()), Some("value".into())]);
    let Type::Tuple(inner) = &parts[0] else {
        panic!()
    };
    assert_eq!(inner.names()[1].as_deref(), Some("right"));
    let host = fixture::wrapper();
    let p = LoadedProgram::with_modules(
        &host,
        neoclr::library::system().unwrap(),
        &[consumer, library],
    )
    .unwrap();
    p.verify().unwrap();
    assert_eq!(p.run(Limits::default()).unwrap().value, Value::Int32(84));
}
#[test]
fn imports_check_scope_identity_namespace_visibility_and_result() {
    let (consumer, library) = modules();
    let system = neoclr::library::system().unwrap();
    let host = fixture::wrapper();
    assert!(LoadedProgram::with_modules(&host, system, std::slice::from_ref(&consumer)).is_err());
    for change in 0..5 {
        let mut lib = library.clone();
        match change {
            0 => lib.assemblies[0].full_name.push_str("wrong"),
            1 => lib.functions[0].namespace = "Other".into(),
            2 => lib.functions[0].visibility = Visibility::Internal,
            3 => {
                lib.functions[0].returns = Type::Int32;
                lib.functions[0].body = vec![Instruction::Int(1), Instruction::Return];
            }
            _ => {
                lib.functions[0].parameters[0] = Type::Int32;
                lib.functions[0].body = vec![Instruction::Arg(0), Instruction::Return];
                lib.functions[0].returns = Type::Int32;
            }
        }
        let rejected = LoadedProgram::with_modules(&host, system, &[consumer.clone(), lib])
            .and_then(|p| p.verify());
        assert!(rejected.is_err(), "accepted invalid import {change}");
    }
    // An unrelated assembly with the same qualified name/signature cannot capture the call.
    let mut other = library.clone();
    other.name = "Other".into();
    other.assemblies[0].name = "Other".into();
    other.assemblies[0].full_name =
        "Other, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null".into();
    other.functions[0].origin.as_mut().unwrap().assembly = other.assemblies[0].full_name.clone();
    assert!(LoadedProgram::with_modules(&host, system, &[other, consumer, library]).is_err());
    // Existing load sets reject duplicate global signatures; this slice preserves that policy.
}
fn offset(image: &[u8], name: &str) -> usize {
    let metadata = neoclr::pe::Image::parse(image, neoclr::pe::Profile::StaticCallsV1).unwrap();
    let root = metadata.metadata();
    let start = image.windows(root.len()).position(|w| w == root).unwrap();
    let mut cursor = 20 + u32::from_le_bytes(root[12..16].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(root[cursor - 2..cursor].try_into().unwrap());
    for _ in 0..count {
        let off = u32::from_le_bytes(root[cursor..cursor + 4].try_into().unwrap()) as usize;
        let ns = cursor + 8;
        let end = ns + root[ns..].iter().position(|b| *b == 0).unwrap();
        if &root[ns..end] == name.as_bytes() {
            return start + off;
        }
        cursor = ns + ((end - ns + 4) & !3);
    }
    panic!("missing stream");
}
#[test]
fn extension_markers_features_and_relationships_fail_closed() {
    let ext = offset(fixture::CONSUMER, "#Nex");
    for (at, value) in [(ext + 4, 2), (ext + 9, 2), (ext + 16, 0), (ext + 19, 4)] {
        let mut bytes = fixture::CONSUMER.to_vec();
        bytes[at] = value;
        assert!(
            container::decode(&bytes).is_err(),
            "accepted mutation at {at}"
        );
    }
    let mut bytes = fixture::CONSUMER.to_vec();
    let root = fixture::report()["Consumer"]["MetadataOffset"]
        .as_u64()
        .unwrap() as usize;
    bytes[root + 16] = b'x'; // stream without recognition marker
    assert!(container::decode(&bytes).is_err());
    let mut bytes = fixture::CONSUMER.to_vec();
    let pos = bytes.windows(5).position(|w| w == b"#Nex\0").unwrap();
    bytes[pos + 1] = b'X';
    assert!(container::decode(&bytes).is_err());
    let mut bytes = fixture::CONSUMER.to_vec();
    let member = fixture::report()["Consumer"]["MemberOffset"]
        .as_u64()
        .unwrap() as usize;
    bytes[member] = 5; // nil AssemblyRef rid
    assert!(container::decode(&bytes).is_err());
}
#[test]
fn tuple_signatures_reject_bad_arity_tag_and_name() {
    let start = fixture::report()["Library"]["SignatureOffset"]
        .as_u64()
        .unwrap() as usize;
    // Blob length, default convention, parameter count, tuple tag, arity, name length/name.
    for (at, value) in [(start + 3, 0x51), (start + 4, 0), (start + 6, 0xff)] {
        let mut bytes = fixture::LIBRARY.to_vec();
        bytes[at] = value;
        assert!(
            container::decode(&bytes).is_err(),
            "accepted tuple mutation {at}"
        );
    }
}
#[test]
fn imports_and_tuple_names_survive_legacy_transport_without_changing_semantics() {
    let (consumer, library) = modules();
    let encoded = container::write_module(&consumer).unwrap();
    let restored = container::decode_envelope(&encoded).unwrap();
    let host = fixture::wrapper();
    let program = LoadedProgram::with_modules(
        &host,
        neoclr::library::system().unwrap(),
        &[restored, library],
    )
    .unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(84)
    );
}

#[test]
fn every_truncated_extended_image_is_rejected_without_panicking() {
    for image in [fixture::LIBRARY, fixture::CONSUMER] {
        for length in 0..image.len() {
            assert!(
                container::decode(&image[..length]).is_err(),
                "accepted prefix {length}"
            );
        }
    }
}
