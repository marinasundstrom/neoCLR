#[path = "support/cli_nominal.rs"]
mod cli_nominal_fixture;
#[path = "support/cli_nominal_extended.rs"]
mod fixture;
use neoclr::{Limits, LoadedProgram, Value, metadata_container};

#[test]
fn managed_reference_locals_preserve_alias_mutation_in_both_formats() {
    let (extended, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-managed-reference-locals/ByReference.extended.dll"
    ));
    let native = serde_json::from_slice(include_bytes!(
        "fixtures/cli-managed-reference-locals/ByReference.native.json"
    ))
    .unwrap();
    for app in [extended, native] {
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            std::slice::from_ref(&core),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn managed_reference_locals_reject_void_and_nested_references() {
    let image = include_bytes!("fixtures/cli-managed-reference-locals/ByReference.extended.dll");
    let signature = [7, 3, 8, 8, 0x10, 8];
    let offset = image
        .windows(signature.len())
        .position(|bytes| bytes == signature)
        .unwrap();
    for invalid_element in [1, 0x10] {
        let mut malformed = image.to_vec();
        malformed[offset + signature.len() - 1] = invalid_element;
        assert!(metadata_container::decode(&malformed).is_err());
    }
}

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
        let constants = &app.assemblies[0].constants;
        assert_eq!(constants.len(), 2);
        assert_eq!(constants[0].bits, "4045000000000000");
        assert_eq!(constants[1].bits, "8000000000000000");
        assert_eq!(constants[1].visibility, "internal");
        let cell_read = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(".Cell.ReadInstance"))
            .unwrap();
        assert!(!cell_read.is_virtual && !cell_read.is_override);
        let derived = app
            .types
            .iter()
            .find(|t| t.name.ends_with(".DerivedCell"))
            .unwrap();
        assert!(
            matches!(&derived.base, Some(neoclr::metadata::Type::Named(name)) if name.ends_with(".Cell"))
        );
        assert!(
            app.functions
                .iter()
                .any(|f| f.name.ends_with(".DerivedCell.Answer") && f.is_override && f.is_virtual)
        );
        let answer = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(".Answer"))
            .unwrap();
        assert!(
            answer.is_virtual && !answer.is_override && answer.instance && !answer.receiver_byref
        );
        let entry = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(".VirtualMain"))
            .unwrap();
        assert!(
            entry
                .body
                .iter()
                .any(|op| matches!(op, neoclr::metadata::Instruction::CallVirtual(_)))
        );
        for function in app
            .functions
            .iter()
            .filter(|f| f.name.ends_with(".ReadInstance") || f.name.ends_with(".Set"))
        {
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
            "VirtualMain",
            "DerivedMain",
            "AbstractMain",
            "InterfaceMain",
            "CellInterfaceMain",
            "ReferenceFieldMain",
            "StructReferenceFieldMain",
            "ConstantMain",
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
    let mut nonfinite = fixture::IMAGE.to_vec();
    nonfinite[offset("ConstantBlob") + 1..offset("ConstantBlob") + 9]
        .copy_from_slice(&f64::NAN.to_bits().to_le_bytes());
    assert!(metadata_container::decode(&nonfinite).is_err());
    let extension = fixture::IMAGE
        .windows(4)
        .position(|w| w == b"NXMD")
        .unwrap();
    let mut missing_feature = fixture::IMAGE.to_vec();
    missing_feature[extension + 8] &= 127;
    assert!(metadata_container::decode(&missing_feature).is_err());
    let mut wrong_owner = fixture::IMAGE.to_vec();
    wrong_owner[extension + 16] = 3; // Namespace relationship now names an instance field.
    assert!(metadata_container::decode(&wrong_owner).is_err());
    for (position, value) in [
        (offset("ConstantRows"), 8),
        (offset("ConstantRows") + 2, 1),
        (offset("ConstantBlob"), 7),
        (offset("ReferenceFieldSignature") + 1, 0),
        (offset("ReferenceFieldSignature") + 2, 0x11),
        (offset("ReferenceFieldSignature") + 3, 12),
        (offset("InterfaceRows"), 1),
        (offset("InterfaceRows") + 2, 8),
        (offset("ImplementationFlags"), 0xa6),
        (offset("AbstractType"), 1),
        (offset("AbstractMethod"), 1),
        (offset("AbstractMethod") + 6, 6),
        (offset("DerivedBase"), 16),
        (offset("DerivedBase"), 12),
        (offset("DerivedBase"), 4),
        (offset("VirtualFlags"), 0x56),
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

#[test]
fn persisted_callvirt_checks_null_before_entering_constant_body() {
    let (app, seed, core, root) = fixture::context(fixture::IMAGE);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["NullVirtualMain", "NullNonvirtualMain", "NullInterfaceMain"] {
        let method = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        let fault = method.invoke(vec![], Limits::default()).unwrap_err();
        assert_eq!(fault.code, neoclr::FaultCode::NullReference, "{fault:?}");
    }
}

#[test]
fn persisted_class_downcast_preserves_invalid_cast_failure() {
    let (app, seed, core, root) = fixture::context(fixture::IMAGE);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["BadCastMain", "BadInterfaceCastMain"] {
        let method = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            neoclr::FaultCode::InvalidCast
        );
    }
}

#[test]
fn abstract_contracts_reject_construction_and_direct_calls() {
    use neoclr::metadata::Instruction;
    for (image, _) in fixture::images() {
        let (app, seed, core, root) = fixture::context(image);
        let source = app
            .types
            .iter()
            .find(|t| t.name.ends_with(".ValueSource"))
            .unwrap();
        assert!(source.is_abstract);
        let read = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(".ValueSource.Read"))
            .unwrap();
        assert!(read.is_abstract && read.is_virtual && read.body.is_empty());
        let reused = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(".IntermediateSource.Read"))
            .unwrap();
        assert!(
            reused.is_abstract && reused.is_override && reused.is_virtual && reused.body.is_empty()
        );
        for construct in [false, true] {
            let mut invalid = app.clone();
            if construct {
                let base_call = app
                    .functions
                    .iter()
                    .find(|f| f.name.ends_with(".ConcreteSource..ctor"))
                    .unwrap()
                    .body
                    .iter()
                    .find_map(|op| {
                        if let Instruction::Call(target) = op {
                            Some(target.clone())
                        } else {
                            None
                        }
                    })
                    .unwrap();
                let entry = invalid
                    .functions
                    .iter_mut()
                    .find(|f| f.name.ends_with(".AbstractMain"))
                    .unwrap();
                entry.body = vec![
                    Instruction::Int(42),
                    Instruction::Construct(base_call),
                    Instruction::Pop,
                    Instruction::Int(42),
                    Instruction::Return,
                ];
            } else {
                let calculate = invalid
                    .functions
                    .iter_mut()
                    .find(|f| f.name.ends_with(".ValueSource.Calculate"))
                    .unwrap();
                for op in &mut calculate.body {
                    if let Instruction::CallVirtual(target) = op {
                        *op = Instruction::Call(target.clone());
                    }
                }
            }
            let rejected = LoadedProgram::with_modules_and_object_root(
                &invalid,
                &seed,
                std::slice::from_ref(&core),
                &root,
            )
            .and_then(|program| program.verify());
            let error = rejected.unwrap_err();
            assert!(error.message.contains("abstract"), "{error:?}");
        }
    }
}

#[test]
fn constant_only_extended_library_preserves_values_without_runtime_storage() {
    let app = metadata_container::decode(include_bytes!(
        "fixtures/cli-nominal-extended/ConstantsOnly.dll"
    ))
    .unwrap();
    assert!(app.types.is_empty());
    assert!(app.functions.is_empty());
    let value = &app.assemblies[0].constants[0];
    assert_eq!(value.namespace, "Example.Constants");
    assert_eq!(value.name, "Answer");
    assert_eq!(value.bits, "4045000000000000");
}

#[test]
fn raven_imports_extended_module_constants_and_inlines_without_runtime_storage() {
    let library = metadata_container::decode(include_bytes!(
        "fixtures/cli-nominal-extended/RavenConstants.dll"
    ))
    .unwrap();
    assert!(library.functions.is_empty());
    assert_eq!(library.assemblies[0].constants.len(), 2);
    let app = metadata_container::decode(include_bytes!(
        "fixtures/cli-nominal-extended/ConstantConsumer.dll"
    ))
    .unwrap();
    let program =
        LoadedProgram::with_modules(&app, neoclr::library::system().unwrap(), &[]).unwrap();
    program.verify().unwrap();
    let method = program
        .resolve_function(&neoclr::assembler::parse_function_ref("ConstantImportMain()").unwrap())
        .unwrap();
    assert_eq!(
        method.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn assembly_attributes_preserve_friend_access_without_promoting_module_annotations() {
    for (image, namespace) in [
        (fixture::IMAGE, "Example"),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenAttributes.dll").as_slice(),
            "",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert_eq!(app.assemblies[0].custom_attributes.len(), 1);
        for caller in ["Friend", "ModuleOnly", "Stranger"] {
            let member = if namespace.is_empty() {
                "FriendValue".to_owned()
            } else {
                format!("{namespace}.FriendValue")
            };
            let mut host = neoclr::assemble(&format!(
                ".module {caller}\n.entry Main\n.function Main() -> Int32\nldc.i4 0\nret\n.end"
            ))
            .unwrap();
            host.functions[0].body = vec![
                neoclr::metadata::Instruction::Call(neoclr::metadata::FunctionRef {
                    name: member,
                    owner: None,
                    instance: false,
                    definition: None,
                    generic_arguments: vec![],
                    parameters: vec![],
                    import: Some(neoclr::metadata::FunctionImport {
                        no_result: None,
                        module: app.name.clone(),
                        revision: app.revision.clone().unwrap(),
                        namespace: namespace.into(),
                        returns: neoclr::metadata::Type::Int32,
                    }),
                }),
                neoclr::metadata::Instruction::Return,
            ];
            host.references = Some(vec![neoclr::metadata::ModuleReference::Name(
                app.name.clone(),
            )]);
            let result = LoadedProgram::with_modules_and_object_root(
                &host,
                &seed,
                &[core.clone(), app.clone()],
                &root,
            );
            let outcome = result.and_then(|p| {
                p.verify()?;
                p.run(Limits::default())
            });
            if caller == "Friend" {
                assert_eq!(outcome.unwrap().value, Value::Int32(42));
            } else {
                assert!(outcome.is_err(), "non-assembly grant admitted {caller}");
            }
        }
    }
    let app = metadata_container::decode(fixture::IMAGE).unwrap();
    let attributes = &app.assemblies[0].module_custom_attributes;
    assert_eq!(attributes.len(), 1);
    assert_eq!(attributes.values().next().unwrap().len(), 1);
}

#[test]
fn raven_physical_module_attributes_preserve_arguments_without_execution() {
    let image = include_bytes!("fixtures/cli-nominal-extended/RavenModuleAttributes.dll");
    let (app, seed, core, root) = fixture::context(image);
    let provider = fixture::attribute_provider(&app);
    let attributes = &app.assemblies[0].module_custom_attributes;
    assert_eq!(attributes.len(), 1);
    let marker = &attributes.values().next().unwrap()[0];
    assert_eq!(
        marker.arguments,
        vec![
            neoclr::metadata::AttributeArgument::String(Some("physical ☃".into())),
            neoclr::metadata::AttributeArgument::Int32(7),
            neoclr::metadata::AttributeArgument::Boolean(true)
        ]
    );
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core, provider], &root).unwrap();
    program.verify().unwrap();
    let method = program
        .resolve_function(&neoclr::assembler::parse_function_ref("AttributeMain()").unwrap())
        .unwrap();
    assert_eq!(
        method.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn invalid_attribute_owner_constructor_and_blob_are_rejected() {
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-nominal-extended/report.json")).unwrap();
    for (offset, value) in [
        (report["AttributeRows"].as_u64().unwrap() as usize, 0),
        (report["AttributeRows"].as_u64().unwrap() as usize + 2, 10),
        (report["AttributeBlob"].as_u64().unwrap() as usize + 1, 2),
    ] {
        let mut image = fixture::IMAGE.to_vec();
        image[offset] = value;
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn local_attribute_methoddef_preserves_data_and_executes_explicit_construction() {
    for (image, owner) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenLocalAttributes.dll").as_slice(),
            "LocalMarkerAttribute",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/LocalAttributes.dll").as_slice(),
            "Example.LocalMarkerAttribute",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let attribute = &app.assemblies[0]
            .module_custom_attributes
            .values()
            .next()
            .unwrap()[0];
        assert_eq!(
            attribute.arguments,
            vec![neoclr::metadata::AttributeArgument::Int32(7)]
        );
        assert_eq!(
            attribute.constructor.owner,
            Some(neoclr::metadata::Type::Named(owner.into()))
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("LocalAttributeMain()").unwrap(),
            )
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn malformed_local_attribute_constructor_tokens_are_rejected() {
    let image = include_bytes!("fixtures/cli-nominal-extended/LocalAttributes.dll");
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/LocalAttributes.report.json"
    ))
    .unwrap();
    let offset = report["AttributeRows"].as_u64().unwrap() as usize + 2;
    for token in [10u16, 0xfffa, 0] {
        let mut bad = image.to_vec();
        bad[offset..offset + 2].copy_from_slice(&token.to_le_bytes());
        assert!(metadata_container::decode(&bad).is_err());
    }
}

#[test]
fn cli_strings_preserve_unicode_empty_values_and_typed_flows() {
    for image in [
        include_bytes!("fixtures/cli-nominal-extended/Strings.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-extended/RavenStrings.dll").as_slice(),
    ] {
        let (app, _, core, root) = fixture::context(image);
        let seed = fixture::string_seed();
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            std::slice::from_ref(&core),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        for (name, arguments, expected) in [
            ("Text()", vec![], "Neo ☃😀\0"),
            ("Empty()", vec![], ""),
            (
                "Echo(String)",
                vec![Value::String("round trip 🦅".into())],
                "round trip 🦅",
            ),
        ] {
            let method = program
                .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
                .unwrap();
            assert_eq!(
                method.invoke(arguments, Limits::default()).unwrap().value,
                Value::String(expected.into())
            );
        }
        let host = fixture::string_consumer(&app);
        let consumer =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, app], &root).unwrap();
        consumer.verify().unwrap();
        assert_eq!(
            consumer.run(Limits::default()).unwrap().value,
            Value::Int32(12)
        );
    }
}

#[test]
fn malformed_cli_user_strings_reject_before_execution() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/Strings.report.json"
    ))
    .unwrap();
    let literal = report["Literal"].as_u64().unwrap() as usize;
    let image = include_bytes!("fixtures/cli-nominal-extended/Strings.dll");
    let length = image[literal] as usize;
    assert!(length < 128);
    for (offset, value) in [
        (literal, 0),
        (literal, 2),
        (literal, 255),
        (literal + length, 2),
        (literal + 2, 0xd8),
    ] {
        let mut bad = image.to_vec();
        bad[offset] = value;
        assert!(metadata_container::decode(&bad).is_err());
    }
}

#[test]
fn source_owned_object_root_preserves_explicit_host_selection() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/ObjectRoot.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenObjectRoot.dll").as_slice(),
            "Example",
        ),
    ] {
        let (app, seed, root) = fixture::owned_root_context(image);
        let object = app
            .types
            .iter()
            .find(|t| t.name == "System.Object")
            .unwrap();
        assert!(object.base.is_none() && object.is_abstract && object.fields.is_empty());
        let host = fixture::owned_root_consumer(&app, namespace);
        let program = LoadedProgram::with_modules_and_object_root(
            &host,
            &seed,
            std::slice::from_ref(&app),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let mut wrong = root.clone();
        wrong.index += 1;
        assert!(
            LoadedProgram::with_modules_and_object_root(
                &host,
                &seed,
                std::slice::from_ref(&app),
                &wrong
            )
            .is_err()
        );
        let mut incomplete = app.clone();
        incomplete
            .functions
            .iter_mut()
            .find(|f| f.name == "System.Object.ToString")
            .unwrap()
            .is_virtual = false;
        assert!(
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[incomplete], &root)
                .is_err()
        );
    }
}

#[test]
fn malformed_source_owned_root_flags_reject_during_decode() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/ObjectRoot.report.json"
    ))
    .unwrap();
    let offset = report["RootRow"].as_u64().unwrap() as usize;
    for flags in [1u32, 0x181, 0x80] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/ObjectRoot.dll").to_vec();
        image[offset..offset + 4].copy_from_slice(&flags.to_le_bytes());
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn cli_properties_preserve_accessors_and_execute() {
    for (image, namespace, count) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/Properties.dll").as_slice(),
            "",
            3,
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenProperties.dll").as_slice(),
            "Example.Properties.",
            2,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let cell = app
            .types
            .iter()
            .find(|t| t.name.ends_with(".PropertyCell"))
            .unwrap();
        assert_eq!(cell.properties.len(), count);
        assert_eq!(
            cell.origin.as_ref().unwrap().property_tokens,
            (0..count)
                .map(|i| 0x17000001 + i as u32)
                .collect::<Vec<_>>()
        );
        let value = &cell.properties[0];
        assert!(value.instance && value.getter.is_some() && value.setter.is_some());
        assert_eq!(value.ty, neoclr::metadata::Type::Int32);
        assert!(!cell.properties[1].instance);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{namespace}PropertyMain()"))
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn malformed_cli_property_relationships_reject() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/Properties.report.json"
    ))
    .unwrap();
    for (row, offset, value) in [
        ("Map", 0, 1u16),
        ("Map", 2, 0),
        ("Map", 6, 1),
        ("Property", 0, 1),
        ("Semantics", 0, 3),
        ("Semantics", 2, 0),
        ("Semantics", 2, 1),
        ("Semantics", 4, 2),
    ] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/Properties.dll").to_vec();
        let position = report[row].as_u64().unwrap() as usize + offset;
        image[position..position + 2].copy_from_slice(&value.to_le_bytes());
        assert!(
            metadata_container::decode(&image).is_err(),
            "{row}+{offset}"
        );
    }
}

#[test]
fn cli_property_signature_must_match_accessors() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/Properties.report.json"
    ))
    .unwrap();
    for (offset, value) in [(0, 0x08), (2, 0x0e)] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/Properties.dll").to_vec();
        image[report["ValueSignature"].as_u64().unwrap() as usize + offset] = value;
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn narrow_integer_signatures_and_conversions_use_cli_stack_semantics() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/NarrowIntegers.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenNarrowIntegers.dll").as_slice(),
            "Example.NarrowIntegers.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{namespace}NarrowMain()"))
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (name, argument) in [
            ("EchoSByte(SByte)", Value::SByte(-128)),
            ("EchoByte(Byte)", Value::Byte(255)),
            ("EchoInt16(Int16)", Value::Int16(-32768)),
            ("EchoUInt16(UInt16)", Value::UInt16(65535)),
        ] {
            let echo = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{namespace}{name}")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                echo.invoke(vec![argument.clone()], Limits::default())
                    .unwrap()
                    .value,
                argument
            );
        }
    }
}

#[test]
fn narrow_conversion_rejects_noninteger_stack_inputs() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/NarrowIntegers.report.json"
    ))
    .unwrap();
    for tag in [12, 14] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/NarrowIntegers.dll").to_vec();
        image[report["Signature"].as_u64().unwrap() as usize + 3] = tag;
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn typed_struct_storage_copies_without_aliasing() {
    for (image, name) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/StructStorage.dll").as_slice(),
            "StorageMain",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenStructStorage.dll").as_slice(),
            "Example.StructStorage.StorageMain",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.functions.iter().any(|f| {
            f.body
                .iter()
                .any(|op| matches!(op, neoclr::metadata::Instruction::LoadObject(_)))
        }));
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn typed_struct_storage_rejects_invalid_type_tokens() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/StructStorage.report.json"
    ))
    .unwrap();
    for (name, wrong_opcode) in [("Copy", 0x81), ("Replace", 0x71)] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/StructStorage.dll").to_vec();
        image[report[name].as_u64().unwrap() as usize - 1] = wrong_opcode;
        assert!(metadata_container::decode(&image).is_err());
    }
    for name in ["Copy", "Replace"] {
        for token in [
            0u32, 0x02000001, 0x02000003, 0x02000004, 0x0200ffff, 0x01000001, 0x06000001,
        ] {
            let mut image =
                include_bytes!("fixtures/cli-nominal-extended/StructStorage.dll").to_vec();
            let position = report[name].as_u64().unwrap() as usize;
            image[position..position + 4].copy_from_slice(&token.to_le_bytes());
            assert!(
                metadata_container::decode(&image).is_err(),
                "{name} {token:x}"
            );
        }
    }
}

#[test]
fn primitive_storage_binding_executes_existing_scalar_methods() {
    for (image, name) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/PrimitiveStorage.dll").as_slice(),
            "PrimitiveMain",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenPrimitiveStorage.dll").as_slice(),
            "System.PrimitiveMain",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let scalar = app.types.iter().find(|t| t.name == "System.SByte").unwrap();
        assert_eq!(
            scalar.representation,
            neoclr::metadata::Representation::Runtime
        );
        assert!(!scalar.is_reference_type && !scalar.primitive_reference);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn primitive_reference_requires_exactly_one_owner() {
    let (reference, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nominal-extended/PrimitiveReference.dll"
    ));
    let owner = metadata_container::decode(include_bytes!(
        "fixtures/cli-nominal-extended/PrimitiveStorage.dll"
    ))
    .unwrap();
    let duplicate = metadata_container::decode(include_bytes!(
        "fixtures/cli-nominal-extended/PrimitiveStorageDuplicate.dll"
    ))
    .unwrap();
    assert!(reference.functions.is_empty());
    assert!(reference.types.iter().any(|t| t.primitive_reference));
    assert!(
        LoadedProgram::with_modules_and_object_root(
            &reference,
            &seed,
            std::slice::from_ref(&core),
            &root
        )
        .is_err()
    );
    let program = LoadedProgram::with_modules_and_object_root(
        &reference,
        &seed,
        &[core.clone(), owner.clone()],
        &root,
    )
    .unwrap();
    program.verify().unwrap();
    assert!(reference.types.iter().any(|t| t.primitive_reference));
    assert!(
        LoadedProgram::with_modules_and_object_root(
            &reference,
            &seed,
            &[core, owner, duplicate],
            &root
        )
        .is_err()
    );
}

#[test]
fn primitive_binding_preserves_local_value_type_foundation() {
    let image = include_bytes!("fixtures/cli-nominal-extended/PrimitiveFoundation.dll");
    let (app, seed, root) = fixture::owned_root_context(image);
    let foundation = app
        .types
        .iter()
        .find(|t| t.name == "System.ValueType")
        .unwrap();
    assert!(foundation.is_reference_type && foundation.is_abstract);
    let mut host = fixture::owned_root_consumer(&app, "");
    if let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[0] {
        call.name = "PrimitiveMain".into();
    }
    let program = LoadedProgram::with_modules_and_object_root(&host, &seed, &[app], &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn malformed_primitive_bindings_reject() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/PrimitiveStorage.report.json"
    ))
    .unwrap();
    let extension = report["Extension"].as_u64().unwrap() as usize;
    let binding = report["Binding"].as_u64().unwrap() as usize;
    let mut wrong_base =
        include_bytes!("fixtures/cli-nominal-extended/PrimitiveStorage.dll").to_vec();
    let base_name = wrong_base
        .windows(10)
        .position(|bytes| bytes == b"ValueType\0")
        .unwrap();
    wrong_base[base_name..base_name + 9].copy_from_slice(b"Attribute");
    assert!(metadata_container::decode(&wrong_base).is_err());
    for (offset, value) in [
        (binding, 0u32),
        (binding, 0x01000001),
        (binding, 0x02000001),
        (binding + 4, 0),
        (binding + 4, 5),
        (binding + 4, 0x204),
        (binding + 4, 0x10004),
        (binding + 4, 0x104),
        (extension + 8, 3),
        (extension + 8, 0x303),
        (extension + 16, 0),
        (extension + 16, 2),
    ] {
        let mut image =
            include_bytes!("fixtures/cli-nominal-extended/PrimitiveStorage.dll").to_vec();
        image[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(
            metadata_container::decode(&image).is_err(),
            "{offset}: {value:x}"
        );
    }
}

#[test]
fn primitive_kind_bindings_are_explicit_and_unique() {
    use neoclr::metadata::{Representation, Type};
    let image = include_bytes!("fixtures/cli-nominal-extended/PrimitiveKinds.dll");
    let (app, seed, core, root) = fixture::context(image);
    assert_eq!(app.types.len(), 9);
    for ty in &app.types {
        assert_eq!(ty.representation, Representation::Runtime);
        assert!(Type::from_name(&ty.name).is_primitive());
    }
    LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root)
        .unwrap()
        .verify()
        .unwrap();
    let binding = image.windows(4).position(|b| b == b"NXMD").unwrap() + 20;
    for offset in [binding + 8, binding + 12] {
        let mut duplicate = image.to_vec();
        duplicate[offset..offset + 4].copy_from_slice(&image[offset - 8..offset - 4]);
        assert!(metadata_container::decode(&duplicate).is_err());
    }
}

#[test]
fn type_attributes_preserve_ownership_and_data_without_constructor_execution() {
    use neoclr::metadata::{AttributeArgument, Type};
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/TypeAttributes.dll").as_slice(),
            "Example.",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenTypeAttributes.dll").as_slice(),
            "",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.assemblies[0].custom_attributes.is_empty());
        assert!(app.assemblies[0].module_custom_attributes.is_empty());
        for name in ["Tagged", "TaggedValue", "TaggedContract"] {
            let owner = app
                .types
                .iter()
                .find(|t| t.name == format!("{namespace}{name}"))
                .unwrap();
            assert_eq!(owner.custom_attributes.len(), 1);
            let attribute = &owner.custom_attributes[0];
            assert_eq!(
                attribute.constructor.owner,
                Some(Type::Named(format!("{namespace}MarkerAttribute")))
            );
            assert_eq!(
                attribute.arguments,
                vec![
                    AttributeArgument::String(Some("type ☃".into())),
                    AttributeArgument::Int32(7),
                    AttributeArgument::Boolean(true)
                ]
            );
            assert_eq!(attribute.named_arguments.len(), 1);
            assert_eq!(attribute.named_arguments[0].name, "Number");
            assert!(attribute.named_arguments[0].is_field);
            assert_eq!(
                attribute.named_arguments[0].value,
                AttributeArgument::Int32(9)
            );
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("TypeAttributeMain()").unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let failure = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("TypeAttributeFailure()").unwrap(),
            )
            .unwrap();
        assert_eq!(
            failure.invoke(vec![], Limits::default()).unwrap_err().code,
            neoclr::FaultCode::DivideByZero
        );
    }
}

#[test]
fn type_attribute_owner_mutations_validate_target_rows() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/TypeAttributes.report.json"
    ))
    .unwrap();
    let row = report["AttributeRows"].as_u64().unwrap() as usize;
    for owner in [3u16, 35, 0xffe3, 0, 36, 71, 78] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/TypeAttributes.dll").to_vec();
        image[row..row + 2].copy_from_slice(&owner.to_le_bytes());
        assert!(
            metadata_container::decode(&image).is_err(),
            "owner {owner:x}"
        );
    }
    // HasCustomAttribute tag1, row1 is an ordinary Field, now supported.
    let mut image = include_bytes!("fixtures/cli-nominal-extended/TypeAttributes.dll").to_vec();
    image[row..row + 2].copy_from_slice(&33u16.to_le_bytes());
    let module = metadata_container::decode(&image).unwrap();
    let retained = module
        .types
        .iter()
        .flat_map(|t| &t.custom_attributes)
        .filter(|a| a.target_token == Some(0x04000001))
        .collect::<Vec<_>>();
    assert_eq!(retained.len(), 1);
    assert_eq!(
        retained[0].arguments[1],
        neoclr::metadata::AttributeArgument::Int32(7)
    );
}

#[test]
fn enum_storage_preserves_nominal_values_and_cli_stack_categories() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/EnumStorage.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenEnumStorage.dll").as_slice(),
            "Example.Enums.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let info = app
            .types
            .iter()
            .find(|t| t.enum_info.is_some())
            .unwrap()
            .enum_info
            .as_ref()
            .unwrap();
        assert!(info.flags);
        assert_eq!(info.members.len(), 4);
        assert_eq!(info.members[3].value, -1);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{namespace}EnumMain()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let roundtrip = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{namespace}RoundTrip(Int32)"))
                    .unwrap(),
            )
            .unwrap();
        for value in [-1, 0, 42, 99, i32::MIN, i32::MAX] {
            assert_eq!(
                roundtrip
                    .invoke(vec![Value::Int32(value)], Limits::default())
                    .unwrap()
                    .value,
                Value::Int32(value)
            );
        }
    }
}

#[test]
fn invalid_enum_declarations_reject_before_execution() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/EnumStorage.report.json"
    ))
    .unwrap();
    let fields = report["Fields"].as_u64().unwrap() as usize;
    let constants = report["Constants"].as_u64().unwrap() as usize;
    let type_row = report["TypeRow"].as_u64().unwrap() as usize;
    let field_size = report["FieldSize"].as_u64().unwrap() as usize;
    for (offset, value) in [
        (fields, 6u16),
        (fields + field_size, 0x56),
        (constants, 13),
        (type_row, 0x181),
        (type_row + 8, 0),
    ] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/EnumStorage.dll").to_vec();
        image[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        assert!(
            metadata_container::decode(&image).is_err(),
            "offset {offset}, value {value:x}"
        );
    }
}

#[test]
fn enum_attribute_arguments_preserve_nominal_identity_and_underlying_payload() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/EnumAttributes.dll").as_slice(),
            "Example.",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenEnumAttributes.dll").as_slice(),
            "",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let tagged = app
            .types
            .iter()
            .find(|t| t.name == format!("{namespace}Tagged"))
            .unwrap();
        let attribute = &tagged.custom_attributes[0];
        assert_eq!(
            attribute.constructor.parameters,
            vec![neoclr::metadata::Type::Named(format!("{namespace}Choice"))]
        );
        assert_eq!(
            attribute.arguments,
            vec![neoclr::metadata::AttributeArgument::Int32(-1)]
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("EnumAttributeMain()").unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn non_enum_attribute_parameter_tokens_are_rejected() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/EnumAttributes.report.json"
    ))
    .unwrap();
    let signature = report["Signature"].as_u64().unwrap() as usize;
    for token in [0, 4, 12, 16, 9] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/EnumAttributes.dll").to_vec();
        image[signature + 4] = token;
        assert!(metadata_container::decode(&image).is_err(), "token {token}");
    }
}

#[test]
fn grapheme_storage_retains_utf8_values_and_managed_address_flows() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/GraphemeStorage.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenGraphemeStorage.dll").as_slice(),
            "System",
        ),
    ] {
        let (app, _, core, root) = fixture::context(image);
        let character = app
            .types
            .iter()
            .find(|t| t.name == "System.Character")
            .unwrap();
        assert_eq!(
            character.representation,
            neoclr::metadata::Representation::Runtime
        );
        assert!(!character.is_reference_type && character.fields.is_empty());
        let seed = fixture::grapheme_seed();
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            std::slice::from_ref(&core),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        let prefix = if namespace.is_empty() { "" } else { "System." };
        let copy = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{prefix}GraphemeCopy(Char,Char)"))
                    .unwrap(),
            )
            .unwrap();
        for text in ["A", "é", "👩‍💻", "🇸🇪"] {
            assert_eq!(
                copy.invoke(
                    vec![Value::Char("x".into()), Value::Char(text.into())],
                    Limits::default()
                )
                .unwrap()
                .value,
                Value::Char(text.into())
            );
        }
        let host = fixture::grapheme_consumer(&app, namespace);
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, app], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn invalid_grapheme_storage_bindings_reject_before_execution() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/GraphemeStorage.report.json"
    ))
    .unwrap();
    let binding = report["Binding"].as_u64().unwrap() as usize;
    for kind in [3u32, 8, 0x180, 0x10080, 0x81] {
        let mut image =
            include_bytes!("fixtures/cli-nominal-extended/GraphemeStorage.dll").to_vec();
        image[binding + 4..binding + 8].copy_from_slice(&kind.to_le_bytes());
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn nested_types_preserve_lexical_identity_and_execute() {
    for (image, entry) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/NestedTypes.dll").as_slice(),
            "NestedMain()",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenNestedTypes.dll").as_slice(),
            "Example.NestedMain()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        for parent in ["First", "Second"] {
            let nested = app
                .types
                .iter()
                .find(|t| t.name == format!("Example.{parent}.Cell"))
                .unwrap();
            let owner = nested.declaring_type.as_ref().unwrap();
            assert_eq!(
                app.types[owner.index as usize].name,
                format!("Example.{parent}")
            );
            assert_eq!(owner.module, app.name);
            assert_eq!(
                nested.origin.as_ref().unwrap().full_name.as_deref(),
                Some(format!("Example.{parent}+Cell").as_str())
            );
            assert_eq!(
                nested.origin.as_ref().unwrap().declaring_type_token,
                Some(0x02000002 + owner.index)
            );
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn invalid_nested_ownership_rejects_before_execution() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/NestedTypes.report.json"
    ))
    .unwrap();
    let rows = report["Rows"].as_u64().unwrap() as usize;
    let source = include_bytes!("fixtures/cli-nominal-extended/NestedTypes.dll");
    for (offset, value) in [
        (rows, 0u16),
        (rows, 1),
        (rows + 2, 3),
        (rows + 2, 99),
        (rows + 4, 3),
    ] {
        let mut image = source.to_vec();
        image[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        assert!(metadata_container::decode(&image).is_err());
    }
    let mut cycle = source.to_vec();
    cycle[rows + 2..rows + 4].copy_from_slice(&5u16.to_le_bytes());
    cycle[rows + 6..rows + 8].copy_from_slice(&3u16.to_le_bytes());
    assert!(metadata_container::decode(&cycle).is_err());
}

#[test]
fn value_overrides_preserve_slots_and_managed_receivers() {
    for (image, entry) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/ValueOverrides.dll").as_slice(),
            "OverrideMain()",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenValueOverrides.dll").as_slice(),
            "Example.OverrideMain()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let method = app
            .functions
            .iter()
            .find(|f| f.name.ends_with("GetHashCode"))
            .unwrap();
        assert!(method.is_override && method.is_virtual && method.receiver_byref);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn new_and_abstract_value_slots_reject_before_execution() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/ValueOverrides.report.json"
    ))
    .unwrap();
    let offset = report["Flags"].as_u64().unwrap() as usize;
    for flags in [0x146u16, 0x546, 0x446] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/ValueOverrides.dll").to_vec();
        image[offset..offset + 2].copy_from_slice(&flags.to_le_bytes());
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn carrier_fields_truncate_bytes_and_copy_nested_values() {
    for (image, entry) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/CarrierStorage.dll").as_slice(),
            "StorageMain()",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenCarrierStorage.dll").as_slice(),
            "Example.StorageMain()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.functions.iter().any(|f| {
            f.body
                .iter()
                .any(|i| matches!(i, neoclr::metadata::Instruction::FieldAddress(_)))
        }));
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn recursive_inline_carrier_storage_rejects_before_execution() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/CarrierStorage.report.json"
    ))
    .unwrap();
    let mut image = include_bytes!("fixtures/cli-nominal-extended/CarrierStorage.dll").to_vec();
    image[report["TokenOffset"].as_u64().unwrap() as usize] = 8;
    assert!(metadata_container::decode(&image).is_err());
}

#[test]
fn scalar_fields_preserve_cli_storage_conversions() {
    for (image, entry, text, expected) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/ScalarFields.dll").as_slice(),
            "ScalarMain()",
            "TextReference()",
            "field text",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenScalarFields.dll").as_slice(),
            "Example.ScalarMain()",
            "Example.TextReference()",
            "configured",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for (name, result) in [
            (entry, Value::Int32(42)),
            (text, Value::String(expected.into())),
        ] {
            assert_eq!(
                program
                    .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                result
            );
        }
    }
}

#[test]
fn unsupported_scalar_field_signatures_reject() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/ScalarFields.report.json"
    ))
    .unwrap();
    for kind in [1, 0x0f] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/ScalarFields.dll").to_vec();
        image[report["KindOffset"].as_u64().unwrap() as usize] = kind;
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn string_binding_preserves_reference_ancestry_and_receiver() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/StringBinding.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenStringStorage.dll").as_slice(),
            "System.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let text = app
            .types
            .iter()
            .find(|t| t.name == "System.String")
            .unwrap();
        // Runtime String has intrinsic storage, not ordinary record-object storage.
        assert!(!text.is_reference_type);
        assert_eq!(
            text.representation,
            neoclr::metadata::Representation::Runtime
        );
        let echo = app
            .functions
            .iter()
            .find(|f| f.name.ends_with("Echo"))
            .unwrap();
        assert!(!echo.receiver_byref);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for (name, result) in [
            ("StringMain()", Value::Int32(42)),
            ("Roundtrip()", Value::String("e\u{301} 🦀".into())),
        ] {
            assert_eq!(
                program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{prefix}{name}")).unwrap()
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                result
            );
        }
    }
}

#[test]
fn invalid_string_binding_records_reject() {
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-nominal-extended/StringBinding.report.json"
    ))
    .unwrap();
    let record = report["Record"].as_u64().unwrap() as usize;
    for (offset, value) in [
        (record + 4, 15),
        (record + 4, 8),
        (record + 5, 1),
        (record + 6, 1),
    ] {
        let mut image = include_bytes!("fixtures/cli-nominal-extended/StringBinding.dll").to_vec();
        image[offset] = value;
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn nominal_static_imports_retain_owner_and_return_contract() {
    for (image, dependency, entry) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/StaticConsumer.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/StaticProvider.dll").as_slice(),
            "ImportMain()",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenStaticConsumer.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/RavenStaticProvider.dll").as_slice(),
            "Consumer.ImportMain()",
        ),
    ] {
        let app = metadata_container::decode(image).unwrap();
        let (provider, seed, core, root) = fixture::context(dependency);
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            &[core.clone(), provider.clone()],
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
        let mut wrong = provider.clone();
        wrong
            .functions
            .iter_mut()
            .find(|f| f.name == "Example.Math.Add")
            .unwrap()
            .returns = neoclr::metadata::Type::Boolean;
        assert!(
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core.clone(), wrong], &root)
                .and_then(|p| p.verify())
                .is_err()
        );
        let mut inaccessible = provider.clone();
        inaccessible
            .functions
            .iter_mut()
            .find(|f| f.name == "Example.Math.Add")
            .unwrap()
            .visibility = neoclr::metadata::Visibility::Private;
        assert!(
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core, inaccessible], &root)
                .and_then(|p| p.verify())
                .is_err()
        );
    }
}

#[test]
fn core_object_signatures_execute() {
    let image = include_bytes!("fixtures/cli-nominal-extended/RavenObject.dll");
    let (app, seed, core, root) = fixture::context(image);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("Example.ObjectMain()").unwrap()
            )
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn reference_type_tests_execute() {
    let image = include_bytes!("fixtures/cli-nominal-extended/RavenTypeTest.dll");
    let (app, seed, core, root) = fixture::context(image);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("Example.TypeTestMain()").unwrap()
            )
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn imported_instance_calls_preserve_string_receiver() {
    let image = include_bytes!("fixtures/cli-nominal-extended/StringInstanceConsumer.dll");
    let dependency = include_bytes!("fixtures/cli-nominal-extended/StringBinding.dll");
    let app = metadata_container::decode(image).unwrap();
    let (provider, seed, core, root) = fixture::context(dependency);
    let mut wrong = provider.clone();
    wrong
        .functions
        .iter_mut()
        .find(|f| f.name == "System.String.Echo")
        .unwrap()
        .instance = false;
    assert!(
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core.clone(), wrong], &root)
            .and_then(|program| program.verify())
            .is_err()
    );
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core, provider], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program
            .resolve_function(&neoclr::assembler::parse_function_ref("ImportMain()").unwrap())
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn raven_imported_instance_calls_preserve_string_receiver() {
    let image = include_bytes!("fixtures/cli-nominal-extended/RavenInstanceConsumer.dll");
    let dependency = include_bytes!("fixtures/cli-nominal-extended/RavenStringStorage.dll");
    let app = metadata_container::decode(image).unwrap();
    let (provider, seed, core, root) = fixture::context(dependency);
    let mut wrong = provider.clone();
    wrong
        .functions
        .iter_mut()
        .find(|f| f.name == "System.String.Echo")
        .unwrap()
        .instance = false;
    assert!(
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core.clone(), wrong], &root)
            .and_then(|program| program.verify())
            .is_err()
    );
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core, provider], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("Consumer.ImportMain()").unwrap()
            )
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn local_value_boxes_roundtrip_without_aliasing() {
    for (image, entry) in [
        (
            include_bytes!("fixtures/cli-nominal-extended/ValueBoxes.dll").as_slice(),
            "BoxMain()",
        ),
        (
            include_bytes!("fixtures/cli-nominal-extended/RavenValueBoxes.dll").as_slice(),
            "Example.BoxMain()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_value_pe_set_resolves_before_execution() {
    use neoclr::assembler::{ModuleInput, read_modules_with_object_root};
    let consumer = include_bytes!("fixtures/cli-imported-values/ValueForward.dll").as_slice();
    let provider = include_bytes!("fixtures/cli-nominal-extended/ValueBoxes.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let host = serde_json::to_string(&fixture::imported_value_caller()).unwrap();
    let core_json = serde_json::to_string(&core).unwrap();
    for images in [[consumer, provider], [provider, consumer]] {
        let modules = read_modules_with_object_root(
            &[
                ModuleInput::Json(&host),
                ModuleInput::MetadataPe(images[0]),
                ModuleInput::MetadataPe(images[1]),
                ModuleInput::Json(&core_json),
            ],
            &seed,
            &root,
        )
        .unwrap();
        let program =
            LoadedProgram::with_modules_and_object_root(&modules[0], &seed, &modules[1..], &root)
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref("ImportMain()").unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
    assert!(metadata_container::decode_modules(&[]).unwrap().is_empty());
    assert!(metadata_container::decode_modules(&[provider; 257]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    assert!(metadata_container::decode_modules(&[provider, provider]).is_err());
    assert!(
        metadata_container::decode_modules(&[
            include_bytes!("fixtures/cli-imported-values/WrongClassForward.dll"),
            provider
        ])
        .is_err()
    );
}

#[test]
fn authored_and_raven_imported_values_execute() {
    for (consumer, provider, name) in [
        (
            include_bytes!("fixtures/cli-imported-values/AuthoredValueForward.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/ValueBoxes.dll").as_slice(),
            "Forward",
        ),
        (
            include_bytes!("fixtures/cli-imported-values/RavenValueForward.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/RavenValueBoxes.dll").as_slice(),
            "Consumer.Forward",
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut dependencies = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        dependencies.push(core);
        let host = fixture::imported_value_caller_for(name, name == "Consumer.Forward");
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &dependencies, &root)
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref("ImportMain()").unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_struct_boxes_execute_with_provider_storage() {
    for (consumer, provider, name, probe) in [
        (
            include_bytes!("fixtures/cli-imported-values/ImportedBoxes.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/ValueBoxes.dll").as_slice(),
            "Forward",
            "ImportedProbe",
        ),
        (
            include_bytes!("fixtures/cli-imported-values/RavenImportedBoxes.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/RavenValueBoxes.dll").as_slice(),
            "Consumer.Forward",
            "Consumer.Matches",
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let object = neoclr::metadata::Type::Scoped {
            module: core.name.clone(),
            name: "System.Object".into(),
            arguments: vec![],
        };
        let mut dependencies = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        dependencies.push(core);
        let mut host = fixture::imported_value_caller_for(name, name == "Consumer.Forward");
        host.functions.extend(
            fixture::imported_box_probes(probe, object, probe != "ImportedProbe").functions,
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &dependencies, &root)
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref("ImportMain()").unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
        assert_eq!(
            program
                .resolve_function(&neoclr::assembler::parse_function_ref("ProbeMain()").unwrap())
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
        assert!(metadata_container::decode(consumer).is_err());
    }
}

#[test]
fn imported_grapheme_preserves_provider_and_utf8_storage() {
    for (consumer, provider, namespace, owner) in [
        (
            include_bytes!("fixtures/cli-imported-values/ImportedGrapheme.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/GraphemeStorage.dll").as_slice(),
            "",
            "GraphemeStorage",
        ),
        (
            include_bytes!("fixtures/cli-imported-values/RavenImportedGrapheme.dll").as_slice(),
            include_bytes!("fixtures/cli-nominal-extended/RavenGraphemeStorage.dll").as_slice(),
            "Consumer.",
            "RavenGraphemeStorage",
        ),
    ] {
        let (_, _, core, root) = fixture::context(provider);
        let seed = fixture::grapheme_seed();
        let modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        assert!(
            matches!(&modules[0].functions[0].returns, neoclr::metadata::Type::Scoped { module, name, .. } if module == owner && name == "System.Character")
        );
        let program = LoadedProgram::with_modules_and_object_root(
            &modules[0],
            &seed,
            &[modules[1].clone(), core],
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        let copy = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!(
                    "{namespace}ImportedCopy(Char,Char)"
                ))
                .unwrap(),
            )
            .unwrap();
        for value in ["A", "é", "👩‍💻", "🇸🇪"] {
            assert_eq!(
                copy.invoke(
                    vec![Value::Char("x".into()), Value::Char(value.into())],
                    Limits::default()
                )
                .unwrap()
                .value,
                Value::Char(value.into())
            );
        }
        assert!(metadata_container::decode(consumer).is_err());
    }
}

#[test]
fn imported_grapheme_boxing_uses_selected_external_object_root() {
    for (consumer, name) in [
        (
            include_bytes!("fixtures/cli-imported-values/RavenImportedGraphemeBoxes.dll")
                .as_slice(),
            "Consumer.ImportedCopy(Char,Char)",
        ),
        (
            include_bytes!("fixtures/cli-imported-values/AuthoredCharacterBoxes.dll").as_slice(),
            "ImportedCopy(Char,Char)",
        ),
    ] {
        let (modules, seed, root) = fixture::imported_grapheme_boxing_context(consumer);
        let program =
            LoadedProgram::with_modules_and_object_root(&modules[0], &seed, &modules[1..], &root)
                .unwrap();
        program.verify().unwrap();
        let copy = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        for value in ["A", "é", "👩‍💻", "🇸🇪"] {
            assert_eq!(
                copy.invoke(
                    vec![Value::Char("x".into()), Value::Char(value.into())],
                    Limits::default()
                )
                .unwrap()
                .value,
                Value::Char(value.into())
            );
        }
        let mut wrong = root.clone();
        wrong.index += 1;
        assert!(
            LoadedProgram::with_modules_and_object_root(&modules[0], &seed, &modules[1..], &wrong)
                .is_err()
        );
    }
}

#[test]
fn nominal_literal_fields_preserve_scalar_bits_without_storage() {
    use neoclr::metadata::{Instruction, LiteralValue};
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-literal-fields/LiteralFields.dll"
    ));
    let values = app
        .types
        .iter()
        .find(|t| t.name == "Example.Values")
        .unwrap();
    assert!(values.fields.is_empty() && values.static_fields.is_empty());
    assert_eq!(values.literal_fields.len(), 5);
    assert!(matches!(
        values.literal_fields[0].value,
        LiteralValue::Int32(42)
    ));
    assert!(matches!(
        values.literal_fields[1].value.instruction().unwrap(),
        Instruction::Float32 { bits: 0x7fc01234 }
    ));
    assert!(matches!(
        values.literal_fields[4].value.instruction().unwrap(),
        Instruction::Float64 {
            bits: 0x8000000000000000
        }
    ));
    let single = app
        .types
        .iter()
        .find(|t| t.name == "System.Single")
        .unwrap();
    assert!(single.fields.is_empty());
    assert!(matches!(
        single.literal_fields[0].value.instruction().unwrap(),
        Instruction::Float32 { bits: 0x7fc05678 }
    ));
    LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root)
        .unwrap()
        .verify()
        .unwrap();
    for invalid in [
        include_bytes!("fixtures/cli-literal-fields/WrongLiteralType.dll").as_slice(),
        include_bytes!("fixtures/cli-literal-fields/WrongLiteralFlags.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn raven_imports_literal_fields_with_floating_special_values() {
    let (_, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-literal-fields/NativeLiteralFields.dll"
    ));
    let modules = metadata_container::decode_modules(&[
        include_bytes!("fixtures/cli-literal-fields/RavenLiteralConsumer.dll"),
        include_bytes!("fixtures/cli-literal-fields/NativeLiteralFields.dll"),
    ])
    .unwrap();
    let program = LoadedProgram::with_modules_and_object_root(
        &modules[0],
        &seed,
        &[modules[1].clone(), core],
        &root,
    )
    .unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Consumer.Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn raven_floating_arithmetic_executes() {
    let (_, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-literal-fields/NativeLiteralFields.dll"
    ));
    let modules = metadata_container::decode_modules(&[
        include_bytes!("fixtures/cli-floating-arithmetic/RavenArithmetic.dll"),
        include_bytes!("fixtures/cli-literal-fields/NativeLiteralFields.dll"),
    ])
    .unwrap();
    let program = LoadedProgram::with_modules_and_object_root(
        &modules[0],
        &seed,
        &[modules[1].clone(), core],
        &root,
    )
    .unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Arithmetic.Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn floating_arithmetic_preserves_cli_categories_and_boundaries() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-floating-arithmetic/ArithmeticContracts.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let invoke = |signature: &str, arguments| {
        program
            .resolve_function(&neoclr::assembler::parse_function_ref(signature).unwrap())
            .unwrap()
            .invoke(arguments, Limits::default())
            .unwrap()
            .value
    };
    assert_eq!(
        invoke(
            "Example.Numbers.Mixed(Single,Double)",
            vec![Value::Single(1.5), Value::Double(2.5)]
        ),
        Value::Double(4.0)
    );
    assert_eq!(
        invoke(
            "Example.Numbers.Single(Single)",
            vec![Value::Single(16777216.0)]
        ),
        Value::Single(16777216.0)
    );
    let Value::Double(negative_zero) =
        invoke("Example.Numbers.Negate(Double)", vec![Value::Double(0.0)])
    else {
        panic!("expected Double")
    };
    assert_eq!(negative_zero.to_bits(), (-0.0f64).to_bits());
    for (left, right, expected) in [
        (-10.0, 6.0, -4.0),
        (10.0, f64::NEG_INFINITY, 10.0),
        (-0.0, 2.0, -0.0),
        (f64::MAX, f64::MIN_POSITIVE, 0.0),
        (f64::from_bits(3), f64::from_bits(2), f64::from_bits(1)),
    ] {
        let Value::Double(actual) = invoke(
            "Example.Numbers.Remainder(Double,Double)",
            vec![Value::Double(left), Value::Double(right)],
        ) else {
            panic!("expected Double")
        };
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
    for invalid in [
        include_bytes!("fixtures/cli-floating-arithmetic/FloatShift.dll").as_slice(),
        include_bytes!("fixtures/cli-floating-arithmetic/FloatNot.dll").as_slice(),
        include_bytes!("fixtures/cli-floating-arithmetic/MixedInteger.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn generic_declarations_preserve_formal_types_and_execute_closed_owners() {
    for image in [
        include_bytes!("fixtures/cli-generic-declarations/GenericDeclarations.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-declarations/RavenGenericDeclarations.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let mut parameter_row = 1;
        for ty in &app.types {
            assert!((1..=2).contains(&ty.generic_parameters.len()));
            assert!(ty.generic_parameters[0].is_some());
            assert_eq!(ty.is_reference_type, ty.name == "Example.Identity");
            for field in &ty.fields {
                assert_eq!(field.ty, neoclr::metadata::Type::TypeParameter(0));
            }
            assert_eq!(
                ty.origin.as_ref().unwrap().generic_parameter_tokens,
                (0..ty.generic_parameters.len())
                    .map(|i| 0x2a000000 + parameter_row + i as u32)
                    .collect::<Vec<_>>()
            );
            assert!(
                ty.origin
                    .as_ref()
                    .unwrap()
                    .full_name
                    .as_ref()
                    .unwrap()
                    .ends_with(&format!("`{}", ty.generic_parameters.len()))
            );
            parameter_row += ty.generic_parameters.len() as u32;
        }
        let mut mismatch = fixture::generic_declaration_host(&app, "Identity", false, 1);
        if let neoclr::metadata::Instruction::Call(target) = &mut mismatch.functions[0].body[1] {
            target.import.as_mut().unwrap().returns = neoclr::metadata::Type::Boolean;
        } else {
            panic!("expected imported call");
        }
        assert!(
            LoadedProgram::with_modules_and_object_root(
                &mismatch,
                &seed,
                &[core.clone(), app.clone()],
                &root
            )
            .is_err()
        );
        for (owner, arity) in [("Identity", 1), ("Cell", 1), ("Identity", 2)] {
            for tuple in [false, true] {
                let host = fixture::generic_declaration_host(&app, owner, tuple, arity);
                let program = LoadedProgram::with_modules_and_object_root(
                    &host,
                    &seed,
                    &[core.clone(), app.clone()],
                    &root,
                )
                .unwrap();
                program.verify().unwrap();
                let main = program
                    .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                    .unwrap();
                assert_eq!(
                    main.invoke(vec![], Limits::default()).unwrap().value,
                    Value::Int32(42)
                );
            }
        }
        let host = fixture::generic_both_arities_host(&app);
        let program = LoadedProgram::with_modules_and_object_root(
            &host,
            &seed,
            &[core.clone(), app.clone()],
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(84)
        );
    }
    for invalid in [
        include_bytes!("fixtures/cli-generic-declarations/WrongFieldVariable.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-declarations/WrongLocalVariable.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-declarations/WrongOrdinal.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-declarations/WrongFlags.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-declarations/WrongOwner.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-declarations/WrongVariable.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn generic_struct_field_storage_executes_instance_method() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-generic-declarations/GenericDeclarations.dll"
    ));
    let host = fixture::generic_storage_host(&app);
    let program =
        LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, app], &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn generic_initobj_resets_scalar_and_structural_storage() {
    for image in [
        include_bytes!("fixtures/cli-generic-initialization/GenericInitialization.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-initialization/RavenGenericInitialization.dll")
            .as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.functions
                .iter()
                .any(|f| f.body.iter().any(|op| matches!(
                    op,
                    neoclr::metadata::Instruction::InitializeObject(
                        neoclr::metadata::Type::TypeParameter(0)
                    )
                )))
        );
        for owner in ["Identity", "Cell"] {
            for host in [
                fixture::generic_initialization_host(&app, owner, false),
                fixture::generic_initialization_host(&app, owner, true),
                fixture::generic_reference_initialization_host(&app, owner),
            ] {
                let program = LoadedProgram::with_modules_and_object_root(
                    &host,
                    &seed,
                    &[core.clone(), app.clone()],
                    &root,
                )
                .unwrap();
                program.verify().unwrap();
                let main = program
                    .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                    .unwrap();
                assert_eq!(
                    main.invoke(vec![], Limits::default()).unwrap().value,
                    Value::Int32(0)
                );
            }
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-generic-initialization/WrongScope.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-initialization/NilToken.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-initialization/WrongTokenFamily.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-initialization/WrongLocal.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn generic_field_members_read_and_write_constructed_owners() {
    for image in [
        include_bytes!("fixtures/cli-generic-fields/GenericFields.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-fields/RavenGenericFields.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        for (host, expected) in [
            (fixture::generic_field_host(&app, "Identity", false), 42),
            (fixture::generic_field_host(&app, "Identity", true), 42),
            (fixture::generic_field_host(&app, "Cell", false), 42),
            (fixture::generic_field_host(&app, "Cell", true), 42),
            (fixture::generic_closed_field_host(&app), 42),
            (
                fixture::generic_clear_field_host(&app, "Identity", false),
                0,
            ),
            (fixture::generic_clear_field_host(&app, "Identity", true), 0),
            (fixture::generic_clear_field_host(&app, "Cell", false), 0),
            (fixture::generic_clear_field_host(&app, "Cell", true), 0),
        ] {
            let program = LoadedProgram::with_modules_and_object_root(
                &host,
                &seed,
                &[core.clone(), app.clone()],
                &root,
            )
            .unwrap();
            program.verify().unwrap();
            let main = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(expected)
            );
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-generic-fields/WrongCategory.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-fields/WrongArity.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-fields/WrongScope.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-fields/FieldAsMethod.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn constructed_generic_calls_execute_raven_code() {
    for (image, authored) in [
        (
            include_bytes!("fixtures/cli-generic-calls/GenericCalls.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("fixtures/cli-generic-calls/RavenGenericCalls.dll").as_slice(),
            false,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            std::slice::from_ref(&core),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        for name in ["ClassMain", "StructMain", "StaticMain"]
            .into_iter()
            .chain(authored.then_some("OverloadMain"))
            .chain(authored.then_some("ForwardMain"))
        {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
        if authored {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref("Example.NullMain()").unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap_err().code,
                neoclr::FaultCode::NullReference
            );
        } else {
            let host = fixture::generic_call_tuple_host(&app);
            let program =
                LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, app], &root)
                    .unwrap();
            program.verify().unwrap();
            let main = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-generic-calls/WrongScope.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-calls/WrongMember.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-calls/WrongConstructor.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-calls/UninstantiatedOwner.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn nominal_initobj_preserves_cli_defaults() {
    for (image, authored) in [
        (
            include_bytes!("fixtures/cli-nominal-initialization/NominalInitialization.dll")
                .as_slice(),
            true,
        ),
        (
            include_bytes!("fixtures/cli-nominal-initialization/RavenNominalInitialization.dll")
                .as_slice(),
            false,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in ["FreshMain", "ResetMain"]
            .into_iter()
            .chain(authored.then_some("ReferenceMain"))
            .chain(authored.then_some("ObjectMain"))
        {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(0)
            );
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-nominal-initialization/Nil.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-initialization/Module.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-initialization/WrongType.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-initialization/WrongFamily.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-initialization/Uninstantiated.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn memory_view_declarations_and_generic_properties_execute() {
    for (image, views) in [
        (
            include_bytes!("fixtures/cli-memory-view-declarations/MemoryViews.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("fixtures/cli-memory-view-declarations/RavenGenericProperties.dll")
                .as_slice(),
            false,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        if views {
            for kind in [
                neoclr::metadata::MemoryViewKind::Span,
                neoclr::metadata::MemoryViewKind::ReadOnlySpan,
                neoclr::metadata::MemoryViewKind::Memory,
                neoclr::metadata::MemoryViewKind::ReadOnlyMemory,
            ] {
                let definition = app.types.iter().find(|t| t.name == kind.name()).unwrap();
                assert_eq!(definition.memory_view, Some(kind));
                assert_eq!(
                    definition.properties[0].ty,
                    neoclr::metadata::Type::TypeParameter(0)
                );
            }
        }
        if views {
            let mut invalid = app.clone();
            let mut holder = invalid.types[0].clone();
            holder.name = "Example.IllegalHolder".into();
            holder.memory_view = None;
            holder.origin = None;
            holder.definition = None;
            holder.generic_parameters.clear();
            holder.properties.clear();
            holder.fields.push(neoclr::metadata::Field {
                name: "Borrowed".into(),
                visibility: neoclr::metadata::Visibility::Public,
                deferred: false,
                ty: neoclr::metadata::Type::Constructed {
                    definition: "System.Span".into(),
                    arguments: vec![neoclr::metadata::Type::Byte],
                },
            });
            invalid.types.push(holder);
            let rejected = LoadedProgram::with_modules_and_object_root(
                &invalid,
                &seed,
                std::slice::from_ref(&core),
                &root,
            )
            .and_then(|p| p.verify());
            assert!(
                rejected
                    .unwrap_err()
                    .to_string()
                    .contains("borrowed memory-view fields")
            );
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        if views {
            for name in ["MemoryDefault", "ReadOnlyMemoryDefault"] {
                let factory = program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("Example.{name}()"))
                            .unwrap(),
                    )
                    .unwrap();
                assert!(matches!(
                    factory.invoke(vec![], Limits::default()).unwrap().value,
                    Value::MemoryView(_)
                ));
            }
        }
        let entries = if views {
            vec![
                ("SpanMain", 0),
                ("ReadOnlySpanMain", 0),
                ("MemoryMain", 0),
                ("ReadOnlyMemoryMain", 0),
            ]
        } else {
            vec![
                ("PropertyMain", 42),
                ("IndexerMain", 42),
                ("DefaultMain", 0),
            ]
        };
        for (name, expected) in entries {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(expected)
            );
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-memory-view-declarations/WrongKind.dll").as_slice(),
        include_bytes!("fixtures/cli-memory-view-declarations/WrongFlags.dll").as_slice(),
        include_bytes!("fixtures/cli-memory-view-declarations/WrongToken.dll").as_slice(),
        include_bytes!("fixtures/cli-memory-view-declarations/DuplicateKind.dll").as_slice(),
        include_bytes!("fixtures/cli-memory-view-declarations/WrongShape.dll").as_slice(),
        include_bytes!("fixtures/cli-memory-view-declarations/WrongPropertyScope.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn callable_fields_preserve_generic_owner_scope() {
    for (image, authored) in [
        (
            include_bytes!("fixtures/cli-callable-fields/CallableFields.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("fixtures/cli-callable-fields/RavenCallableFields.dll").as_slice(),
            false,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.types.iter().any(|t| {
            t.fields
                .iter()
                .any(|f| matches!(f.ty, neoclr::metadata::Type::Function(_)))
        }));
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let names = if authored {
            vec!["ClassInvoke", "ClassReturn", "StructInvoke", "StructReturn"]
        } else {
            vec!["InvokeMain", "ReplaceMain", "ReturnMain"]
        };
        for name in names {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-callable-fields/WrongFieldScope.dll").as_slice(),
        include_bytes!("fixtures/cli-callable-fields/WrongConvention.dll").as_slice(),
        include_bytes!("fixtures/cli-callable-fields/WrongCallerScope.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(invalid).is_err());
    }
}

#[test]
fn wide_integer_storage_and_cli_i8_operations() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-wide-integers/RavenWideIntegers.dll").as_slice(),
            vec![
                "Example.SignedMain",
                "Example.UnsignedMain",
                "Example.ArithmeticMain",
                "Example.UnsignedArithmeticMain",
                "Example.ShiftMain",
                "Example.ConversionMain",
            ],
        ),
        (
            include_bytes!("fixtures/cli-wide-integers/WideIntegers.dll").as_slice(),
            vec![
                "Example.Probes.SignExtend",
                "Example.Probes.ZeroExtend",
                "Example.Probes.Shift",
            ],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn wide_integer_admission_rejects_mixed_widths_and_non_integer_shift_counts() {
    for image in [
        include_bytes!("fixtures/cli-wide-integers/MixedWidths.dll").as_slice(),
        include_bytes!("fixtures/cli-wide-integers/WrongShiftCount.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
    let module = metadata_container::decode(include_bytes!(
        "fixtures/cli-wide-integers/WideBindings.dll"
    ))
    .unwrap();
    assert!(module.types.iter().any(|t| t.name == "System.Int64"
        && t.representation == neoclr::metadata::Representation::Runtime));
    assert!(module.types.iter().any(|t| t.name == "System.UInt64"
        && t.representation == neoclr::metadata::Representation::Runtime));
}

#[test]
fn constructed_generic_field_storage_executes() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-constructed-storage/RavenConstructedStorage.dll")
                .as_slice(),
            vec!["ClassMain", "StructMain", "ReplaceMain", "NestedMain"],
        ),
        (
            include_bytes!("fixtures/cli-constructed-storage/ConstructedStorage.dll").as_slice(),
            vec!["Main"],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
    for image in [
        include_bytes!("fixtures/cli-constructed-storage/WrongScope.dll").as_slice(),
        include_bytes!("fixtures/cli-constructed-storage/WrongCategory.dll").as_slice(),
        include_bytes!("fixtures/cli-constructed-storage/WrongArity.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn readonly_fields_retain_constructor_initialization_and_reject_later_stores() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-readonly-fields/RavenReadonlyFields.dll").as_slice(),
            vec!["ClassMain", "StructMain", "CopyMain"],
        ),
        (
            include_bytes!("fixtures/cli-readonly-fields/ReadonlyFields.dll").as_slice(),
            vec!["Main"],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.types.iter().any(|t| {
            t.origin
                .as_ref()
                .is_some_and(|o| o.field_readonly.contains(&true))
        }));
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-readonly-fields/BadStore.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    let error = program.verify().unwrap_err();
    assert!(error.to_string().contains("readonly field"), "{error}");
}

#[test]
fn init_setter_modifiers_preserve_property_contracts() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-init-setters/RavenInitSetters.dll").as_slice(),
            vec!["ClassMain", "StructMain"],
        ),
        (
            include_bytes!("fixtures/cli-init-setters/InitSetters.dll").as_slice(),
            vec!["Main"],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.types
                .iter()
                .any(|t| t.properties.iter().any(|p| p.init_only))
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
    for image in [
        include_bytes!("fixtures/cli-init-setters/MissingMemberModifier.dll").as_slice(),
        include_bytes!("fixtures/cli-init-setters/OptionalModifier.dll").as_slice(),
        include_bytes!("fixtures/cli-init-setters/WrongMarker.dll").as_slice(),
        include_bytes!("fixtures/cli-init-setters/NonVoid.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn array_fields_preserve_storage_and_aliasing() {
    let image = include_bytes!("fixtures/cli-array-fields/RavenArrayFields.dll");
    let (app, seed, core, root) = fixture::context(image);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in [
        "ClassMain",
        "StructMain",
        "ReplaceMain",
        "JaggedMain",
        "AliasMain",
    ] {
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42),
            "{name}"
        );
    }
}

#[test]
fn array_instructions_preserve_defaults_and_bounds() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-array-fields/ArrayFields.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for (name, expected) in [("Main", 42), ("DefaultMain", 0)] {
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(expected)
        );
    }
    let bounds = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.BoundsMain()").unwrap())
        .unwrap();
    assert_eq!(
        bounds.invoke(vec![], Limits::default()).unwrap_err().code,
        neoclr::FaultCode::IndexOutOfRange
    );
    let null = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.NullMain()").unwrap())
        .unwrap();
    assert_eq!(
        null.invoke(vec![], Limits::default()).unwrap_err().code,
        neoclr::FaultCode::NullReference
    );
    assert!(
        metadata_container::decode(include_bytes!("fixtures/cli-array-fields/VoidElement.dll"))
            .is_err()
    );
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-array-fields/NilElementToken.dll"
        ))
        .is_err()
    );
}

#[test]
fn raven_string_constructor_retains_intrinsic_receiver_storage() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-string-construction/RavenStringConstruction.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for (name, expected) in [
        ("StringMain", Value::Int32(42)),
        ("Roundtrip", Value::String("e\u{301} 🦀".into())),
    ] {
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("System.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            expected
        );
    }
}

#[test]
fn argument_stores_preserve_long_and_short_cli_forms() {
    for image in [
        include_bytes!("fixtures/cli-string-construction/ArgumentStores.dll").as_slice(),
        include_bytes!("fixtures/cli-string-construction/ShortStore.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-string-construction/BadIndex.dll"
        ))
        .is_err()
    );
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-string-construction/StringConstruction.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Roundtrip()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::String("e\u{301} 🦀".into())
    );
}

#[test]
fn value_binding_preserves_erased_storage() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-value-binding/ValueBinding.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-value-binding/RavenValueBinding.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{prefix}Main()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let echo = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!(
                    "{prefix}Echo(System.Runtime.Value)"
                ))
                .unwrap(),
            )
            .unwrap();
        for payload in [
            Value::Void,
            Value::Int32(42),
            Value::String("structural storage".into()),
        ] {
            let carrier = Value::Erased(Box::new(payload));
            assert_eq!(
                echo.invoke(vec![carrier.clone()], Limits::default())
                    .unwrap()
                    .value,
                carrier
            );
        }
        assert!(
            echo.invoke(vec![Value::Int32(42)], Limits::default())
                .is_err()
        );
    }
    for image in [
        include_bytes!("fixtures/cli-value-binding/WrongKind.dll").as_slice(),
        include_bytes!("fixtures/cli-value-binding/WrongFlags.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn native_integer_signatures_storage_and_conversions() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-native-integers/NativeIntegers.dll").as_slice(),
            &[
                "Example.Probes.SignExtend",
                "Example.Probes.ZeroExtend",
                "Example.Probes.Truncate",
                "Example.Probes.Add",
                "Example.Probes.Subtract",
                "Example.Probes.Multiply",
                "Example.Probes.Divide",
                "Example.Probes.Remainder",
                "Example.Probes.DivideUnsigned",
                "Example.Probes.RemainderUnsigned",
                "Example.Probes.And",
                "Example.Probes.Or",
                "Example.Probes.Xor",
                "Example.Probes.Left",
                "Example.Probes.Right",
                "Example.Probes.RightUnsigned",
                "Example.Probes.Negate",
                "Example.Probes.Complement",
                "Example.Probes.NativeBranch",
                "Example.Probes.NativeComparison",
            ][..],
        ),
        (
            include_bytes!("fixtures/cli-native-integers/RavenNativeIntegers.dll").as_slice(),
            &[
                "Example.SignedMain",
                "Example.UnsignedMain",
                "Example.ConversionMain",
            ][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for entry in entries {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{entry}"
            );
        }
        if entries[0] == "Example.SignedMain" {
            let echo = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref("Example.Echo(UIntPtr)").unwrap(),
                )
                .unwrap();
            for value in [0, 42, usize::MAX] {
                assert_eq!(
                    echo.invoke(vec![Value::UIntPtr(value)], Limits::default())
                        .unwrap()
                        .value,
                    Value::UIntPtr(value)
                );
            }
        }
    }
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-native-integers/MixedWidths.dll"
        ))
        .is_err()
    );
    let bindings = metadata_container::decode(include_bytes!(
        "fixtures/cli-native-integers/NativeBindings.dll"
    ))
    .unwrap();
    assert!(bindings.types.iter().any(|t| t.name == "System.IntPtr"));
    assert!(bindings.types.iter().any(|t| t.name == "System.UIntPtr"));
}

#[test]
fn static_storage_initializers_preserve_cli_contracts() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-static-storage/StaticStorage.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.State.Main()").unwrap())
        .unwrap();
    for _ in 0..2 {
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let inherited = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.Derived.Main()").unwrap())
        .unwrap();
    assert_eq!(
        inherited.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-static-storage/WrongOpcode.dll"
        ))
        .is_err()
    );
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-static-storage/BadInitializer.dll"
        ))
        .is_err()
    );
    let (bad, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-static-storage/BadStore.dll"));
    let result = LoadedProgram::with_modules_and_object_root(&bad, &seed, &[core], &root);
    match result {
        Ok(program) => assert!(program.verify().is_err()),
        Err(error) => assert!(error.to_string().contains("readonly")),
    }
}

#[test]
fn raven_static_storage_keeps_closed_owners_independent() {
    let (app, seed, core, root) = fixture::static_storage_context(include_bytes!(
        "fixtures/cli-static-storage/RavenStaticStorage.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for entry in ["Example.Main()", "Example.GenericMain()"] {
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
            .unwrap();
        for _ in 0..2 {
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn unit_binding_keeps_values_distinct_from_no_result_and_null() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-unit-binding/UnitBinding.dll"));
    let unit = app.functions.iter().find(|f| f.name == "Unit").unwrap();
    assert_eq!(unit.returns, neoclr::metadata::Type::Void);
    assert!(!unit.no_result);
    assert!(
        app.functions
            .iter()
            .find(|f| f.name == "NoResult")
            .unwrap()
            .no_result
    );
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for entry in ["Main()", "Control()"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let echo = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Echo(Void)").unwrap())
        .unwrap();
    assert_eq!(
        echo.invoke(vec![Value::Void], Limits::default())
            .unwrap()
            .value,
        Value::Void
    );
    assert!(
        metadata_container::decode(include_bytes!("fixtures/cli-unit-binding/BadNull.dll"))
            .is_err()
    );
    assert!(
        metadata_container::decode(include_bytes!("fixtures/cli-unit-binding/BadEntry.dll"))
            .is_err()
    );
}

#[test]
fn raven_consumed_unit_call_materializes_value() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-unit-binding/RavenUnitBinding.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let method = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.Main()").unwrap())
        .unwrap();
    assert_eq!(
        method.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn category_constraints_preserve_flags_and_reject_invalid_arguments() {
    use neoclr::metadata::ConstraintKind;
    let image = include_bytes!("fixtures/cli-category-constraints/CategoryConstraints.dll");
    let (app, seed, core, root) = fixture::context(image);
    let value = app
        .types
        .iter()
        .find(|t| t.name == "Example.ValueOnly")
        .unwrap();
    assert_eq!(
        value
            .generic_constraints
            .iter()
            .map(|c| &c.kind)
            .collect::<Vec<_>>(),
        vec![
            &ConstraintKind::ValueType,
            &ConstraintKind::DefaultConstructor
        ]
    );
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in [
        "ValueOnly",
        "ReferenceOnly",
        "Constructible",
        "ReferenceConstructor",
    ] {
        let function = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}Main()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for image in [
        include_bytes!("fixtures/cli-category-constraints/Conflicting.dll").as_slice(),
        include_bytes!("fixtures/cli-category-constraints/Unsupported.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
    for violated in [
        include_bytes!("fixtures/cli-category-constraints/Violated.dll").as_slice(),
        include_bytes!("fixtures/cli-category-constraints/ViolatedValue.dll").as_slice(),
        include_bytes!("fixtures/cli-category-constraints/ViolatedConstructor.dll").as_slice(),
    ] {
        match metadata_container::decode(violated) {
            Err(error) => assert!(error.to_string().contains("constraint"), "{error}"),
            Ok(_) => {
                let (app, seed, core, root) = fixture::context(violated);
                match LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root) {
                    Err(error) => assert!(error.to_string().contains("constraint"), "{error}"),
                    Ok(program) => assert!(program.verify().is_err()),
                }
            }
        }
    }
}

#[test]
fn raven_category_constraints_execute() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-category-constraints/RavenCategoryConstraints.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in [
        "ValueOnly",
        "ReferenceOnly",
        "Constructible",
        "ReferenceConstructor",
    ] {
        let function = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}Main()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn closed_hierarchies_preserve_family_and_assembly_boundaries() {
    for (image, entry) in [
        (
            include_bytes!("fixtures/cli-closed-hierarchies/ClosedHierarchies.dll").as_slice(),
            "Main()",
        ),
        (
            include_bytes!("fixtures/cli-closed-hierarchies/RavenClosedHierarchies.dll").as_slice(),
            "Example.Main()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        for name in ["Example.Root", "Example.Contract"] {
            assert!(
                app.types
                    .iter()
                    .find(|t| t.name == name)
                    .unwrap()
                    .is_closed_hierarchy
            );
        }
        assert!(
            !app.types
                .iter()
                .find(|t| t.name == "Example.Child")
                .unwrap()
                .is_closed_hierarchy
        );
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            std::slice::from_ref(&core),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (relationship, parent, allowed) in [
            ("extends", "Root", false),
            ("implements", "Contract", false),
            ("extends", "Child", true),
            ("implements", "OpenContract", true),
        ] {
            let mut external = neoclr::assembler::assemble(
                ".module Outside\n.type class External\n.end\n.entry OutsideMain\n.function OutsideMain() -> Int32\nldc.i4 42\nret\n.end"
            ).unwrap();
            external.references = Some(vec![neoclr::metadata::ModuleReference::Name(
                app.name.clone(),
            )]);
            let parent = neoclr::metadata::Type::Named(format!("Example.{parent}"));
            if relationship == "extends" {
                external.types[0].base = Some(parent);
            } else {
                external.types[0].implements.push(parent);
            }
            let linked = LoadedProgram::with_modules_and_object_root(
                &external,
                &seed,
                &[core.clone(), app.clone()],
                &root,
            );
            if allowed {
                let linked = linked.unwrap();
                linked.verify().unwrap();
                assert_eq!(
                    linked.run(Limits::default()).unwrap().value,
                    Value::Int32(42)
                );
            } else {
                let error = match linked {
                    Err(error) => error,
                    Ok(_) => panic!("external closed child admitted"),
                };
                assert!(error.to_string().contains("closed"), "{error}");
            }
        }
    }
    for image in [
        include_bytes!("fixtures/cli-closed-hierarchies/Duplicate.dll").as_slice(),
        include_bytes!("fixtures/cli-closed-hierarchies/WrongToken.dll").as_slice(),
        include_bytes!("fixtures/cli-closed-hierarchies/WrongCategory.dll").as_slice(),
        include_bytes!("fixtures/cli-closed-hierarchies/MissingFeature.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn nested_generic_ownership_preserves_explicit_scopes_and_identity() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nested-generics/NestedGenerics.dll"
    ));
    for name in ["Example.Owner`1.Frame", "Example.Owner`2.Frame"] {
        let frame = app.types.iter().find(|t| t.name == name).unwrap();
        assert_eq!(frame.generic_parameters.len(), 2);
        assert!(
            frame
                .origin
                .as_ref()
                .unwrap()
                .declaring_type_token
                .is_some()
        );
    }
    let deep = app
        .types
        .iter()
        .find(|t| t.name == "Example.Owner`1.Frame`2.Deep")
        .unwrap();
    assert_eq!(deep.generic_parameters.len(), 3);
    assert!(!deep.is_reference_type);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for entry in ["Main()", "OtherMain()"] {
        let function = program
            .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn raven_nested_generic_value_type_executes() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nested-generics/RavenNestedGenerics.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let function = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.StructMain()").unwrap())
        .unwrap();
    assert_eq!(
        function.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn generic_pointer_storage_and_signature_flow_executes() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-pointers/Pointers.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let function = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        function.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn raven_pointer_storage_and_signature_flow_executes() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-pointers/RavenPointers.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let function = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.Main()").unwrap())
        .unwrap();
    assert_eq!(
        function.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn malformed_pointer_signatures_are_rejected() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-pointers/MixedPointerTargets.dll"
        ))
        .is_err()
    );
    for image in [
        include_bytes!("fixtures/cli-pointers/InvalidTarget.dll").as_slice(),
        include_bytes!("fixtures/cli-pointers/OutOfScope.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn runtime_type_handle_binding_preserves_token_storage() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-type-handle/TypeHandleBinding.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let function = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        function.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    let token = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Token()").unwrap())
        .unwrap()
        .invoke(vec![], Limits::default())
        .unwrap()
        .value;
    assert!(matches!(&token, Value::RuntimeTypeHandle(_)));
    let roundtrip = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Roundtrip()").unwrap())
        .unwrap();
    assert_eq!(
        roundtrip.invoke(vec![], Limits::default()).unwrap().value,
        token
    );
    let error = match program.resolve_function(
        &neoclr::assembler::parse_function_ref("Echo(RuntimeTypeHandle)").unwrap(),
    ) {
        Err(error) => error,
        Ok(_) => panic!("host handle parameter was admitted"),
    };
    assert!(
        error
            .to_string()
            .contains("cannot be imported from the host")
    );
    for image in [
        include_bytes!("fixtures/cli-type-handle/WrongKind.dll").as_slice(),
        include_bytes!("fixtures/cli-type-handle/WrongFlags.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn raven_type_handle_binding_executes_typeof_contract() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-type-handle/RavenTypeHandleBinding.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Example.Main()", "Example.GenericMain()"] {
        let function = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn nominal_type_constraints_preserve_class_and_interface_bounds() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nominal-constraints/NominalConstraints.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(
        &app,
        &seed,
        std::slice::from_ref(&core),
        &root,
    )
    .unwrap();
    program.verify().unwrap();
    for entry in ["ClassBoundMain()", "InterfaceBoundMain()"] {
        let function = program
            .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for image in [
        include_bytes!("fixtures/cli-nominal-constraints/DuplicateOwner.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-constraints/WrongOwner.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-constraints/WrongTarget.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
    let bad = metadata_container::decode(include_bytes!(
        "fixtures/cli-nominal-constraints/Violated.dll"
    ))
    .unwrap();
    let accepted = match LoadedProgram::with_modules_and_object_root(&bad, &seed, &[core], &root) {
        Ok(program) => program.verify().is_ok(),
        Err(_) => false,
    };
    assert!(!accepted, "unsatisfied class bound was admitted");
}

#[test]
fn raven_nominal_type_constraints_execute() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nominal-constraints/RavenNominalConstraints.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for entry in ["Example.ClassMain()", "Example.InterfaceMain()"] {
        let function = program
            .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn ordinary_system_namespaces_preserve_nominal_identity() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-system-namespace/SystemNamespace.dll").as_slice(),
            vec![
                "System.Main()",
                "System.Collections.Main()",
                "System.Runtime.Main()",
            ],
        ),
        (
            include_bytes!("fixtures/cli-system-namespace/RavenSystemNamespace.dll").as_slice(),
            vec!["System.Collections.Main()"],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for entry in entries {
            let function = program
                .resolve_function(&neoclr::assembler::parse_function_ref(entry).unwrap())
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-system-namespace/UnboundIntrinsic.dll"
        ))
        .is_err()
    );
}

#[test]
fn generic_interface_inheritance_dispatches_closed_slots() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-generic-interfaces/GenericInterfaces.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main()", "CovariantMain()", "ContravariantMain()"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn raven_generic_interface_variance_dispatches() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-generic-interfaces/RavenGenericInterfaces.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in [
        "Example.Main()",
        "Example.CovariantMain()",
        "Example.ContravariantMain()",
    ] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn malformed_generic_interface_metadata_is_rejected() {
    for image in [
        include_bytes!("fixtures/cli-generic-interfaces/InvalidVariance.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-interfaces/InvalidInterfaceScope.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-interfaces/BareGenericInterface.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn self_in_constructed_interface_edges_preserves_implementation() {
    for (image, name) in [
        (
            include_bytes!("fixtures/cli-self-interfaces/SelfInterfaces.dll").as_slice(),
            "Main()",
        ),
        (
            include_bytes!("fixtures/cli-self-interfaces/RavenSelfInterfaces.dll").as_slice(),
            "Example.Main()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let related = app
            .types
            .iter()
            .find(|t| t.name == "Example.Related")
            .unwrap();
        let current = related
            .properties
            .iter()
            .find(|p| p.name == "Current")
            .unwrap();
        assert_eq!(current.ty, neoclr::metadata::Type::SelfType);
        assert!(current.instance && current.getter.is_some());
        if name == "Main()" {
            let indexed = related
                .properties
                .iter()
                .find(|p| p.name == "Item")
                .unwrap();
            assert_eq!(indexed.parameters, vec![neoclr::metadata::Type::SelfType]);
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn self_interface_edge_requires_interface_owner() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-self-interfaces/InvalidOwner.dll"
        ))
        .is_err()
    );
}

#[test]
fn self_interface_spec_cannot_own_executable_member() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-self-interfaces/InvalidMemberOwner.dll"
        ))
        .is_err()
    );
}

#[test]
fn internal_call_declarations_bind_existing_runtime_services() {
    for (image, name) in [
        (
            include_bytes!("fixtures/cli-internal-calls/InternalCalls.dll").as_slice(),
            "Main()",
        ),
        (
            include_bytes!("fixtures/cli-internal-calls/RavenInternalCalls.dll").as_slice(),
            "neoCLR.Runtime.Main()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.functions.iter().any(|f| f.is_internal_call()));
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        let native_name = name.replace("Main()", "NativeMain()");
        let native = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&native_name).unwrap())
            .unwrap();
        assert_eq!(
            native.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for image in [
        include_bytes!("fixtures/cli-internal-calls/Body.dll").as_slice(),
        include_bytes!("fixtures/cli-internal-calls/Instance.dll").as_slice(),
        include_bytes!("fixtures/cli-internal-calls/UnsupportedFlag.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn internal_call_binding_still_rejects_unknown_services() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-internal-calls/UnknownService.dll"
    ));
    let accepted = match LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root) {
        Ok(program) => program.verify().is_ok(),
        Err(_) => false,
    };
    assert!(!accepted, "unknown internal call was admitted");
}

#[test]
fn floating_integer_conversions_preserve_runtime_saturation() {
    for (image, name) in [
        (
            include_bytes!("fixtures/cli-floating-conversions/FloatingConversions.dll").as_slice(),
            "Main()",
        ),
        (
            include_bytes!("fixtures/cli-floating-conversions/RavenFloatingConversions.dll")
                .as_slice(),
            "Example.Main()",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn generic_method_specs_preserve_forwarding_and_locals() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-generic-methods/GenericMethods.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main()", "DoubleMain()", "InstanceMain()", "OverloadMain()"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn raven_generic_method_forwarding_executes() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-generic-methods/RavenGenericMethods.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in [
        "Example.Main()",
        "Example.DoubleMain()",
        "Example.OverloadMain()",
    ] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[path = "support/cli_generic_methods.rs"]
mod generic_method_fixture;

#[test]
fn generic_method_structural_arguments_roundtrip() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-generic-methods/StructuralGenericMethods.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-generic-methods/RavenGenericMethods.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (library, seed, core, root) = fixture::context(image);
        let host = generic_method_fixture::tuple_caller(&library, prefix);
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, library], &root)
                .unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref("TupleHostMain()").unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn malformed_generic_method_metadata_rejects() {
    for image in [
        include_bytes!("fixtures/cli-generic-methods/DuplicateOverload.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-methods/InvalidTokenScope.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-methods/WrongOwner.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-methods/InvalidMvar.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-methods/WrongArity.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-methods/NongenericTarget.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn terminal_failures_preserve_diagnostics_and_caller_termination() {
    for (image, prefix, diagnostic) in [
        (
            include_bytes!("fixtures/cli-terminal-failure/TerminalFailure.dll").as_slice(),
            "",
            "terminal ☃ diagnostic",
        ),
        (
            include_bytes!("fixtures/cli-terminal-failure/RavenTerminalFailure.dll").as_slice(),
            "Example.",
            "Non-exhaustive match",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{prefix}Main()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for name in if prefix.is_empty() {
            vec!["Failure", "Caller"]
        } else {
            vec!["Failure"]
        } {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{prefix}{name}()")).unwrap(),
                )
                .unwrap();
            let fault = entry.invoke(vec![], Limits::default()).unwrap_err();
            assert_eq!(fault.code, neoclr::FaultCode::UserFault);
            assert_eq!(fault.message, diagnostic);
        }
    }
}

#[test]
fn terminal_failure_rejects_nonstring_and_nonempty_stack_encodings() {
    for image in [
        include_bytes!("fixtures/cli-terminal-failure/DirtyStack.dll").as_slice(),
        include_bytes!("fixtures/cli-terminal-failure/NonString.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn nullable_annotations_retain_scalar_vector_and_return_metadata() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nullable/NullableContracts.dll"
    ));
    for name in ["Nested", "Uniform"] {
        let function = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(name))
            .unwrap();
        let origin = function.origin.as_ref().unwrap();
        assert!(origin.return_token.is_some());
        assert_eq!(origin.nullable_annotations.len(), 2);
        for annotation in &origin.nullable_annotations {
            assert!([-1, 0].contains(&annotation.position));
            assert_eq!(annotation.uniform, name == "Uniform");
            assert_eq!(
                annotation.flags,
                if name == "Uniform" {
                    vec![2]
                } else {
                    vec![1, 2]
                }
            );
        }
    }
    let return_only = app
        .functions
        .iter()
        .find(|f| f.name.ends_with("ReturnOnly"))
        .unwrap()
        .origin
        .as_ref()
        .unwrap();
    assert_eq!(return_only.nullable_annotations.len(), 1);
    assert_eq!(return_only.nullable_annotations[0].position, -1);
    assert_eq!(return_only.parameter_tokens, vec![0]);
    LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root)
        .unwrap()
        .verify()
        .unwrap();
}

#[test]
fn nullable_annotations_preserve_raven_import_and_null_execution() {
    let consumer = metadata_container::decode(include_bytes!(
        "fixtures/cli-nullable/RavenNullableConsumer.dll"
    ))
    .unwrap();
    let (library, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-nullable/RavenNullable.dll"));
    let echo = library
        .functions
        .iter()
        .find(|f| f.name.ends_with(".Echo"))
        .unwrap();
    assert_eq!(echo.origin.as_ref().unwrap().nullable_annotations.len(), 2);
    let program =
        LoadedProgram::with_modules_and_object_root(&consumer, &seed, &[core, library], &root)
            .unwrap();
    program.verify().unwrap();
    let entry = program
        .resolve_function(
            &neoclr::assembler::parse_function_ref("Example.NullableConsumer.Main()").unwrap(),
        )
        .unwrap();
    assert_eq!(
        entry.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn nullable_annotations_reject_malformed_payloads() {
    for image in [
        include_bytes!("fixtures/cli-nullable/InvalidFlags.dll").as_slice(),
        include_bytes!("fixtures/cli-nullable/InvalidVectorLength.dll").as_slice(),
        include_bytes!("fixtures/cli-nullable/InvalidProlog.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn value_operations_preserve_generic_exact_type_storage() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-value-operations/ValueOperations.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main()", "Match()", "Different()"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(name).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let mismatch = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Mismatch()").unwrap())
        .unwrap();
    assert!(mismatch.invoke(vec![], Limits::default()).is_err());
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-value-operations/MissingFeature.dll"
        ))
        .is_err()
    );
}

#[test]
fn raven_value_operations_preserve_scalar_and_structural_payloads() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-value-operations/ValueOperations.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-value-operations/RavenValueOperations.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (library, seed, core, root) = fixture::context(image);
        let host = generic_method_fixture::tuple_caller(&library, prefix);
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, library], &root)
                .unwrap();
        program.verify().unwrap();
        for name in [
            "TupleHostMain()".to_owned(),
            format!("{prefix}Main()"),
            format!("{prefix}Match()"),
        ] {
            let entry = program
                .resolve_function(&neoclr::assembler::parse_function_ref(&name).unwrap())
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
        if !prefix.is_empty() {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref("Example.NullMain()").unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
        let mismatch = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{prefix}Mismatch()")).unwrap(),
            )
            .unwrap();
        assert!(
            mismatch
                .invoke(vec![], Limits::default())
                .unwrap_err()
                .message
                .contains("erased value contains")
        );
    }
}

#[test]
fn raven_array_factory_initializes_slots_and_preserves_identity() {
    let image = include_bytes!("fixtures/cli-initialized-arrays/RavenArrayFactory.dll");
    let (library, seed, core, root) = fixture::context(image);
    let program =
        LoadedProgram::with_modules_and_object_root(&library, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Bytes", "References", "Empty"] {
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let entry = program
        .resolve_function(
            &neoclr::assembler::parse_function_ref("Example.NegativeLength()").unwrap(),
        )
        .unwrap();
    assert!(
        entry
            .invoke(vec![], Limits::default())
            .unwrap_err()
            .message
            .contains("non-negative")
    );
}

#[test]
fn raven_static_class_preserves_selected_object_root_and_nullable_calls() {
    let image = include_bytes!("fixtures/cli-static-roots/RavenStaticRoots.dll");
    let (app, seed, core, root_module, root) = fixture::static_root_context(image);
    let utility = app
        .types
        .iter()
        .find(|ty| ty.name == "Example.Utilities")
        .unwrap();
    assert!(utility.is_abstract && utility.is_sealed);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core, root_module], &root)
            .unwrap();
    program.verify().unwrap();
    let entry = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.Main()").unwrap())
        .unwrap();
    assert_eq!(
        entry.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn static_class_admission_does_not_admit_abstract_value_types() {
    let image = include_bytes!("fixtures/cli-static-roots/AbstractValue.dll");
    assert!(
        neoclr::metadata_container::decode(image)
            .unwrap_err()
            .to_string()
            .contains("value types cannot be abstract")
    );
}

#[test]
fn cli_parameter_defaults_preserve_scalar_bits_text_and_explicit_null() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-parameter-defaults/Defaults.dll"
    ));
    let method = app
        .functions
        .iter()
        .find(|f| f.name.ends_with(".Read"))
        .unwrap();
    let values = method
        .parameter_defaults
        .iter()
        .map(|d| {
            let d = d.as_ref().unwrap();
            (d.kind.as_str(), d.value.as_str())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        vec![
            ("Int32", "42"),
            ("Boolean", "true"),
            ("SByte", "-7"),
            ("Byte", "255"),
            ("Int16", "-32768"),
            ("UInt16", "65535"),
            ("UInt32", "4294967295"),
            ("Int64", "-9223372036854775808"),
            ("UInt64", "18446744073709551615"),
            ("Single", "80000000"),
            ("Double", "8000000000000000"),
            ("String", "héllo 🌍"),
            ("Null", "")
        ]
    );
    LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root)
        .unwrap()
        .verify()
        .unwrap();
}

#[test]
fn cli_parameter_defaults_reject_malformed_rows_and_values() {
    for image in [
        include_bytes!("fixtures/cli-parameter-defaults/MissingOptional.dll").as_slice(),
        include_bytes!("fixtures/cli-parameter-defaults/ReturnDefault.dll").as_slice(),
        include_bytes!("fixtures/cli-parameter-defaults/MismatchedKind.dll").as_slice(),
        include_bytes!("fixtures/cli-parameter-defaults/DuplicateConstant.dll").as_slice(),
        include_bytes!("fixtures/cli-parameter-defaults/InvalidBoolean.dll").as_slice(),
        include_bytes!("fixtures/cli-parameter-defaults/InvalidNull.dll").as_slice(),
        include_bytes!("fixtures/cli-parameter-defaults/InvalidUtf16.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn raven_parameter_defaults_survive_artifact_only_import() {
    let consumer = metadata_container::decode_modules(&[
        include_bytes!("fixtures/cli-parameter-defaults/RavenDefaultsConsumer.dll"),
        include_bytes!("fixtures/cli-parameter-defaults/RavenDefaults.dll"),
    ])
    .unwrap()
    .remove(0);
    let (library, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-parameter-defaults/RavenDefaults.dll"
    ));
    assert_eq!(
        library
            .functions
            .iter()
            .find(|f| f.name == "Example.Read")
            .unwrap()
            .parameter_defaults[0]
            .as_ref()
            .unwrap()
            .value,
        "42"
    );
    let program =
        LoadedProgram::with_modules_and_object_root(&consumer, &seed, &[core, library], &root)
            .unwrap();
    program.verify().unwrap();
    let direct = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Example.Read(Int32)").unwrap())
        .unwrap();
    assert!(direct.invoke(vec![], Limits::default()).is_err());
    for name in ["Main", "Explicit", "Nominal"] {
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("App.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn cli_out_parameters_preserve_assignment_and_generic_storage() {
    let (app, seed, core, root) = fixture::context(include_bytes!("fixtures/cli-out/Out.dll"));
    assert_eq!(
        app.functions
            .iter()
            .find(|f| f.name == "Fill")
            .unwrap()
            .out_parameters,
        vec![0]
    );
    assert!(
        app.functions
            .iter()
            .find(|f| f.name == "Read")
            .unwrap()
            .out_parameters
            .is_empty()
    );
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Generic", "Boolean", "Reference"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn cli_out_parameters_reject_invalid_return_and_uninitialized_ref_input() {
    assert!(metadata_container::decode(include_bytes!("fixtures/cli-out/ReturnOut.dll")).is_err());
    let (app, seed, core, root) = fixture::context(include_bytes!("fixtures/cli-out/RefInput.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    assert!(program.verify().is_err());
}

#[test]
fn raven_out_parameters_survive_artifact_only_import() {
    let library_image = include_bytes!("fixtures/cli-out/RavenOut.dll");
    let consumer = metadata_container::decode_modules(&[
        include_bytes!("fixtures/cli-out/RavenOutConsumer.dll"),
        library_image,
    ])
    .unwrap()
    .remove(0);
    let (library, seed, core, root) = fixture::context(library_image);
    let program =
        LoadedProgram::with_modules_and_object_root(&consumer, &seed, &[core, library], &root)
            .unwrap();
    program.verify().unwrap();
    for name in ["Consumer.Main", "Example.GenericMain"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn cli_array_length_preserves_native_stack_and_raven_int32_results() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-array-length/Lengths.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-array-length/RavenLengths.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in ["Main", "Bytes", "References", "Jagged", "Empty", "Null"] {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{prefix}{name}()")).unwrap(),
                )
                .unwrap();
            let result = entry.invoke(vec![], Limits::default());
            if name == "Null" {
                assert_eq!(result.unwrap_err().code, neoclr::FaultCode::NullReference);
            } else {
                assert_eq!(result.unwrap().value, Value::Int32(42));
            }
        }
    }
}

#[test]
fn cli_array_length_rejects_scalars_and_faults_on_literal_null() {
    assert!(
        metadata_container::decode(include_bytes!("fixtures/cli-array-length/Scalar.dll"))
            .unwrap_err()
            .message
            .contains("ldlen requires an array reference")
    );
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-array-length/LiteralNull.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let entry = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        entry.invoke(vec![], Limits::default()).unwrap_err().code,
        neoclr::FaultCode::NullReference
    );
}

#[test]
fn cli_method_categories_preserve_constraints_and_execute_raven() {
    for (image, entries) in [
        (
            include_bytes!("fixtures/cli-method-categories/Categories.dll").as_slice(),
            vec![
                "ValueMain",
                "ReferenceMain",
                "ConstructorMain",
                "ValueConstructorMain",
            ],
        ),
        (
            include_bytes!("fixtures/cli-method-categories/RavenCategories.dll").as_slice(),
            vec!["Example.Main", "Example.Reference", "Example.Constructor"],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.functions
                .iter()
                .any(|f| !f.generic_constraints.is_empty())
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn cli_method_categories_reject_invalid_flags_and_violated_instantiations() {
    for image in [
        include_bytes!("fixtures/cli-method-categories/Invalid1.dll").as_slice(),
        include_bytes!("fixtures/cli-method-categories/Invalid12.dll").as_slice(),
        include_bytes!("fixtures/cli-method-categories/Invalid32.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-method-categories/Violated.dll"
    ));
    let result = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root);
    assert!(result.is_err() || result.unwrap().verify().is_err());
}

#[test]
fn raven_value_constrained_generic_boxes_roundtrip() {
    let image = include_bytes!("fixtures/cli-generic-boxes/RavenGenericBoxes.dll");
    let root_image = include_bytes!("fixtures/cli-nominal-extended/RavenObjectRoot.dll");
    let (root_module, seed, root) = fixture::owned_root_context(root_image);
    let app = metadata_container::decode_modules(&[image, root_image])
        .unwrap()
        .remove(0);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[root_module], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Boolean", "Floating", "Owner"] {
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn cli_value_constrained_generic_boxes_preserve_exact_type() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-generic-boxes/GenericBoxes.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Boolean", "Floating", "Scalar", "Enum", "Mismatch"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        let result = entry.invoke(vec![], Limits::default());
        if name == "Mismatch" {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap().value, Value::Int32(42));
        }
    }
}

#[test]
fn cli_to_float_conversions_roundtrip() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-to-float/ToFloat.dll").as_slice(),
            &[
                "Signed",
                "Wide",
                "Unsigned",
                "UnsignedWide",
                "Single",
                "Narrow",
                "Infinity",
            ][..],
        ),
        (
            include_bytes!("fixtures/cli-to-float/RavenToFloat.dll").as_slice(),
            &["Example.Main"][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn cli_tuple_reads_roundtrip() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-tuple-read/TupleReads.dll").as_slice(),
            &["Main"][..],
        ),
        (
            include_bytes!("fixtures/cli-tuple-read/RavenTupleReads.dll").as_slice(),
            &["Example.Main"][..],
        ),
    ] {
        let (mut app, seed, core, root) = fixture::context(image);
        let read = app
            .functions
            .iter()
            .find(|f| f.name.ends_with("Read"))
            .unwrap();
        let target = neoclr::metadata::FunctionRef {
            name: read.name.clone(),
            owner: None,
            instance: false,
            definition: None,
            generic_arguments: vec![],
            parameters: read.parameters.clone(),
            import: None,
        };
        let tuple_type = read.parameters[0].clone();
        let mut caller = app
            .functions
            .iter()
            .find(|f| f.name.ends_with("Main"))
            .unwrap()
            .clone();
        caller.name = "Nonzero".into();
        caller.namespace.clear();
        caller.definition = None;
        caller.origin = None;
        caller.locals.clear();
        use neoclr::metadata::Instruction as I;
        caller.body = vec![
            I::Int(7),
            I::Int(42),
            I::New(tuple_type),
            I::Call(target),
            I::Return,
        ];
        app.functions.push(caller);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let result = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Nonzero()").unwrap())
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap();
        assert_eq!(result.value, Value::Int32(42));
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn cli_tuple_field_invalid_position_is_rejected() {
    let mut image = include_bytes!("fixtures/cli-tuple-read/TupleReads.dll").to_vec();
    let position = image
        .windows(6)
        .position(|bytes| bytes == b"Item2\0")
        .unwrap();
    image[position + 4] = b'3';
    assert!(metadata_container::decode(&image).is_err());
}

#[test]
fn cli_parameter_arrays_execute_and_import() {
    let library_image = include_bytes!("fixtures/cli-params/RavenParameterArrays.dll");
    for (image, name, imported) in [
        (
            include_bytes!("fixtures/cli-params/ParameterArrays.dll").as_slice(),
            "Main",
            false,
        ),
        (
            include_bytes!("fixtures/cli-params/RavenIndexer.dll").as_slice(),
            "IndexerProbe.Main",
            false,
        ),
        (library_image.as_slice(), "Example.Main", false),
        (
            include_bytes!("fixtures/cli-params/RavenParameterArrayImport.dll").as_slice(),
            "Imported.Main",
            true,
        ),
    ] {
        let (_, seed, core, root) = fixture::context(if imported { library_image } else { image });
        let app = metadata_container::decode(image).unwrap();
        let mut dependencies = vec![core];
        if imported {
            dependencies.push(fixture::context(library_image).0);
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &dependencies, &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn cli_parameter_array_return_marker_is_rejected() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-params/InvalidReturnMarker.dll"
        ))
        .is_err()
    );
}

#[test]
fn raven_unconstrained_generic_boxes_roundtrip() {
    let image = include_bytes!("fixtures/cli-unconstrained-boxes/RavenUnconstrainedBoxes.dll");
    let root_image = include_bytes!("fixtures/cli-nominal-extended/RavenObjectRoot.dll");
    let (root_module, seed, root) = fixture::owned_root_context(root_image);
    let app = metadata_container::decode_modules(&[image, root_image])
        .unwrap()
        .remove(0);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[root_module], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Reference", "Null", "OwnerValue", "OwnerReference"] {
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn cli_unconstrained_generic_boxes_preserve_exact_type() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-unconstrained-boxes/UnconstrainedBoxes.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Boolean", "Floating", "Scalar", "Enum", "Mismatch"] {
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        let result = entry.invoke(vec![], Limits::default());
        if name == "Mismatch" {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap().value, Value::Int32(42));
        }
    }
}

#[test]
fn cli_explicit_interface_methods_dispatch() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-explicit/ExplicitMethods.dll").as_slice(),
            &["Main"][..],
        ),
        (
            include_bytes!("fixtures/cli-explicit/RavenExplicit.dll").as_slice(),
            &["Example.Main", "Example.Other"][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert_eq!(
            app.functions
                .iter()
                .filter(|f| !f.interface_implementations.is_empty())
                .count(),
            2
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn cli_duplicate_explicit_interface_mapping_is_rejected() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-explicit/DuplicateMethodImpl.dll"
        ))
        .is_err()
    );
}

#[test]
fn cli_bound_methods_execute() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-bound-methods/BoundMethods.dll").as_slice(),
            &["Generic", "Instance", "Interface", "Virtual"][..],
        ),
        (
            include_bytes!("fixtures/cli-bound-methods/RavenBoundMethods.dll").as_slice(),
            &[
                "Example.Main",
                "Example.Generic",
                "Example.Instance",
                "Example.Interface",
                "Example.Virtual",
            ][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn cli_virtual_binding_checks_null_before_invocation() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-bound-methods/BoundMethods.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let entry = program
        .resolve_function(&neoclr::assembler::parse_function_ref("NullBinding()").unwrap())
        .unwrap();
    assert_eq!(
        entry.invoke(vec![], Limits::default()).unwrap_err().code,
        neoclr::FaultCode::NullReference
    );
}

#[test]
fn cli_virtual_binding_rejects_partial_and_direct_virtual_sequences() {
    let original = include_bytes!("fixtures/cli-bound-methods/BoundMethods.dll");
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-bound-methods/report.json")).unwrap();
    let code = report["Code"].as_u64().unwrap() as usize;
    let bind = report["Bind"].as_u64().unwrap() as usize;
    for target in [bind + 1, bind + 7] {
        let mut bytes = original.to_vec();
        bytes[code] = 0x38;
        bytes[code + 1..code + 5].copy_from_slice(&((target - code - 5) as i32).to_le_bytes());
        assert!(metadata_container::decode(&bytes).is_err());
    }
    let mut direct = original.to_vec();
    direct[bind] = 0; // Remove dup and request direct ldftn of a virtual slot.
    direct[bind + 2] = 6;
    assert!(metadata_container::decode(&direct).is_err());
}

#[test]
fn method_attributes_retain_data_without_executing_constructors() {
    use neoclr::metadata::AttributeArgument;
    for image in [
        include_bytes!("fixtures/cli-method-attributes/MethodAttributes.dll").as_slice(),
        include_bytes!("fixtures/cli-method-attributes/RavenMethodAttributes.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(app.assemblies[0].custom_attributes.is_empty());
        assert!(app.assemblies[0].module_custom_attributes.is_empty());
        assert!(app.types.iter().all(|t| t.custom_attributes.is_empty()));
        for name in ["Main", "Read"] {
            let method = app
                .functions
                .iter()
                .find(|m| m.name == name || m.name.ends_with(&format!(".{name}")))
                .unwrap();
            let attribute = &method.custom_attributes[0];
            assert_eq!(method.custom_attributes.len(), 1);
            assert_eq!(
                attribute.arguments,
                vec![
                    AttributeArgument::String(Some("method ☃".into())),
                    AttributeArgument::Int32(7),
                    AttributeArgument::Boolean(true)
                ]
            );
            assert_eq!(attribute.named_arguments[0].name, "Number");
            assert_eq!(
                attribute.named_arguments[0].value,
                AttributeArgument::Int32(9)
            );
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn invalid_method_attribute_parents_reject() {
    let original = include_bytes!("fixtures/cli-method-attributes/MethodAttributes.dll");
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-method-attributes/report.json")).unwrap();
    let row = report["Row"].as_u64().unwrap() as usize;
    for parent in [0u16, 0xffe0] {
        let mut bytes = original.to_vec();
        bytes[row..row + 2].copy_from_slice(&parent.to_le_bytes());
        assert!(metadata_container::decode(&bytes).is_err());
    }
}

#[test]
fn external_method_attributes_retain_constructor_identity() {
    let app = metadata_container::decode(include_bytes!(
        "fixtures/cli-method-attributes/ExternalMethodAttributes.dll"
    ))
    .unwrap();
    let legacy = app.functions.iter().find(|m| m.name == "Legacy").unwrap();
    let attribute = &legacy.custom_attributes[0];
    assert_eq!(
        attribute.arguments,
        vec![neoclr::metadata::AttributeArgument::String(Some(
            "legacy method".into()
        ))]
    );
    assert!(
        matches!(&attribute.constructor.owner, Some(neoclr::metadata::Type::Scoped {name, ..}) if name == "System.ObsoleteAttribute")
    );
}

#[test]
fn function_constraints_preserve_categories_and_execution() {
    use neoclr::metadata::ConstraintKind;
    for image in [
        include_bytes!("fixtures/cli-function-constraints/FunctionConstraints.dll").as_slice(),
        include_bytes!("fixtures/cli-function-constraints/RavenFunctionConstraints.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let echo = app.functions.iter().find(|f| f.name == "Echo").unwrap();
        assert_eq!(
            echo.generic_constraints[0].kind,
            ConstraintKind::FunctionType
        );
        let holder = app
            .types
            .iter()
            .find(|t| t.name.ends_with("Holder"))
            .unwrap();
        assert_eq!(
            holder.generic_constraints[0].kind,
            ConstraintKind::FunctionType
        );
        let mut invalid = app.clone();
        for method in &mut invalid.functions {
            for instruction in &mut method.body {
                if let neoclr::metadata::Instruction::Call(target) = instruction {
                    if target.name == "Echo" {
                        target.generic_arguments = vec![neoclr::metadata::Type::Int32];
                        target.parameters = vec![neoclr::metadata::Type::Int32];
                    }
                }
            }
        }
        let error = match LoadedProgram::with_modules_and_object_root(
            &invalid,
            &seed,
            std::slice::from_ref(&core),
            &root,
        ) {
            Ok(program) => program.verify().unwrap_err(),
            Err(error) => error,
        };
        assert!(error.message.contains("constraint"), "{}", error.message);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let main = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            main.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn invalid_function_constraints_reject() {
    let original = include_bytes!("fixtures/cli-function-constraints/FunctionConstraints.dll");
    let report: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/cli-function-constraints/report.json"
    ))
    .unwrap();
    let offset = |name: &str| report[name].as_u64().unwrap() as usize;
    for flags in [4, 8, 16, 32] {
        let mut bytes = original.to_vec();
        bytes[offset("Flags")] = flags;
        assert!(metadata_container::decode(&bytes).is_err());
    }
    for token in [0u32, 0x02000002, 0x2affffff] {
        let mut bytes = original.to_vec();
        bytes[offset("FirstToken")..offset("FirstToken") + 4].copy_from_slice(&token.to_le_bytes());
        assert!(metadata_container::decode(&bytes).is_err());
    }
    let mut duplicate = original.to_vec();
    duplicate.copy_within(
        offset("FirstToken")..offset("FirstToken") + 4,
        offset("SecondToken"),
    );
    assert!(metadata_container::decode(&duplicate).is_err());
    let mut unmarked = original.to_vec();
    unmarked[offset("Features") + 1] &= !0x10;
    assert!(metadata_container::decode(&unmarked).is_err());
}

#[test]
fn constructed_value_isinst_preserves_box_identity_and_type_arguments() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-constructed-isinst/ConstructedIsinst.dll").as_slice(),
            &["Main", "Null", "Mismatch"][..],
        ),
        (
            include_bytes!("fixtures/cli-constructed-isinst/RavenConstructedIsinst.dll").as_slice(),
            &[
                "Example.Main",
                "Example.Null",
                "Example.Mismatch",
                "Example.Owner",
            ][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.functions
                .iter()
                .flat_map(|f| &f.body)
                .any(|op| matches!(
                    op,
                    neoclr::metadata::Instruction::IsInstance(
                        neoclr::metadata::Type::Constructed { .. }
                    )
                ))
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn function_return_projections_specialize_and_execute() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-function-returns/FunctionReturns.dll").as_slice(),
            &["Main", "Owner"][..],
        ),
        (
            include_bytes!("fixtures/cli-function-returns/RavenFunctionReturns.dll").as_slice(),
            &["Main", "Owner", "Boolean"][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let echo = app.functions.iter().find(|f| f.name == "Echo").unwrap();
        assert!(matches!(
            echo.returns,
            neoclr::metadata::Type::FunctionReturn(_)
        ));
        assert_eq!(app.format, 6);
        let mut unconstrained = app.clone();
        unconstrained
            .functions
            .iter_mut()
            .find(|f| f.name == "Echo")
            .unwrap()
            .generic_constraints
            .clear();
        let error = match LoadedProgram::with_modules_and_object_root(
            &unconstrained,
            &seed,
            std::slice::from_ref(&core),
            &root,
        ) {
            Ok(program) => program.verify().unwrap_err(),
            Err(error) => error,
        };
        assert!(
            error.message.contains("function-constrained"),
            "{}",
            error.message
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn malformed_function_return_projections_reject() {
    let original = include_bytes!("fixtures/cli-function-returns/FunctionReturns.dll");
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-function-returns/report.json")).unwrap();
    let operand = report["Operand"].as_u64().unwrap() as usize;
    for (offset, value) in [(operand, 8), (operand + 1, 31), (operand, 0x13)] {
        let mut image = original.to_vec();
        image[offset] = value;
        assert!(metadata_container::decode(&image).is_err());
    }
    let mut unmarked = original.to_vec();
    unmarked[report["Features"].as_u64().unwrap() as usize + 1] &= !0x20;
    assert!(metadata_container::decode(&unmarked).is_err());
}

#[test]
fn method_nominal_bounds_preserve_constraints_and_execution() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-method-bounds/MethodBounds.dll").as_slice(),
            &["Class", "Interface"][..],
        ),
        (
            include_bytes!("fixtures/cli-method-bounds/RavenMethodBounds.dll").as_slice(),
            &["Example.Main", "Example.Interface", "Example.Value"][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        for suffix in ["ClassEcho", "InterfaceEcho"] {
            let method = app
                .functions
                .iter()
                .find(|f| f.name.ends_with(suffix))
                .unwrap();
            assert_eq!(method.generic_constraints.len(), 1);
            assert!(matches!(
                method.generic_constraints[0].kind,
                neoclr::metadata::ConstraintKind::TypeBound(_)
            ));
        }
        let mut invalid = app.clone();
        for function in &mut invalid.functions {
            for instruction in &mut function.body {
                if let neoclr::metadata::Instruction::Call(target) = instruction {
                    if target.name.ends_with("ClassEcho") || target.name.ends_with("InterfaceEcho")
                    {
                        target.generic_arguments = vec![neoclr::metadata::Type::Int32];
                        target.parameters = vec![neoclr::metadata::Type::Int32];
                    }
                }
            }
        }
        let error = match LoadedProgram::with_modules_and_object_root(
            &invalid,
            &seed,
            std::slice::from_ref(&core),
            &root,
        ) {
            Ok(program) => program.verify().unwrap_err(),
            Err(error) => error,
        };
        assert!(error.message.contains("constraint"), "{}", error.message);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn invalid_method_nominal_bound_rows_reject() {
    let original = include_bytes!("fixtures/cli-method-bounds/MethodBounds.dll");
    let report: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-method-bounds/report.json")).unwrap();
    let row = report["Row"].as_u64().unwrap() as usize;
    for (offset, value) in [(row, 0u16), (row, 0xffff), (row + 2, 4), (row + 2, 0xffff)] {
        let mut image = original.to_vec();
        image[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        assert!(metadata_container::decode(&image).is_err());
    }
}

#[test]
fn cli_array_casts_preserve_identity_and_shape() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-array-casts/ArrayCasts.dll").as_slice(),
            &[
                "Main",
                "MainNull",
                "MainMismatch",
                "References",
                "ReferencesNull",
                "ReferencesMismatch",
                "Jagged",
                "JaggedNull",
                "JaggedMismatch",
            ][..],
        ),
        (
            include_bytes!("fixtures/cli-array-casts/RavenArrayCasts.dll").as_slice(),
            &[
                "Example.Main",
                "Example.References",
                "Example.Jagged",
                "Example.Null",
                "Example.Mismatch",
            ][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let core = fixture::with_array_backing(core);
        assert!(
            app.functions
                .iter()
                .flat_map(|f| &f.body)
                .any(|op| matches!(
                    op,
                    neoclr::metadata::Instruction::IsInstance(neoclr::metadata::Type::ArrayRef(_))
                ))
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
        if names[0] == "Main" {
            for name in ["MainBadCast", "ReferencesBadCast", "JaggedBadCast"] {
                let entry = program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                    )
                    .unwrap();
                assert_eq!(
                    entry.invoke(vec![], Limits::default()).unwrap_err().code,
                    neoclr::FaultCode::InvalidCast
                );
            }
        }
    }
}

#[test]
fn cli_tuple_construction_preserves_order_and_nesting() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-tuple-construction/TupleConstruction.dll").as_slice(),
            &["Main", "Nested"][..],
        ),
        (
            include_bytes!("fixtures/cli-tuple-construction/RavenTupleConstruction.dll").as_slice(),
            &["Example.Main", "Example.Nested"][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.functions
                .iter()
                .flat_map(|f| &f.body)
                .any(|op| matches!(
                    op,
                    neoclr::metadata::Instruction::New(neoclr::metadata::Type::Tuple(_))
                ))
        );
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn cli_tuple_construction_rejects_invalid_constructor() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-tuple-construction/InvalidCall.dll"
        ))
        .is_err()
    );
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-tuple-construction/InvalidConstructor.dll"
        ))
        .is_err()
    );
}

#[test]
fn cli_generic_isinst_preserves_box_identity_and_specialization() {
    for (image, names) in [
        (
            include_bytes!("fixtures/cli-generic-isinst/GenericIsinst.dll").as_slice(),
            &["Main", "Null", "Mismatch"][..],
        ),
        (
            include_bytes!("fixtures/cli-generic-isinst/RavenGenericIsinst.dll").as_slice(),
            &[
                "Example.Main",
                "Example.Extraction",
                "Example.Reference",
                "Example.Null",
                "Example.Mismatch",
                "Example.OwnerValue",
                "Example.OwnerReference",
            ][..],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        assert!(
            app.functions
                .iter()
                .flat_map(|f| &f.body)
                .any(|op| matches!(
                    op,
                    neoclr::metadata::Instruction::IsInstance(
                        neoclr::metadata::Type::MethodTypeParameter(_)
                            | neoclr::metadata::Type::TypeParameter(_)
                    )
                ))
        );
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            &[core, fixture::nullable_annotation_scope()],
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn cli_generic_isinst_rejects_invalid_parameter_scope() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-generic-isinst/InvalidScope.dll"
        ))
        .is_err()
    );
}

#[test]
fn nominal_type_tokens_preserve_definition_identity() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nominal-tokens/NominalTokens.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let mut identities = Vec::new();
    for name in [
        "Unit",
        "Number",
        "Class",
        "Struct",
        "Imported",
        "Definition",
        "Constructed",
    ] {
        let value = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value;
        let Value::RuntimeTypeHandle(descriptor) = value else {
            panic!("expected type handle")
        };
        assert!(matches!(
            descriptor.identity,
            neoclr::TypeIdentity::Definition { .. }
        ));
        assert!(
            !identities.contains(&descriptor.identity),
            "distinct tokens collapsed: {name}"
        );
        if name == "Definition" {
            assert!(matches!(
                descriptor.generic_arguments[0].identity,
                neoclr::TypeIdentity::GenericParameter { .. }
            ));
        }
        identities.push(descriptor.identity);
    }
}

#[test]
fn nominal_type_tokens_reject_missing_and_module_rows() {
    for image in [
        include_bytes!("fixtures/cli-nominal-tokens/ModuleToken.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-tokens/MissingType.dll").as_slice(),
        include_bytes!("fixtures/cli-nominal-tokens/MissingReference.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn raven_nominal_type_tokens_execute_typeof() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-nominal-tokens/RavenNominalTokens.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "ClassToken", "StructToken", "ConstructedToken"] {
        let function = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("Example.{name}()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn projected_boxing_preserves_specialized_value_and_reference_semantics() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-projected-boxing/ProjectedBoxing.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-projected-boxing/RavenProjectedBoxing.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program = LoadedProgram::with_modules_and_object_root(
            &app,
            &seed,
            std::slice::from_ref(&core),
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        for name in ["Main", "Owner", "Reference", "Null", "Mismatch"] {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{prefix}{name}()")).unwrap(),
                )
                .unwrap();
            let result = function.invoke(vec![], Limits::default());
            if name == "Mismatch" {
                assert_eq!(result.unwrap_err().code, neoclr::FaultCode::InvalidCast);
            } else {
                assert_eq!(result.unwrap().value, Value::Int32(42), "{prefix}{name}");
            }
        }
        let mut invalid = app.clone();
        invalid
            .functions
            .iter_mut()
            .find(|f| f.name.ends_with("Roundtrip"))
            .unwrap()
            .generic_constraints
            .clear();
        let error =
            match LoadedProgram::with_modules_and_object_root(&invalid, &seed, &[core], &root) {
                Ok(program) => program.verify().unwrap_err(),
                Err(error) => error,
            };
        assert!(error.message.contains("function-constrained"), "{error}");
    }
}

#[test]
fn generic_explicit_interfaces_preserve_constructed_slots() {
    for (image, prefix, names) in [
        (
            include_bytes!("fixtures/cli-generic-explicit/GenericExplicit.dll").as_slice(),
            "",
            ["Main", "Distinct", "SharedMain"],
        ),
        (
            include_bytes!("fixtures/cli-generic-explicit/RavenGenericExplicit.dll").as_slice(),
            "Example.",
            ["Main", "Distinct", "Boolean"],
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{prefix}{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{prefix}{name}"
            );
        }
    }
    for image in [
        include_bytes!("fixtures/cli-generic-explicit/Duplicate.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-explicit/WrongOwner.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-explicit/WrongConstruction.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn local_enum_foundation_is_reference_but_concrete_enum_is_value() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-enum-foundation/InvalidFoundation.dll"
        ))
        .is_err()
    );
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-enum-foundation/EnumFoundation.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-enum-foundation/RavenEnumFoundation.dll").as_slice(),
            "Example",
        ),
    ] {
        let (app, seed, root) = fixture::owned_root_context(image);
        let foundation = app.types.iter().find(|t| t.name == "System.Enum").unwrap();
        let choice = app
            .types
            .iter()
            .find(|t| t.name == "Example.Choice")
            .unwrap();
        assert!(
            foundation.is_reference_type
                && foundation.is_abstract
                && foundation.enum_info.is_none()
        );
        assert!(!choice.is_reference_type && choice.enum_info.is_some());
        let host = fixture::owned_root_consumer(&app, namespace);
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[app], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn method_scoped_constructed_owner_executes() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-method-scoped-owner/MethodScopedOwner.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-method-scoped-owner/RavenMethodScopedOwner.dll")
                .as_slice(),
            "Example.",
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(
                &neoclr::assembler::parse_function_ref(&format!("{prefix}Main()")).unwrap(),
            )
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let (_, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-method-scoped-owner/MethodScopedOwner.dll"
    ));
    for image in [
        include_bytes!("fixtures/cli-method-scoped-owner/WrongScope.dll").as_slice(),
        include_bytes!("fixtures/cli-method-scoped-owner/WrongCallableScope.dll").as_slice(),
    ] {
        if let Ok(invalid) = metadata_container::decode(image) {
            if let Ok(program) = LoadedProgram::with_modules_and_object_root(
                &invalid,
                &seed,
                std::slice::from_ref(&core),
                &root,
            ) {
                assert!(program.verify().is_err(), "out-of-scope MVAR accepted");
            }
        }
    }
}

#[test]
fn source_owned_object_boxing_preserves_root_identity() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-owned-boxes/OwnedBoxes.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-owned-boxes/RavenOwnedBoxes.dll").as_slice(),
            "Example",
        ),
    ] {
        let (app, seed, root) = fixture::owned_root_context(image);
        let host = fixture::owned_root_consumer(&app, namespace);
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[app], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn implicit_owned_core_bases_preserve_type_semantics() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-owned-bases/InvalidInitMarker.dll"
        ))
        .is_err()
    );
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-owned-bases/OwnedBases.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-owned-bases/RavenOwnedBases.dll").as_slice(),
            "Example",
        ),
    ] {
        let (app, seed, root) = fixture::owned_root_context(image);
        assert!(
            app.types
                .iter()
                .find(|t| t.name == "Example.Reference")
                .unwrap()
                .is_reference_type
        );
        assert!(
            !app.types
                .iter()
                .find(|t| t.name == "Example.Payload")
                .unwrap()
                .is_reference_type
        );
        assert!(
            app.types
                .iter()
                .find(|t| t.name == "Example.Choice")
                .unwrap()
                .enum_info
                .is_some()
        );
        let host = fixture::owned_root_consumer(&app, namespace);
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[app], &root).unwrap();
        program.verify().unwrap();
        let entry = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            entry.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn owned_string_casts_preserve_null_and_failure_semantics() {
    for (image, namespace) in [
        (
            include_bytes!("fixtures/cli-owned-strings/OwnedStrings.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-owned-strings/RavenOwnedStrings.dll").as_slice(),
            "Example",
        ),
    ] {
        let (app, seed, root) = fixture::owned_root_context(image);
        let cast = app
            .functions
            .iter()
            .find(|f| f.name.ends_with("Cast"))
            .unwrap();
        let annotations = &cast.origin.as_ref().unwrap().nullable_annotations;
        assert_eq!(annotations.len(), 2);
        assert!(annotations.iter().all(|a| a.flags == vec![2]));
        if namespace.is_empty() {
            assert!(annotations.iter().any(|a| a.position == 0 && a.uniform));
            assert!(annotations.iter().any(|a| a.position == -1 && !a.uniform));
        }
        for name in ["RootValue", "Null", "NoMatch", "Mismatch"] {
            let mut host = fixture::owned_root_consumer(&app, namespace);
            let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[0] else {
                panic!("missing fixture call")
            };
            call.name = if namespace.is_empty() {
                name.into()
            } else {
                format!("{namespace}.{name}")
            };
            let program = LoadedProgram::with_modules_and_object_root(
                &host,
                &seed,
                std::slice::from_ref(&app),
                &root,
            )
            .unwrap();
            program.verify().unwrap();
            let entry = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                .unwrap();
            let result = entry.invoke(vec![], Limits::default());
            if name == "Mismatch" {
                assert_eq!(result.unwrap_err().code, neoclr::FaultCode::InvalidCast);
            } else {
                assert_eq!(
                    result.unwrap().value,
                    Value::Int32(42),
                    "{namespace}.{name}"
                );
            }
        }
    }
}

#[test]
fn self_property_requires_interface_owner() {
    let error = metadata_container::decode(include_bytes!(
        "fixtures/cli-self-interfaces/InvalidPropertyOwner.dll"
    ))
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("Self property requires interface owner")
    );
}

#[test]
fn array_constructed_members_execute() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-array-members/ArrayMembers.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let entry = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        entry.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );

    let (app, seed, root) = fixture::owned_root_context(include_bytes!(
        "fixtures/cli-array-members/RavenArrayMembers.dll"
    ));
    let host = fixture::owned_root_consumer(&app, "System");
    let program = LoadedProgram::with_modules_and_object_root(&host, &seed, &[app], &root).unwrap();
    program.verify().unwrap();
    let entry = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        entry.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn array_backing_metadata_rejects_invalid_selection_and_storage() {
    for image in [
        include_bytes!("fixtures/cli-array-members/InvalidBackingToken.dll").as_slice(),
        include_bytes!("fixtures/cli-array-members/MissingBackingFeature.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-array-members/PublicBackingStorage.dll"
    ));
    assert!(LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).is_err());
}

#[path = "support/cli_pointer_equality.rs"]
mod pointer_equality_fixture;

#[test]
fn pointer_equality_and_branches_preserve_address_semantics() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-pointers/Pointers.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-pointers/RavenPointers.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (library, seed, core, root) = fixture::context(image);
        for name in ["Equal", "BranchEqual", "BranchNotEqual"] {
            let host = pointer_equality_fixture::caller(&library, prefix, name);
            let program = LoadedProgram::with_modules_and_object_root(
                &host,
                &seed,
                &[core.clone(), library.clone()],
                &root,
            )
            .unwrap();
            program.verify().unwrap();
            let main = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref("PointerHostMain()").unwrap(),
                )
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn imported_generic_class_and_struct_signatures_resolve() {
    let provider = include_bytes!("fixtures/cli-imported-generics/GenericProvider.dll").as_slice();
    for (consumer, entry) in [
        (
            include_bytes!("fixtures/cli-imported-generics/GenericForward.dll").as_slice(),
            "Main",
        ),
        (
            include_bytes!("fixtures/cli-imported-generics/RavenGenericForward.dll").as_slice(),
            "GenericConsumer.Main",
        ),
    ] {
        for images in [[consumer, provider], [provider, consumer]] {
            let modules = metadata_container::decode_modules(&images).unwrap();
            let app = modules
                .iter()
                .find(|m| m.name != "GenericProvider")
                .unwrap();
            let (_, seed, core, root) = fixture::context(provider);
            let mut dependencies = modules
                .iter()
                .filter(|m| m.name == "GenericProvider")
                .cloned()
                .collect::<Vec<_>>();
            dependencies.push(core);
            let program =
                LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root)
                    .unwrap();
            program.verify().unwrap();
            assert_eq!(
                program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap()
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                Value::Int32(42)
            );
        }
        assert!(metadata_container::decode_modules(&[consumer]).is_err());
    }
}

#[test]
fn malformed_imported_generic_signatures_are_rejected() {
    let provider = include_bytes!("fixtures/cli-imported-generics/GenericProvider.dll").as_slice();
    for bad in [
        include_bytes!("fixtures/cli-imported-generics/WrongArity.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-generics/WrongCategory.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[bad, provider]).is_err());
    }
}

#[test]
fn imported_constructed_methods_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-methods/ConstructedProvider.dll").as_slice();
    for (consumer, prefix) in [
        (
            include_bytes!("fixtures/cli-imported-methods/ConstructedConsumer.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-imported-methods/RavenConstructedConsumer.dll").as_slice(),
            "ImportedMethods.",
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for entry in ["Main", "InstanceMain"] {
            assert_eq!(
                program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{prefix}{entry}()"))
                            .unwrap()
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn imported_constructed_method_requires_matching_provider_member() {
    let provider =
        include_bytes!("fixtures/cli-imported-methods/ConstructedProvider.dll").as_slice();
    let mut consumer =
        include_bytes!("fixtures/cli-imported-methods/ConstructedConsumer.dll").to_vec();
    let name = consumer
        .windows(9)
        .position(|bytes| bytes == b"Identity\0")
        .unwrap();
    consumer[name..name + 8].copy_from_slice(b"Missingx");
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[&consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    assert!(LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).is_err());
}

#[test]
fn imported_nominal_field_storage_executes() {
    let provider = include_bytes!("fixtures/cli-imported-generics/GenericProvider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-storage/ImportedStorage.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn imported_field_members_execute() {
    let provider = include_bytes!("fixtures/cli-imported-fields/FieldProvider.dll").as_slice();
    for (consumer, entry) in [
        (
            include_bytes!("fixtures/cli-imported-fields/FieldConsumer.dll").as_slice(),
            "Main",
        ),
        (
            include_bytes!("fixtures/cli-imported-fields/RavenFieldConsumer.dll").as_slice(),
            "ImportedFields.Main",
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap()
                )
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_field_members_reject_changed_provider_contracts() {
    let consumer = include_bytes!("fixtures/cli-imported-fields/FieldConsumer.dll").as_slice();
    for (provider, expected) in [
        (
            include_bytes!("fixtures/cli-imported-fields/PrivateProvider.dll").as_slice(),
            "accessibility/signature mismatch",
        ),
        (
            include_bytes!("fixtures/cli-imported-fields/MismatchedProvider.dll").as_slice(),
            "accessibility/signature mismatch",
        ),
        (
            include_bytes!("fixtures/cli-imported-fields/ReadonlyProvider.dll").as_slice(),
            "readonly field",
        ),
        (
            include_bytes!("fixtures/cli-imported-fields/StaticProvider.dll").as_slice(),
            "field opcode/static flag mismatch",
        ),
    ] {
        let error = metadata_container::decode_modules(&[consumer, provider])
            .expect_err("invalid field contract admitted");
        assert!(error.to_string().contains(expected), "{error}");
    }
}

#[test]
fn imported_value_field_reads_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-value-fields/ValueFieldProvider.dll").as_slice();
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-imported-value-fields/ValueFieldConsumer.dll").as_slice(),
            &[
                "Main",
                "Addressed",
                "Generic",
                "ReadMethod",
                "Construct",
                "GenericConstructAndRead",
            ][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-value-fields/RavenValueFieldConsumer.dll")
                .as_slice(),
            &[
                "ImportedValueFields.Main",
                "ImportedValueFields.Generic",
                "ImportedValueFields.ReadMethod",
                "ImportedValueFields.Construct",
                "ImportedValueFields.GenericConstructAndRead",
            ][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for entry in entries {
            assert_eq!(
                program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap()
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn imported_nongeneric_constructors_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-constructors/ConstructorProvider.dll").as_slice();
    for (consumer, entry) in [
        (
            include_bytes!("fixtures/cli-imported-constructors/ConstructorConsumer.dll").as_slice(),
            "Main",
        ),
        (
            include_bytes!("fixtures/cli-imported-constructors/RavenConstructorConsumer.dll")
                .as_slice(),
            "ImportedConstructors.Main",
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap()
                )
                .unwrap()
                .invoke(vec![], Limits::default())
                .unwrap()
                .value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_nongeneric_constructors_require_instance_void_signature() {
    let provider =
        include_bytes!("fixtures/cli-imported-constructors/ConstructorProvider.dll").as_slice();
    for malformed in [
        include_bytes!("fixtures/cli-imported-constructors/StaticConstructor.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-constructors/ReturningConstructor.dll").as_slice(),
    ] {
        let error = metadata_container::decode_modules(&[malformed, provider])
            .expect_err("invalid constructor accepted");
        assert!(
            error
                .to_string()
                .contains("constructor must be instance and return void"),
            "{error}"
        );
    }
}

#[test]
fn raven_constructor_local_initialization_executes() {
    let bytes =
        include_bytes!("fixtures/cli-constructor-locals/RavenConstructorLocals.dll").as_slice();
    let (app, seed, core, root) = fixture::context(bytes);
    let constructor = app
        .functions
        .iter()
        .find(|f| f.name.ends_with("Holder..ctor"))
        .unwrap();
    assert!(matches!(
        constructor.body.first(),
        Some(neoclr::metadata::Instruction::LocalAddress(_))
    ));
    assert!(matches!(
        constructor.body.get(1),
        Some(neoclr::metadata::Instruction::InitializeObject(_))
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program
            .resolve_function(
                &neoclr::assembler::parse_function_ref("ConstructorLocals.Main()").unwrap()
            )
            .unwrap()
            .invoke(vec![], Limits::default())
            .unwrap()
            .value,
        Value::Int32(42)
    );
}

#[test]
fn imported_interface_dispatch_and_null_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-interfaces/InterfaceProvider.dll").as_slice();
    for (consumer, entry, check_null) in [
        (
            include_bytes!("fixtures/cli-imported-interfaces/InterfaceConsumer.dll").as_slice(),
            "Main",
            true,
        ),
        (
            include_bytes!("fixtures/cli-imported-interfaces/RavenInterfaceConsumer.dll")
                .as_slice(),
            "ImportedInterfaces.Main",
            false,
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        let invoke = |name: &str| {
            program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap()
                .invoke(vec![], Limits::default())
        };
        assert_eq!(invoke(entry).unwrap().value, Value::Int32(42));
        let generic_entry = if check_null {
            "GenericMain"
        } else {
            "ImportedInterfaces.Generic"
        };
        assert_eq!(invoke(generic_entry).unwrap().value, Value::Int32(42));
        if check_null {
            assert_eq!(invoke("ClassMain").unwrap().value, Value::Int32(42));
            assert_eq!(
                invoke("GenericNull").unwrap_err().code,
                neoclr::FaultCode::NullReference
            );
            assert_eq!(
                invoke("Null").unwrap_err().code,
                neoclr::FaultCode::NullReference
            );
        }
    }
}

#[test]
fn imported_interface_relationships_execute_and_validate_dependency_kind() {
    let provider =
        include_bytes!("fixtures/cli-imported-interface-edges/InterfaceEdgeProvider.dll")
            .as_slice();
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-imported-interface-edges/InterfaceEdgeConsumer.dll")
                .as_slice(),
            &[
                "DirectMain",
                "InheritedMain",
                "DirectTest",
                "InheritedTest",
                "GenericDirectMain",
                "GenericInheritedMain",
                "GenericDirectTest",
                "GenericInheritedTest",
            ][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-interface-edges/RavenInterfaceEdgeConsumer.dll")
                .as_slice(),
            &[
                "ImportedInterfaceEdges.Main",
                "ImportedInterfaceEdges.Inherited",
                "ImportedInterfaceEdges.Generic",
                "ImportedInterfaceEdges.GenericInherited",
            ][..],
        ),
    ] {
        // The interface-only provider has no core dependency; the class fixture does.
        let (_, seed, core, root) = fixture::context(include_bytes!(
            "fixtures/cli-imported-interface-edges/NotInterfaceProvider.dll"
        ));
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for entry in entries {
            assert_eq!(
                program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap()
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                Value::Int32(42)
            );
        }
        if entries[0] == "DirectMain" {
            for (entry, code) in [
                ("BadCast", neoclr::FaultCode::InvalidCast),
                ("GenericBadCast", neoclr::FaultCode::InvalidCast),
                ("GenericNullCast", neoclr::FaultCode::NullReference),
                ("GenericMissingTest", neoclr::FaultCode::NullReference),
                ("NullCast", neoclr::FaultCode::NullReference),
                ("MissingTest", neoclr::FaultCode::NullReference),
            ] {
                let fault = program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap(),
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap_err();
                assert_eq!(fault.code, code);
            }
        }
        let wrong =
            include_bytes!("fixtures/cli-imported-interface-edges/NotInterfaceProvider.dll")
                .as_slice();
        let fault = metadata_container::decode_modules(&[consumer, wrong]).unwrap_err();
        assert!(
            fault
                .to_string()
                .contains("imported base must resolve to an interface"),
            "{fault}"
        );
    }
}

#[test]
fn imported_nested_types_preserve_scopes_and_execute() {
    let provider = include_bytes!("fixtures/cli-imported-nested/NestedProvider.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-imported-nested/NestedConsumer.dll").as_slice(),
            &[
                "Main",
                "MainGenericOuter",
                "Plain",
                "PlainGenericOuter",
                "Field",
                "FieldGenericOuter",
            ][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-nested/RavenNestedConsumer.dll").as_slice(),
            &[
                "ImportedNested.Main",
                "ImportedNested.Plain",
                "ImportedNested.Field",
            ][..],
        ),
    ] {
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core.clone());
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for entry in entries {
            assert_eq!(
                program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{entry}()")).unwrap()
                    )
                    .unwrap()
                    .invoke(vec![], Limits::default())
                    .unwrap()
                    .value,
                Value::Int32(42)
            );
        }
    }
    for invalid in [
        include_bytes!("fixtures/cli-imported-nested/CyclicScope.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-nested/MissingScope.dll").as_slice(),
    ] {
        let fault = metadata_container::decode_modules(&[invalid, provider]).unwrap_err();
        assert!(fault.to_string().contains("TypeRef scope"), "{fault}");
    }
}

#[test]
fn imported_runtime_type_handles_execute() {
    let provider = include_bytes!("fixtures/cli-type-handle/TypeHandleBinding.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-type-handle/ImportedTypeHandles.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let wrong =
        include_bytes!("fixtures/cli-type-handle/ImportedHandleWrongCategory.dll").as_slice();
    assert!(metadata_container::decode_modules(&[wrong, provider]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let function = program
        .resolve_function(&neoclr::assembler::parse_function_ref("ImportedMain()").unwrap())
        .unwrap();
    assert_eq!(
        function.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn ordinary_parameter_attributes_preserve_imported_enums() {
    let provider =
        include_bytes!("fixtures/cli-parameter-attributes/ParameterAttributeProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("fixtures/cli-parameter-attributes/ParameterAttributeConsumer.dll")
            .as_slice();
    let wrong = include_bytes!("fixtures/cli-parameter-attributes/NonEnumProvider.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer, wrong]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let annotated = app
        .functions
        .iter()
        .find(|f| f.name == "Annotated")
        .unwrap();
    let attribute = &annotated.custom_attributes[0];
    assert_eq!(
        attribute.target_token,
        Some(annotated.origin.as_ref().unwrap().parameter_tokens[0])
    );
    assert_eq!(
        attribute.arguments,
        vec![neoclr::metadata::AttributeArgument::Int32(42)]
    );
    assert!(
        matches!(&attribute.constructor.parameters[0], neoclr::metadata::Type::Scoped { name, .. } if name == "Example.Choice")
    );
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn generic_virtual_methodspec_preserves_dispatch() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-generic-virtual/StaticCallvirt.dll"
        ))
        .is_err()
    );
    let image = include_bytes!("fixtures/cli-generic-virtual/GenericVirtual.dll");
    let (app, seed, core, root) = fixture::context(image);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Direct"] {
        let function = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            function.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let function = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Null()").unwrap())
        .unwrap();
    assert_eq!(
        function.invoke(vec![], Limits::default()).unwrap_err().code,
        neoclr::FaultCode::NullReference
    );
}

#[test]
fn imported_generic_global_calls_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-generic-calls/GenericCallProvider.dll").as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-imported-generic-calls/MissingMethodSpec.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-generic-calls/WrongArity.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-imported-generic-calls/GenericCallConsumer.dll")
                .as_slice(),
            &["Main", "Direct"][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-generic-calls/RavenGenericCalls.dll").as_slice(),
            &["ImportedGenericCalls.Main"][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
        if let Some(index) = app.functions.iter().position(|f| f.name == "Direct") {
            let mut mismatched = app.clone();
            let target = mismatched.functions[index]
                .body
                .iter_mut()
                .find_map(|op| match op {
                    neoclr::metadata::Instruction::Call(target) if target.import.is_some() => {
                        Some(target)
                    }
                    _ => None,
                })
                .unwrap();
            target.import.as_mut().unwrap().returns = neoclr::metadata::Type::Boolean;
            if let Ok(program) =
                LoadedProgram::with_modules_and_object_root(&mismatched, &seed, &modules, &root)
            {
                assert!(program.verify().is_err());
            }
        }
    }
}

#[test]
fn imported_generic_interface_calls_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-generic-interface/GenericInterfaceProvider.dll")
            .as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-imported-generic-interface/MissingMethodSpec.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-generic-interface/WrongArity.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-imported-generic-interface/GenericInterfaceConsumer.dll")
                .as_slice(),
            &["Main", "Direct"][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-generic-interface/RavenGenericInterface.dll")
                .as_slice(),
            &["ImportedGenericInterface.Main"][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
        if entries.contains(&"Direct") {
            let function = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Null()").unwrap())
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap_err().code,
                neoclr::FaultCode::NullReference
            );
        }
        if let Some(index) = app.functions.iter().position(|f| f.name == "Direct") {
            let mut mismatched = app.clone();
            let target = mismatched.functions[index]
                .body
                .iter_mut()
                .find_map(|op| match op {
                    neoclr::metadata::Instruction::CallVirtual(target)
                        if target.import.is_some() =>
                    {
                        Some(target)
                    }
                    _ => None,
                })
                .unwrap();
            target.import.as_mut().unwrap().returns = neoclr::metadata::Type::Boolean;
            if let Ok(program) =
                LoadedProgram::with_modules_and_object_root(&mismatched, &seed, &modules, &root)
            {
                assert!(program.verify().is_err());
            }
        }
    }
}

#[test]
fn imported_generic_class_calls_execute() {
    let provider =
        include_bytes!("fixtures/cli-imported-generic-class/GenericClassProvider.dll").as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-imported-generic-class/MissingMethodSpec.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-generic-class/WrongArity.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-imported-generic-class/GenericClassConsumer.dll")
                .as_slice(),
            &["Main", "Direct", "Static", "DirectCall", "Final"][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-generic-class/RavenGenericClass.dll").as_slice(),
            &["ImportedGenericClass.Main"][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
        if entries.contains(&"Direct") {
            let function = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Null()").unwrap())
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap_err().code,
                neoclr::FaultCode::NullReference
            );
        }
        if let Some(index) = app.functions.iter().position(|f| f.name == "Direct") {
            let mut mismatched = app.clone();
            let target = mismatched.functions[index]
                .body
                .iter_mut()
                .find_map(|op| match op {
                    neoclr::metadata::Instruction::CallVirtual(target)
                        if target.import.is_some() =>
                    {
                        Some(target)
                    }
                    _ => None,
                })
                .unwrap();
            target.import.as_mut().unwrap().returns = neoclr::metadata::Type::Boolean;
            if let Ok(program) =
                LoadedProgram::with_modules_and_object_root(&mismatched, &seed, &modules, &root)
            {
                assert!(program.verify().is_err());
            }
        }
    }
}

#[test]
fn constructed_generic_method_scopes_execute() {
    let provider =
        include_bytes!("fixtures/cli-constructed-generic-methods/ConstructedMethodProvider.dll")
            .as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-constructed-generic-methods/MissingMethodSpec.dll").as_slice(),
        include_bytes!("fixtures/cli-constructed-generic-methods/WrongArity.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    for (consumer, entries) in [
        (
            include_bytes!(
                "fixtures/cli-constructed-generic-methods/ConstructedMethodConsumer.dll"
            )
            .as_slice(),
            &["Pick", "Choose", "Echo", "Local"][..],
        ),
        (
            include_bytes!("fixtures/cli-constructed-generic-methods/RavenConstructedMethods.dll")
                .as_slice(),
            &["ConstructedGenericMethods.Main"][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn constructed_generic_interface_dispatch_execute() {
    let provider = include_bytes!(
        "fixtures/cli-constructed-generic-interfaces/ConstructedInterfaceProvider.dll"
    )
    .as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-constructed-generic-interfaces/MissingMethodSpec.dll")
            .as_slice(),
        include_bytes!("fixtures/cli-constructed-generic-interfaces/WrongArity.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    for (consumer, entries) in [
        (
            include_bytes!(
                "fixtures/cli-constructed-generic-interfaces/ConstructedInterfaceConsumer.dll"
            )
            .as_slice(),
            &["Pick", "Choose", "Local"][..],
        ),
        (
            include_bytes!(
                "fixtures/cli-constructed-generic-interfaces/RavenConstructedInterfaces.dll"
            )
            .as_slice(),
            &["ConstructedGenericInterfaces.Main"][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        if entries.contains(&"Local") {
            let function = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Null()").unwrap())
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap_err().code,
                neoclr::FaultCode::NullReference
            );
        }
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn imported_generic_value_receivers_execute() {
    let provider =
        include_bytes!("fixtures/cli-generic-value-receivers/GenericValueProvider.dll").as_slice();
    let invalid =
        include_bytes!("fixtures/cli-generic-value-receivers/ValueInsteadOfAddress.dll").as_slice();
    assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    for (consumer, entries) in [
        (
            include_bytes!("fixtures/cli-generic-value-receivers/GenericValueConsumer.dll")
                .as_slice(),
            &["Main", "Generic"][..],
        ),
        (
            include_bytes!("fixtures/cli-generic-value-receivers/RavenGenericValues.dll")
                .as_slice(),
            &["GenericValueReceivers.Main"][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn imported_constructed_type_tokens_preserve_identity() {
    let provider =
        include_bytes!("fixtures/cli-imported-constructed-tokens/ConstructedTokenProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("fixtures/cli-imported-constructed-tokens/ConstructedTokenConsumer.dll")
            .as_slice();
    let bad =
        include_bytes!("fixtures/cli-imported-constructed-tokens/MissingTypeSpec.dll").as_slice();
    assert!(metadata_container::decode_modules(&[bad, provider]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let mut identities = Vec::new();
    for name in ["BoxInt", "BoxDouble", "CellInt", "Closed"] {
        let function = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        let Value::RuntimeTypeHandle(descriptor) =
            function.invoke(vec![], Limits::default()).unwrap().value
        else {
            panic!("expected type handle");
        };
        let neoclr::TypeIdentity::Definition {
            definition,
            arguments,
        } = &descriptor.identity
        else {
            panic!("expected nominal identity");
        };
        assert_eq!(definition.module, "ConstructedTokenProvider");
        assert_eq!(arguments.len(), 1);
        if name == "Closed" {
            assert_eq!(descriptor.identity, identities[0]);
        } else {
            assert!(!identities.contains(&descriptor.identity));
        }
        identities.push(descriptor.identity.clone());
    }
}

#[test]
fn imported_constructed_value_isinst_preserves_box_identity() {
    let provider =
        include_bytes!("fixtures/cli-imported-constructed-isinst/ConstructedIsinstProvider.dll")
            .as_slice();
    let bad =
        include_bytes!("fixtures/cli-imported-constructed-isinst/MissingTypeSpec.dll").as_slice();
    assert!(metadata_container::decode_modules(&[bad, provider]).is_err());
    for (consumer, entries) in [
        (
            include_bytes!(
                "fixtures/cli-imported-constructed-isinst/ImportedConstructedIsinst.dll"
            )
            .as_slice(),
            &["Main", "Null", "Mismatch"][..],
        ),
        (
            include_bytes!("fixtures/cli-imported-constructed-isinst/RavenImportedIsinst.dll")
                .as_slice(),
            &[
                "ImportedConstructedIsinst.Main",
                "ImportedConstructedIsinst.Null",
                "ImportedConstructedIsinst.Mismatch",
            ][..],
        ),
    ] {
        let (_, seed, core, root) = fixture::context(provider);
        let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let app = modules.remove(0);
        modules.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
        program.verify().unwrap();
        for name in entries {
            let function = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                function.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn ordinary_return_attributes_preserve_imported_enums() {
    let provider =
        include_bytes!("fixtures/cli-return-attributes/ReturnAttributeProvider.dll").as_slice();
    let consumer =
        include_bytes!("fixtures/cli-return-attributes/ReturnAttributeConsumer.dll").as_slice();
    let wrong = include_bytes!("fixtures/cli-return-attributes/NonEnumProvider.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer, wrong]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let annotated = app
        .functions
        .iter()
        .find(|f| f.name == "Annotated")
        .unwrap();
    let origin = annotated.origin.as_ref().unwrap();
    assert_eq!(annotated.custom_attributes.len(), 2);
    for (token, value) in [
        (origin.return_token.unwrap(), 7),
        (origin.parameter_tokens[0], 42),
    ] {
        let attribute = annotated
            .custom_attributes
            .iter()
            .find(|a| a.target_token == Some(token))
            .unwrap();
        assert_eq!(
            attribute.arguments,
            vec![neoclr::metadata::AttributeArgument::Int32(value)]
        );
        assert!(
            matches!(&attribute.constructor.parameters[0], neoclr::metadata::Type::Scoped { name, .. } if name == "Example.Choice")
        );
    }
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn ordinary_field_attributes_preserve_imported_enums() {
    let provider =
        include_bytes!("fixtures/cli-field-attributes/FieldAttributeProvider.dll").as_slice();
    let consumer =
        include_bytes!("fixtures/cli-field-attributes/FieldAttributeConsumer.dll").as_slice();
    let wrong = include_bytes!("fixtures/cli-field-attributes/NonEnumProvider.dll").as_slice();
    assert!(
        metadata_container::decode_modules(&[
            include_bytes!("fixtures/cli-field-attributes/NilFieldParent.dll").as_slice(),
            provider
        ])
        .is_err()
    );
    assert!(metadata_container::decode_modules(&[consumer, wrong]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let holder = app
        .types
        .iter()
        .find(|t| t.name == "Example.Holder")
        .unwrap();
    assert_eq!(holder.custom_attributes.len(), 2);
    for (token, value) in [(0x04000001, 7), (0x04000002, 42)] {
        let attribute = holder
            .custom_attributes
            .iter()
            .find(|a| a.target_token == Some(token))
            .unwrap();
        assert_eq!(
            attribute.arguments,
            vec![neoclr::metadata::AttributeArgument::Int32(value)]
        );
        assert!(
            matches!(&attribute.constructor.parameters[0], neoclr::metadata::Type::Scoped { name, .. } if name == "Example.Choice")
        );
    }
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn ordinary_property_attributes_preserve_imported_enums() {
    let provider =
        include_bytes!("fixtures/cli-property-attributes/PropertyAttributeProvider.dll").as_slice();
    let consumer =
        include_bytes!("fixtures/cli-property-attributes/PropertyAttributeConsumer.dll").as_slice();
    let wrong = include_bytes!("fixtures/cli-property-attributes/NonEnumProvider.dll").as_slice();
    assert!(
        metadata_container::decode_modules(&[
            include_bytes!("fixtures/cli-property-attributes/NilPropertyParent.dll").as_slice(),
            provider
        ])
        .is_err()
    );
    assert!(metadata_container::decode_modules(&[consumer, wrong]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let holder = app
        .types
        .iter()
        .find(|t| t.name == "Example.Holder")
        .unwrap();
    assert_eq!(holder.custom_attributes.len(), 2);
    for (token, value) in [(0x17000001, 7), (0x17000002, 42)] {
        let attribute = holder
            .custom_attributes
            .iter()
            .find(|a| a.target_token == Some(token))
            .unwrap();
        assert_eq!(
            attribute.arguments,
            vec![neoclr::metadata::AttributeArgument::Int32(value)]
        );
        assert!(
            matches!(&attribute.constructor.parameters[0], neoclr::metadata::Type::Scoped { name, .. } if name == "Example.Choice")
        );
    }
    let getter = app
        .functions
        .iter()
        .find(|f| f.name.ends_with("get_Item"))
        .unwrap();
    assert_eq!(getter.custom_attributes.len(), 1);
    assert_eq!(getter.custom_attributes[0].target_token, None);
    assert_eq!(
        getter.custom_attributes[0].arguments,
        vec![neoclr::metadata::AttributeArgument::Int32(99)]
    );
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn generic_parameter_attributes_preserve_imported_enums() {
    let provider = include_bytes!(
        "fixtures/cli-generic-parameter-attributes/GenericParameterAttributeProvider.dll"
    )
    .as_slice();
    let consumer = include_bytes!(
        "fixtures/cli-generic-parameter-attributes/GenericParameterAttributeConsumer.dll"
    )
    .as_slice();
    let wrong =
        include_bytes!("fixtures/cli-generic-parameter-attributes/NonEnumProvider.dll").as_slice();
    assert!(
        metadata_container::decode_modules(&[
            include_bytes!(
                "fixtures/cli-generic-parameter-attributes/NilGenericParameterParent.dll"
            )
            .as_slice(),
            provider
        ])
        .is_err()
    );
    assert!(metadata_container::decode_modules(&[consumer, wrong]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let holder = app
        .types
        .iter()
        .find(|t| t.name.starts_with("Example.Holder"))
        .unwrap();
    let echo = app.functions.iter().find(|f| f.name == "Echo").unwrap();
    for (origin, attributes, value) in [
        (
            holder.origin.as_ref().unwrap(),
            &holder.custom_attributes,
            7,
        ),
        (echo.origin.as_ref().unwrap(), &echo.custom_attributes, 42),
    ] {
        assert_eq!(attributes.len(), 1);
        assert_eq!(
            attributes[0].target_token,
            Some(origin.generic_parameter_tokens[0])
        );
        assert_eq!(
            attributes[0].arguments,
            vec![neoclr::metadata::AttributeArgument::Int32(value)]
        );
        assert!(
            matches!(&attributes[0].constructor.parameters[0], neoclr::metadata::Type::Scoped { name, .. } if name == "Example.Choice")
        );
    }
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn type_valued_attributes_preserve_nominal_shapes() {
    let provider = include_bytes!("fixtures/cli-type-values/TypeValueProvider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-type-values/TypeValueConsumer.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    for invalid in [
        include_bytes!("fixtures/cli-type-values/MissingType.dll").as_slice(),
        include_bytes!("fixtures/cli-type-values/WrongScope.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    for name in ["Local", "Nested", "Vector", "Constructed", "ImportedNested"] {
        let method = app.functions.iter().find(|m| m.name == name).unwrap();
        let neoclr::metadata::AttributeArgument::Type(ty) =
            &method.custom_attributes[0].arguments[0]
        else {
            panic!("type constant lost")
        };
        match name {
            "Local" => assert_eq!(ty, &neoclr::metadata::Type::Named("Example.Local".into())),
            "Nested" => assert!(
                matches!(ty, neoclr::metadata::Type::Named(name) if name.contains("Nested"))
            ),
            "Vector" => assert_eq!(
                ty,
                &neoclr::metadata::Type::ArrayRef(Box::new(neoclr::metadata::Type::Named(
                    "Example.Local".into()
                )))
            ),
            "Constructed" => assert!(
                matches!(ty, neoclr::metadata::Type::Scoped { module, arguments, .. } if module == "TypeValueProvider" && arguments == &[neoclr::metadata::Type::Named("Example.Local".into())])
            ),
            _ => assert!(
                matches!(ty, neoclr::metadata::Type::Scoped { module, name, .. } if module == "TypeValueProvider" && name.contains("Nested"))
            ),
        }
    }
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_reference_upcasts_follow_transitive_ancestry() {
    let provider = include_bytes!("fixtures/cli-reference-upcasts/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-reference-upcasts/Consumer.dll").as_slice();
    let invalid = include_bytes!("fixtures/cli-reference-upcasts/InvalidDowncast.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    let error = metadata_container::decode_modules(&[invalid, provider]).unwrap_err();
    assert!(
        error.to_string().contains("evaluation stack type mismatch"),
        "{error}"
    );
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn structural_attribute_constants_preserve_typespec_shapes() {
    let image = include_bytes!("fixtures/cli-structural-attributes/Consumer.dll").as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-structural-attributes/MissingFeature.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-attributes/InvalidToken.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-attributes/NonStructural.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-attributes/OpenType.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid]).is_err());
    }
    let (app, seed, core, root) = fixture::context(image);
    for name in ["Tuple", "Vector", "Union", "Intersection", "Function"] {
        let attribute = &app
            .functions
            .iter()
            .find(|f| f.name == name)
            .unwrap()
            .custom_attributes[0];
        let neoclr::metadata::AttributeArgument::Type(ty) = &attribute.arguments[0] else {
            panic!("type constant lost")
        };
        use neoclr::metadata::Type;
        assert!(match name {
            "Tuple" => matches!(ty, Type::Tuple(parts) if parts.len() == 2),
            "Vector" =>
                matches!(ty, Type::ArrayRef(element) if matches!(element.as_ref(), Type::Tuple(_))),
            "Union" => matches!(ty, Type::Union(parts) if parts.len() == 2),
            "Intersection" => matches!(ty, Type::Intersection(parts) if parts.len() == 2),
            _ =>
                matches!(ty, Type::Function(shape) if matches!(&shape.parameters[0], Type::Tuple(_))),
        });
    }
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn dependent_method_signatures_preserve_public_shape_and_boxed_body() {
    for image in [
        include_bytes!("fixtures/cli-dependent-signatures/InvalidMethod.dll").as_slice(),
        include_bytes!("fixtures/cli-dependent-signatures/InvalidType.dll").as_slice(),
        include_bytes!("fixtures/cli-dependent-signatures/InvalidMode.dll").as_slice(),
        include_bytes!("fixtures/cli-dependent-signatures/WrongAbi.dll").as_slice(),
        include_bytes!("fixtures/cli-dependent-signatures/WrongCall.dll").as_slice(),
        include_bytes!("fixtures/cli-dependent-signatures/MissingFeature.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
    for image in [
        include_bytes!("fixtures/cli-dependent-signatures/Abstract.dll").as_slice(),
        include_bytes!("fixtures/cli-dependent-signatures/Consumer.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let method = app
            .functions
            .iter()
            .find(|f| f.name.ends_with(".Invoke"))
            .unwrap();
        assert_eq!(
            method.function_type,
            Some(neoclr::metadata::Type::TypeParameter(0))
        );
        assert_eq!(method.boxed_arguments.is_some(), !method.is_abstract);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        if !method.is_abstract {
            let main = program
                .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
                .unwrap();
            assert_eq!(
                main.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42)
            );
        }
    }
}

#[test]
fn imported_unit_binding_preserves_values_and_requires_scoped_provider() {
    let provider = include_bytes!("fixtures/cli-unit-binding/UnitBinding.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-unit-binding/ImportedUnit.dll").as_slice();
    let bad = include_bytes!("fixtures/cli-unit-binding/ImportedUnitWrongCategory.dll").as_slice();
    assert!(metadata_container::decode(consumer).is_err());
    assert!(metadata_container::decode_modules(&[bad, provider]).is_err());
    let mut wrong_scope = consumer.to_vec();
    let offset = wrong_scope
        .windows(12)
        .position(|b| b == b"UnitBinding\0")
        .unwrap();
    wrong_scope[offset..offset + 11].copy_from_slice(b"UnitMissing");
    assert!(metadata_container::decode_modules(&[&wrong_scope, provider]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let echo = app
        .functions
        .iter()
        .find(|f| f.name == "ImportedEcho")
        .unwrap();
    assert_eq!(echo.returns, neoclr::metadata::Type::Void);
    assert!(!echo.no_result);
    modules.push(core);
    let serialized = serde_json::to_vec(&app).unwrap();
    let app: neoclr::metadata::Module = serde_json::from_slice(&serialized).unwrap();
    let mut wrong_result = app.clone();
    let import = wrong_result
        .functions
        .iter_mut()
        .flat_map(|f| &mut f.body)
        .find_map(|instruction| {
            if let neoclr::metadata::Instruction::Call(target) = instruction {
                target
                    .import
                    .as_mut()
                    .filter(|import| import.module == "UnitBinding")
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(import.returns, neoclr::metadata::Type::Void);
    assert_eq!(import.no_result, Some(false));
    import.no_result = Some(true);
    assert!(
        LoadedProgram::with_modules_and_object_root(&wrong_result, &seed, &modules, &root).is_err()
    );
    let mut legacy = app.clone();
    let legacy_import = legacy
        .functions
        .iter_mut()
        .flat_map(|f| &mut f.body)
        .find_map(|instruction| {
            if let neoclr::metadata::Instruction::Call(target) = instruction {
                if target.name == "NoResult" {
                    return target.import.as_mut();
                }
            }
            None
        })
        .unwrap();
    assert_eq!(legacy_import.no_result, Some(true));
    legacy_import.no_result = None;
    LoadedProgram::with_modules_and_object_root(&legacy, &seed, &modules, &root)
        .unwrap()
        .verify()
        .unwrap();
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("ImportedMain()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn internal_owners_keep_assembly_identity_and_source_names() {
    let provider = include_bytes!("fixtures/cli-internal-owners/InternalProvider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-internal-owners/InternalConsumer.dll").as_slice();
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-internal-owners/InvalidDuplicate.dll"
        ))
        .is_err()
    );
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let local = &app.types[0];
    let external = &modules[0].types[0];
    assert_ne!(local.name, external.name);
    assert_ne!(
        local.origin.as_ref().unwrap().assembly,
        external.origin.as_ref().unwrap().assembly
    );
    for ty in [local, external] {
        assert_eq!(ty.origin.as_ref().unwrap().name, "Example.Helper");
        assert_eq!(
            ty.origin.as_ref().unwrap().full_name.as_deref(),
            Some("Example.Helper")
        );
    }
    let nested = app
        .types
        .iter()
        .find(|ty| ty.origin.as_ref().unwrap().name == "Example.Helper.Nested")
        .unwrap();
    assert!(nested.declaring_type.is_some());
    let nested_type = neoclr::metadata::Type::Named(nested.name.clone());
    let local_type = neoclr::metadata::Type::Named(local.name.clone());
    let external_type = neoclr::metadata::Type::Named(external.name.clone());
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    assert_ne!(
        program.resolve_type_identity(&local_type).unwrap(),
        program.resolve_type_identity(&external_type).unwrap()
    );
    assert_eq!(
        program.describe_type(&local_type).unwrap().name,
        "Example.Helper"
    );
    assert_eq!(
        program.describe_type(&external_type).unwrap().name,
        "Example.Helper"
    );
    assert_eq!(
        program.describe_type(&nested_type).unwrap().name,
        "Example.Helper.Nested"
    );
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn unit_boxes_preserve_value_and_exact_type_checks() {
    let image = include_bytes!("fixtures/cli-unit-boxes/UnitBoxes.dll");
    let (app, seed, core, root) = fixture::context(image);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Identity"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for (name, code) in [
        ("Mismatch", neoclr::FaultCode::InvalidCast),
        ("Null", neoclr::FaultCode::NullReference),
    ] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            code
        );
    }
}

#[test]
fn dependent_arities_preserve_source_transport_metadata() {
    let image = include_bytes!("fixtures/cli-dependent-arities/Arities.dll");
    let (app, seed, core, root) = fixture::context(image);
    let template = app
        .functions
        .iter()
        .find(|f| f.name.ends_with(".Invoke"))
        .unwrap();
    assert_eq!(template.parameters.len(), 1);
    assert_eq!(template.origin.as_ref().unwrap().parameter_tokens, vec![0]);
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    for name in ["Arity0", "Arity2"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_init_setters_preserve_required_modifiers() {
    let provider = include_bytes!("fixtures/cli-imported-init/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-init/Consumer.dll").as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-imported-init/OptionalPlain.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/OptionalGeneric.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/WrongMarkerPlain.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/WrongMarkerGeneric.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/NonVoidPlain.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/NonVoidGeneric.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/StaticPlain.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-init/StaticGeneric.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    let ordinary = include_bytes!("fixtures/cli-imported-init/OrdinaryProvider.dll").as_slice();
    let missing = include_bytes!("fixtures/cli-imported-init/MissingModifier.dll").as_slice();
    for images in [
        vec![consumer, ordinary],
        vec![missing, provider],
        vec![provider, missing],
    ] {
        let error = metadata_container::decode_modules(&images).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("imported init modifier mismatch"),
            "{error}"
        );
    }
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    assert!(modules[0].types.iter().all(|t| t.properties[0].init_only));
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    for name in ["PlainMain", "GenericMain"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn symbol_authored_init_setters_preserve_required_modifiers() {
    let provider = include_bytes!("fixtures/cli-symbol-init/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-symbol-init/SymbolConsumer.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    for name in ["PlainMain", "GenericMain"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_enums_preserve_nominal_storage_and_cli_i4_stack() {
    let provider = include_bytes!("fixtures/cli-imported-enums/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-enums/Consumer.dll").as_slice();
    let wrong = include_bytes!("fixtures/cli-imported-enums/WrongCategory.dll").as_slice();
    let decoy = include_bytes!("fixtures/cli-imported-enums/Decoy.dll").as_slice();
    for inputs in [vec![consumer, wrong], vec![consumer, wrong, decoy]] {
        let error = metadata_container::decode_modules(&inputs).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("CLI evaluation stack type mismatch"),
            "{error}"
        );
    }
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_enum_addresses_preserve_identity_and_copy_semantics() {
    let provider = include_bytes!("fixtures/cli-imported-enum-storage/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-enum-storage/Consumer.dll").as_slice();
    let wrong = include_bytes!("fixtures/cli-imported-enum-storage/WrongAddress.dll").as_slice();
    let error = metadata_container::decode_modules(&[wrong, provider]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("CLI evaluation stack type mismatch"),
        "{error}"
    );
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_enum_boxes_preserve_nominal_identity() {
    let provider = include_bytes!("fixtures/cli-imported-enum-boxes/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-enum-boxes/Consumer.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "TypeTests"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for (name, code) in [
        ("Mismatch", neoclr::FaultCode::InvalidCast),
        ("Null", neoclr::FaultCode::NullReference),
        ("OtherUnbox", neoclr::FaultCode::InvalidCast),
    ] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            code
        );
    }
}
#[test]
fn imported_enum_arrays_preserve_values_and_faults() {
    let provider = include_bytes!("fixtures/cli-imported-enum-arrays/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-enum-arrays/Consumer.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    {
        let name = "Main";
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for (name, code) in [
        ("Bounds", neoclr::FaultCode::IndexOutOfRange),
        ("Null", neoclr::FaultCode::NullReference),
    ] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            code
        );
    }
}
#[test]
fn array_addresses_preserve_typed_mutation_and_faults() {
    let provider = include_bytes!("fixtures/cli-array-addresses/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-array-addresses/Consumer.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    for name in ["Main", "Scalar"] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for (name, code) in [
        ("Bounds", neoclr::FaultCode::IndexOutOfRange),
        ("Null", neoclr::FaultCode::NullReference),
    ] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            code
        );
    }
}
#[test]
fn compact_i4_array_operations_preserve_storage() {
    for image in [
        include_bytes!("fixtures/cli-compact-arrays/Int32.dll").as_slice(),
        include_bytes!("fixtures/cli-compact-arrays/UInt32.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let error = metadata_container::decode_modules(&[include_bytes!(
        "fixtures/cli-compact-arrays/WrongWidth.dll"
    )
    .as_slice()])
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("I4 array operation requires Int32 storage"),
        "{error}"
    );
    let provider = include_bytes!("fixtures/cli-compact-arrays/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-compact-arrays/Consumer.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    {
        let name = "Main";
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for (name, code) in [
        ("Bounds", neoclr::FaultCode::IndexOutOfRange),
        ("Null", neoclr::FaultCode::NullReference),
    ] {
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            code
        );
    }
}

#[test]
fn compact_wide_array_operations_preserve_storage() {
    for image in [
        include_bytes!("fixtures/cli-wide-compact-arrays/Int64.dll").as_slice(),
        include_bytes!("fixtures/cli-wide-compact-arrays/UInt64.dll").as_slice(),
        include_bytes!("fixtures/cli-wide-compact-arrays/Single.dll").as_slice(),
        include_bytes!("fixtures/cli-wide-compact-arrays/Double.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (name, code) in [
            ("Bounds", neoclr::FaultCode::IndexOutOfRange),
            ("Null", neoclr::FaultCode::NullReference),
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap_err().code,
                code
            );
        }
    }
}
#[test]
fn compact_narrow_array_operations_preserve_storage() {
    for image in [
        include_bytes!("fixtures/cli-narrow-compact-arrays/SByteUnsigned.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/SByteSigned.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/ByteUnsigned.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/ByteSigned.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/Int16Unsigned.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/Int16Signed.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/UInt16Unsigned.dll").as_slice(),
        include_bytes!("fixtures/cli-narrow-compact-arrays/UInt16Signed.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (name, code) in [
            ("Bounds", neoclr::FaultCode::IndexOutOfRange),
            ("Null", neoclr::FaultCode::NullReference),
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap_err().code,
                code
            );
        }
    }
}
#[test]
fn compact_native_array_operations_preserve_storage() {
    for image in [
        include_bytes!("fixtures/cli-native-compact-arrays/IntPtr.dll").as_slice(),
        include_bytes!("fixtures/cli-native-compact-arrays/UIntPtr.dll").as_slice(),
        include_bytes!("fixtures/cli-native-compact-arrays/UInt32.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (name, code) in [
            ("Bounds", neoclr::FaultCode::IndexOutOfRange),
            ("Null", neoclr::FaultCode::NullReference),
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap_err().code,
                code
            );
        }
    }
}

#[test]
fn compact_reference_array_operations_preserve_storage() {
    for image in [
        include_bytes!("fixtures/cli-reference-compact-arrays/Class.dll").as_slice(),
        include_bytes!("fixtures/cli-reference-compact-arrays/Object.dll").as_slice(),
        include_bytes!("fixtures/cli-reference-compact-arrays/String.dll").as_slice(),
        include_bytes!("fixtures/cli-reference-compact-arrays/Jagged.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (name, code) in [
            ("Bounds", neoclr::FaultCode::IndexOutOfRange),
            ("Null", neoclr::FaultCode::NullReference),
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap_err().code,
                code
            );
        }
    }
}

#[test]
fn compact_reference_array_operations_reject_scalar_storage() {
    let error = metadata_container::decode_modules(&[include_bytes!(
        "fixtures/cli-reference-compact-arrays/InvalidScalar.dll"
    )
    .as_slice()])
    .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("reference array operation requires reference element storage"),
        "{error}"
    );
}

#[test]
fn compact_boolean_arrays_preserve_noncanonical_bytes() {
    for image in [
        include_bytes!("fixtures/cli-boolean-compact-arrays/BooleanSigned.dll").as_slice(),
        include_bytes!("fixtures/cli-boolean-compact-arrays/BooleanUnsigned.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for (name, code) in [
            ("Bounds", neoclr::FaultCode::IndexOutOfRange),
            ("Null", neoclr::FaultCode::NullReference),
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap_err().code,
                code
            );
        }
    }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn native_array_indices_preserve_high_bits() {
    for (image, address) in [
        (
            include_bytes!("fixtures/cli-native-indices/Int32Typed.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("fixtures/cli-native-indices/Int32Compact.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("fixtures/cli-native-indices/StringTyped.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-native-indices/StringCompact.dll").as_slice(),
            false,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap().value,
            Value::Int32(42)
        );
        for operation in if address {
            vec!["Read", "Write", "Address"]
        } else {
            vec!["Read", "Write"]
        } {
            for (suffix, code) in [
                ("High", neoclr::FaultCode::IndexOutOfRange),
                ("Negative", neoclr::FaultCode::IndexOutOfRange),
                ("Null", neoclr::FaultCode::NullReference),
                ("NegativeNull", neoclr::FaultCode::NullReference),
                ("HighNull", neoclr::FaultCode::NullReference),
                ("NegativeI4Null", neoclr::FaultCode::NullReference),
            ] {
                let method = program
                    .resolve_function(
                        &neoclr::assembler::parse_function_ref(&format!("{operation}{suffix}()"))
                            .unwrap(),
                    )
                    .unwrap();
                assert_eq!(
                    method.invoke(vec![], Limits::default()).unwrap_err().code,
                    code
                );
            }
        }
    }
}

#[test]
fn compact_literal_null_arrays_do_not_require_object_scope() {
    for image in [
        include_bytes!("fixtures/cli-null-reference-arrays/NullArrayLoad.dll").as_slice(),
        include_bytes!("fixtures/cli-null-reference-arrays/NullArrayStore.dll").as_slice(),
        include_bytes!("fixtures/cli-null-reference-arrays/NullArrayReturn.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let method = program
            .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
            .unwrap();
        assert_eq!(
            method.invoke(vec![], Limits::default()).unwrap_err().code,
            neoclr::FaultCode::NullReference
        );
    }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn native_array_lengths_preserve_high_bits() {
    for image in [
        include_bytes!("fixtures/cli-native-lengths/Byte.dll").as_slice(),
        include_bytes!("fixtures/cli-native-lengths/Int32.dll").as_slice(),
        include_bytes!("fixtures/cli-native-lengths/String.dll").as_slice(),
        include_bytes!("fixtures/cli-native-lengths/Jagged.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for (name, expected) in [("Main", 42), ("Zero", 0), ("FromLength", 42)] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(expected)
            );
        }
        for (name, code) in [
            ("Negative", neoclr::FaultCode::RuntimeError),
            ("High", neoclr::FaultCode::ArrayLimitExceeded),
        ] {
            let method = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                method.invoke(vec![], Limits::default()).unwrap_err().code,
                code
            );
        }
    }
}

#[test]
fn raw_native_stack_flows_preserve_storage_signatures() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-native-stack/Consumer.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let method = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        method.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_class_bases_preserve_storage_and_dispatch() {
    let provider = include_bytes!("fixtures/cli-external-bases/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-external-bases/Consumer.dll").as_slice();
    let missing = metadata_container::decode_modules(&[consumer]).unwrap_err();
    assert!(
        missing
            .to_string()
            .contains("missing exact dependency assembly"),
        "{missing}"
    );
    for invalid in [
        include_bytes!("fixtures/cli-external-bases/SealedProvider.dll").as_slice(),
        include_bytes!("fixtures/cli-external-bases/InterfaceProvider.dll").as_slice(),
        include_bytes!("fixtures/cli-external-bases/ValueProvider.dll").as_slice(),
    ] {
        let error = metadata_container::decode_modules(&[consumer, invalid]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("imported base must be a nonsealed reference class with matching arity"),
            "{error}"
        );
    }
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_abstract_class_methods_dispatch_and_check_null() {
    let provider = include_bytes!("fixtures/cli-abstract-bases/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-abstract-bases/Consumer.dll").as_slice();
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    let null = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Null()").unwrap())
        .unwrap();
    let error = null.invoke(vec![], Limits::default()).unwrap_err();
    assert!(error.to_string().contains("NullReference"), "{error}");
}

#[test]
fn constructed_class_bases_preserve_generic_storage_and_dispatch() {
    for bad in [
        include_bytes!("fixtures/cli-constructed-base/OutOfScope.dll").as_slice(),
        include_bytes!("fixtures/cli-constructed-base/MethodParameter.dll").as_slice(),
        include_bytes!("fixtures/cli-constructed-base/Cycle.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[bad]).is_err());
    }
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-constructed-base/Consumer.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_constructed_class_bases_preserve_provider_layout() {
    let provider = include_bytes!("fixtures/cli-imported-constructed-base/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-constructed-base/Consumer.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
    assert!(
        metadata_container::decode_modules(&[
            include_bytes!("fixtures/cli-imported-constructed-base/OutOfScope.dll").as_slice(),
            provider,
        ])
        .is_err()
    );
    for invalid in [
        include_bytes!("fixtures/cli-imported-constructed-base/InterfaceProvider.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-constructed-base/ValueProvider.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[consumer, invalid]).is_err());
    }
    let sealed = metadata_container::decode_modules(&[
        consumer,
        include_bytes!("fixtures/cli-imported-constructed-base/SealedProvider.dll").as_slice(),
    ])
    .unwrap_err();
    assert!(
        sealed.to_string().contains("nonsealed reference class"),
        "{sealed}"
    );
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn static_interface_helpers_import_without_instance_obligations() {
    let provider = include_bytes!("fixtures/cli-static-interface-helper/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-static-interface-helper/Consumer.dll").as_slice();
    let invalid =
        include_bytes!("fixtures/cli-static-interface-helper/InvalidProvider.dll").as_slice();
    assert!(metadata_container::decode_modules(&[invalid]).is_err());
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn extended_checked_arithmetic_preserves_width_signedness_and_faults() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/cli-checked-arithmetic");
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-checked-arithmetic/cases.json")).unwrap();
    assert_eq!(cases.as_array().unwrap().len(), 108);
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let image = std::fs::read(folder.join(format!("{name}.dll"))).unwrap();
        let (app, seed, core, root) = fixture::context(&image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let result = program.run(Limits::default());
        if case["overflow"].as_bool().unwrap() {
            let error = result.unwrap_err();
            assert!(
                error.to_string().contains("ArithmeticOverflow"),
                "{name}: {error}"
            );
        } else {
            assert_eq!(result.unwrap().value, Value::Int32(42), "{name}");
        }
    }
}

#[test]
fn extended_checked_arithmetic_rejects_floating_operands_and_underflow() {
    let image = include_bytes!("fixtures/cli-checked-arithmetic/Int32-Add_Ovf-valid.dll");
    let error = metadata_container::decode(include_bytes!(
        "fixtures/cli-checked-arithmetic/InvalidFloat.dll"
    ))
    .unwrap_err();
    assert!(
        error.to_string().contains("arithmetic operand type"),
        "{error}"
    );
    let sequence = [0xfe, 9, 0, 0, 0xfe, 9, 1, 0, 0xd6, 0x2a];
    let offsets: Vec<_> = image
        .windows(sequence.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == sequence).then_some(i))
        .collect();
    assert_eq!(offsets.len(), 1);
    let mut bad = image.to_vec();
    bad[offsets[0]..offsets[0] + 4].fill(0);
    assert!(metadata_container::decode(&bad).is_err());
}

#[test]
fn extended_checked_conversions_preserve_results_and_overflow() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/cli-checked-conversions");
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/cli-checked-conversions/cases.json")).unwrap();
    assert_eq!(cases.as_array().unwrap().len(), 852);
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let image = std::fs::read(folder.join(format!("{name}.dll"))).unwrap();
        let (app, seed, core, root) = fixture::context(&image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let result = program.run(Limits::default());
        if case["overflow"].as_bool().unwrap() {
            let error = result.unwrap_err();
            assert!(
                error.to_string().contains("ArithmeticOverflow"),
                "{name}: {error}"
            );
        } else {
            assert_eq!(result.unwrap().value, Value::Int32(42), "{name}");
        }
    }
}

#[test]
fn extended_checked_conversions_reject_reference_operands_and_underflow() {
    let image = include_bytes!("fixtures/cli-checked-conversions/Conv_Ovf_I4-Int32-0.dll");
    let sequence = [0x20, 0, 0, 0, 0, 0xb7];
    let offsets: Vec<_> = image
        .windows(sequence.len())
        .enumerate()
        .filter_map(|(i, bytes)| (bytes == sequence).then_some(i))
        .collect();
    assert_eq!(offsets.len(), 1);
    let mut invalid = image.to_vec();
    invalid[offsets[0]] = 0x14; // ldnull, followed by four nops.
    let error = metadata_container::decode(&invalid).unwrap_err();
    assert!(
        error.to_string().contains("checked conversion requires"),
        "{error}"
    );
    invalid[offsets[0]] = 0; // No operand remains for conv.ovf.i4.
    assert!(metadata_container::decode(&invalid).is_err());
}

#[test]
fn extended_constrained_calls_preserve_value_mutation_and_copies() {
    for image in [
        include_bytes!("fixtures/cli-constrained/Authored.dll").as_slice(),
        include_bytes!("fixtures/cli-constrained/Convenience.dll").as_slice(),
        include_bytes!("fixtures/cli-constrained/Static.dll").as_slice(),
        include_bytes!("fixtures/cli-constrained/Self.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn extended_constrained_calls_reject_target_mode_mismatch() {
    let image = include_bytes!("fixtures/cli-constrained/Authored.dll");
    let offsets: Vec<_> = image
        .windows(7)
        .enumerate()
        .filter_map(|(i, bytes)| (bytes[..2] == [0xfe, 0x16] && bytes[6] == 0x6f).then_some(i))
        .collect();
    assert_eq!(offsets.len(), 3);
    let mut invalid = image.to_vec();
    invalid[offsets[0] + 6] = 0x28;
    let error = metadata_container::decode(&invalid).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("constrained call target mode mismatch"),
        "{error}"
    );
}

#[test]
fn extended_tuple_stores_preserve_copies_and_nested_values() {
    for image in [
        include_bytes!("fixtures/cli-tuple-stores/TupleStores.dll").as_slice(),
        include_bytes!("fixtures/cli-tuple-stores/TupleStores.neox").as_slice(),
    ] {
        let (mut app, seed, core, root) =
            fixture::context(include_bytes!("fixtures/cli-tuple-stores/TupleStores.dll"));
        if !image.starts_with(b"MZ") {
            app = metadata_container::decode_envelope(image).unwrap();
        }
        let names = app
            .functions
            .iter()
            .map(|f| f.name.clone())
            .collect::<Vec<_>>();
        assert_eq!(names.len(), 2);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        for name in names {
            let entry = program
                .resolve_function(
                    &neoclr::assembler::parse_function_ref(&format!("{name}()")).unwrap(),
                )
                .unwrap();
            assert_eq!(
                entry.invoke(vec![], Limits::default()).unwrap().value,
                Value::Int32(42),
                "{name}"
            );
        }
    }
}

#[test]
fn extended_tuple_stores_require_an_addressed_receiver() {
    let image = include_bytes!("fixtures/cli-tuple-stores/TupleStores.dll");
    let offset = image
        .windows(9)
        .position(|bytes| {
            bytes[..2] == [0xfe, 0x0d] && bytes[4..6] == [0xfe, 0x0c] && bytes[8] == 0x7d
        })
        .unwrap();
    let mut invalid = image.to_vec();
    invalid[offset + 1] = 0x0c; // ldloc instead of ldloca before stfld.
    let error = metadata_container::decode(&invalid).unwrap_err();
    assert!(
        error.to_string().contains("requires addressed receiver"),
        "{error}"
    );
}

#[test]
fn extended_pointer_casts_preserve_address_values() {
    for (image, prefix) in [
        (
            include_bytes!("fixtures/cli-pointer-casts/PointerCasts.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("fixtures/cli-pointer-casts/RavenPointerCasts.dll").as_slice(),
            "PointerCasts.",
        ),
    ] {
        let (library, seed, core, root) = fixture::context(image);
        let host = pointer_equality_fixture::caller(&library, prefix, "Equal");
        let program =
            LoadedProgram::with_modules_and_object_root(&host, &seed, &[core, library], &root)
                .unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn extended_pointer_casts_do_not_fabricate_pointers_from_integers() {
    let image = include_bytes!("fixtures/cli-pointer-casts/PointerCasts.dll");
    let sequence = [0xfe, 9, 0, 0, 0xe0];
    let offset = image
        .windows(sequence.len())
        .position(|bytes| bytes == sequence)
        .unwrap();
    let mut invalid = image.to_vec();
    invalid[offset..offset + 4].copy_from_slice(&[0x16, 0, 0, 0]);
    let error = metadata_container::decode(&invalid).unwrap_err();
    assert!(
        error.to_string().contains("evaluation stack type mismatch"),
        "{error}"
    );
}

#[test]
fn imported_nominal_method_constraints_preserve_provider_identity() {
    let provider = include_bytes!("fixtures/cli-imported-constraints/BoundProvider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-constraints/BoundConsumer.dll").as_slice();
    for images in [[consumer, provider], [provider, consumer]] {
        let modules = metadata_container::decode_modules(&images).unwrap();
        let app = modules.iter().find(|m| m.name == "BoundConsumer").unwrap();
        let (_, seed, core, root) = fixture::context(provider);
        let mut dependencies = modules
            .iter()
            .filter(|m| m.name != "BoundConsumer")
            .cloned()
            .collect::<Vec<_>>();
        dependencies.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_nominal_constraints_reject_value_type_providers() {
    let consumer = include_bytes!("fixtures/cli-imported-constraints/BoundConsumer.dll").as_slice();
    let provider = include_bytes!("fixtures/cli-imported-constraints/ValueProvider.dll").as_slice();
    let error = metadata_container::decode_modules(&[consumer, provider]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("requires nongeneric reference constraint"),
        "{error}"
    );
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
}

#[test]
fn multiple_nominal_method_constraints_preserve_all_requirements() {
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-multiple-constraints/MultipleBounds.dll"
    ));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-multiple-constraints/DuplicateBound.dll"
        ))
        .is_err()
    );
}

#[test]
fn multiple_nominal_constraints_reject_conflicting_and_unsatisfied_bounds() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-multiple-constraints/MultipleClasses.dll"
        ))
        .is_err()
    );
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-multiple-constraints/Violated.dll"
    ));
    let accepted = match LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root) {
        Ok(program) => program.verify().is_ok(),
        Err(_) => false,
    };
    assert!(
        !accepted,
        "class argument missing both interface bounds was admitted"
    );
}

#[test]
fn structural_method_constraints_preserve_union_and_intersection_requirements() {
    for image in [
        include_bytes!("fixtures/cli-structural-constraints/Union.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-constraints/Intersection.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    for image in [
        include_bytes!("fixtures/cli-structural-constraints/UnionViolated.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-constraints/IntersectionViolated.dll").as_slice(),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let accepted =
            match LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root) {
                Ok(program) => program.verify().is_ok(),
                Err(_) => false,
            };
        assert!(
            !accepted,
            "unrelated argument satisfied structural constraint"
        );
    }
}

#[test]
fn structural_method_constraints_reject_nil_targets_and_special_categories() {
    for image in [
        include_bytes!("fixtures/cli-structural-constraints/UnionNil.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-constraints/IntersectionNil.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-constraints/UnionSpecial.dll").as_slice(),
        include_bytes!("fixtures/cli-structural-constraints/IntersectionSpecial.dll").as_slice(),
    ] {
        assert!(metadata_container::decode(image).is_err());
    }
}

#[test]
fn imported_structural_method_constraints_preserve_provider_identity() {
    let provider =
        include_bytes!("fixtures/cli-imported-structural-constraints/Provider.dll").as_slice();
    let consumer =
        include_bytes!("fixtures/cli-imported-structural-constraints/Consumer.dll").as_slice();
    for images in [[consumer, provider], [provider, consumer]] {
        let modules = metadata_container::decode_modules(&images).unwrap();
        let app = modules
            .iter()
            .find(|m| m.name == "StructuralConsumer")
            .unwrap();
        let (_, seed, core, root) = fixture::context(provider);
        let mut dependencies = modules
            .iter()
            .filter(|m| m.name != "StructuralConsumer")
            .cloned()
            .collect::<Vec<_>>();
        dependencies.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn imported_structural_constraints_reject_value_type_providers() {
    let consumer =
        include_bytes!("fixtures/cli-imported-structural-constraints/Consumer.dll").as_slice();
    let provider =
        include_bytes!("fixtures/cli-imported-structural-constraints/ValueProvider.dll").as_slice();
    assert!(metadata_container::decode_modules(&[consumer, provider]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
}

#[test]
fn imported_structural_intersection_rejects_sealed_dependency_even_when_unused() {
    let provider =
        include_bytes!("fixtures/cli-imported-structural-constraints/SealedProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("fixtures/cli-imported-structural-constraints/UnusedConsumer.dll")
            .as_slice();
    let modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules
        .iter()
        .find(|m| m.name == "UnusedStructuralBound")
        .unwrap();
    let (_, seed, core, root) = fixture::context(provider);
    let mut dependencies = modules
        .iter()
        .filter(|m| m.name != app.name)
        .cloned()
        .collect::<Vec<_>>();
    dependencies.push(core);
    let error = match LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root)
    {
        Ok(program) => program.verify().unwrap_err(),
        Err(error) => error,
    };
    assert!(error.to_string().contains("intersection bounds"), "{error}");
}

#[test]
fn constructed_structural_method_constraints_preserve_provider_identity() {
    let provider =
        include_bytes!("fixtures/cli-constructed-structural-constraints/Provider.dll").as_slice();
    let consumer =
        include_bytes!("fixtures/cli-constructed-structural-constraints/Consumer.dll").as_slice();
    for images in [[consumer, provider], [provider, consumer]] {
        let modules = metadata_container::decode_modules(&images).unwrap();
        let app = modules
            .iter()
            .find(|m| m.name == "ConstructedConsumer")
            .unwrap();
        let (_, seed, core, root) = fixture::context(provider);
        let mut dependencies = modules
            .iter()
            .filter(|m| m.name != "ConstructedConsumer")
            .cloned()
            .collect::<Vec<_>>();
        dependencies.push(core);
        let program =
            LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
}

#[test]
fn constructed_structural_constraints_reject_value_type_providers() {
    let consumer =
        include_bytes!("fixtures/cli-constructed-structural-constraints/Consumer.dll").as_slice();
    let provider =
        include_bytes!("fixtures/cli-constructed-structural-constraints/ValueProvider.dll")
            .as_slice();
    assert!(metadata_container::decode_modules(&[consumer, provider]).is_err());
    assert!(metadata_container::decode_modules(&[consumer]).is_err());
}

#[test]
fn constructed_structural_intersection_rejects_sealed_dependency_even_when_unused() {
    let provider =
        include_bytes!("fixtures/cli-constructed-structural-constraints/SealedProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("fixtures/cli-constructed-structural-constraints/UnusedConsumer.dll")
            .as_slice();
    let modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules
        .iter()
        .find(|m| m.name == "UnusedConstructedBound")
        .unwrap();
    let (_, seed, core, root) = fixture::context(provider);
    let mut dependencies = modules
        .iter()
        .filter(|m| m.name != app.name)
        .cloned()
        .collect::<Vec<_>>();
    dependencies.push(core);
    let error = match LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root)
    {
        Ok(program) => program.verify().unwrap_err(),
        Err(error) => error,
    };
    assert!(error.to_string().contains("intersection bounds"), "{error}");
}

#[test]
fn constructed_structural_bounds_preserve_invariant_arguments() {
    let provider =
        include_bytes!("fixtures/cli-constructed-structural-constraints/WrongArgumentProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("fixtures/cli-constructed-structural-constraints/Consumer.dll").as_slice();
    let modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules
        .iter()
        .find(|m| m.name == "ConstructedConsumer")
        .unwrap();
    let (_, seed, core, root) = fixture::context(provider);
    let mut dependencies = modules
        .iter()
        .filter(|m| m.name != app.name)
        .cloned()
        .collect::<Vec<_>>();
    dependencies.push(core);
    let error = match LoadedProgram::with_modules_and_object_root(app, &seed, &dependencies, &root)
    {
        Ok(program) => program.verify().unwrap_err(),
        Err(error) => error,
    };
    assert!(error.to_string().contains("constraint"), "{error}");
}

#[test]
fn mixed_structural_constraints_preserve_grouping_and_conformance() {
    for image in [
        include_bytes!("fixtures/cli-mixed-structural-constraints/MixedContracts.dll").as_slice(),
        include_bytes!("fixtures/cli-mixed-structural-constraints/MixedContracts.neox").as_slice(),
    ] {
        let (mut app, seed, core, root) = fixture::context(include_bytes!(
            "fixtures/cli-mixed-structural-constraints/MixedContracts.dll"
        ));
        if !image.starts_with(b"MZ") {
            app = metadata_container::decode_envelope(image).unwrap();
        }
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(42)
        );
    }
    let (app, seed, core, root) = fixture::context(include_bytes!(
        "fixtures/cli-mixed-structural-constraints/Violated.dll"
    ));
    let error = match LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root) {
        Ok(program) => program.verify().unwrap_err(),
        Err(error) => error,
    };
    assert!(error.to_string().contains("constraint"), "{error}");
}

#[test]
fn mixed_structural_constraints_reject_scalars_nested_under_intersection() {
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-mixed-structural-constraints/ScalarIntersection.dll"
        ))
        .is_err()
    );
}

#[test]
fn composition_casts_preserve_native_success_null_and_failure_behavior() {
    for (extended, native, fails) in [
        (
            include_bytes!("fixtures/cli-composition-casts/Narrow.dll").as_slice(),
            include_bytes!("fixtures/cli-composition-casts/Narrow.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-composition-casts/Test.dll").as_slice(),
            include_bytes!("fixtures/cli-composition-casts/Test.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-composition-casts/Mismatch.dll").as_slice(),
            include_bytes!("fixtures/cli-composition-casts/Mismatch.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-composition-casts/NullCast.dll").as_slice(),
            include_bytes!("fixtures/cli-composition-casts/NullCast.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-composition-casts/NullTest.dll").as_slice(),
            include_bytes!("fixtures/cli-composition-casts/NullTest.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-composition-casts/FailedCast.dll").as_slice(),
            include_bytes!("fixtures/cli-composition-casts/FailedCast.neox").as_slice(),
            true,
        ),
    ] {
        for native_format in [false, true] {
            let (mut app, seed, core, root) = fixture::context(extended);
            if native_format {
                app = metadata_container::decode_envelope(native).unwrap();
            }
            let program =
                LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
            program.verify().unwrap();
            let result = program.run(Limits::default());
            if fails {
                let error = result.unwrap_err();
                assert!(error.to_string().contains("does not satisfy"), "{error}");
            } else {
                assert_eq!(result.unwrap().value, Value::Int32(42));
            }
        }
    }
}

#[test]
fn structural_literal_null_cgt_un_inverts_the_null_test() {
    for original in [
        include_bytes!("fixtures/cli-composition-casts/Test.dll").as_slice(),
        include_bytes!("fixtures/cli-composition-casts/Mismatch.dll").as_slice(),
        include_bytes!("fixtures/cli-composition-casts/NullCast.dll").as_slice(),
        include_bytes!("fixtures/cli-function-casts/Mismatch.dll").as_slice(),
        include_bytes!("fixtures/cli-function-casts/NullCast.dll").as_slice(),
    ] {
        let mut image = original.to_vec();
        let offsets: Vec<_> = image
            .windows(3)
            .enumerate()
            .filter_map(|(i, bytes)| (bytes == [0x14, 0xfe, 0x01]).then_some(i))
            .collect();
        assert_eq!(offsets.len(), 1, "expected one canonical ldnull; ceq");
        image[offsets[0] + 2] = 0x03; // cgt.un, unchanged operand/stack shape.
        let (app, seed, core, root) = fixture::context(&image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        assert_eq!(
            program.run(Limits::default()).unwrap().value,
            Value::Int32(0)
        );
    }
}

#[test]
fn function_casts_preserve_signature_checks_nulls_and_invocation() {
    for (image, fails) in [
        (
            include_bytes!("fixtures/cli-function-casts/Cast.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-casts/Test.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-casts/Mismatch.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-casts/NullCast.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-casts/NullTest.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-casts/FailedCast.dll").as_slice(),
            true,
        ),
    ] {
        let (app, seed, core, root) = fixture::context(image);
        let program =
            LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
        program.verify().unwrap();
        let result = program.run(Limits::default());
        if fails {
            assert_eq!(result.unwrap_err().code, neoclr::FaultCode::InvalidCast);
        } else {
            assert_eq!(result.unwrap().value, Value::Int32(42));
        }
    }
}

#[test]
fn function_union_signatures_preserve_nested_values_receivers_and_narrowing() {
    for (extended, native, fails) in [
        (
            include_bytes!("fixtures/cli-function-unions/RoundTrip.dll").as_slice(),
            include_bytes!("fixtures/cli-function-unions/RoundTrip.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-unions/Nested.dll").as_slice(),
            include_bytes!("fixtures/cli-function-unions/Nested.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-unions/Bound.dll").as_slice(),
            include_bytes!("fixtures/cli-function-unions/Bound.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-unions/Null.dll").as_slice(),
            include_bytes!("fixtures/cli-function-unions/Null.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-unions/Mismatch.dll").as_slice(),
            include_bytes!("fixtures/cli-function-unions/Mismatch.neox").as_slice(),
            false,
        ),
        (
            include_bytes!("fixtures/cli-function-unions/FailedCast.dll").as_slice(),
            include_bytes!("fixtures/cli-function-unions/FailedCast.neox").as_slice(),
            true,
        ),
    ] {
        for native_format in [false, true] {
            let (mut app, seed, core, root) = fixture::context(extended);
            if native_format {
                app = metadata_container::decode_envelope(native).unwrap();
            }
            let program =
                LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
            program.verify().unwrap();
            let result = program.run(Limits::default());
            if fails {
                assert_eq!(result.unwrap_err().code, neoclr::FaultCode::InvalidCast);
            } else {
                assert_eq!(result.unwrap().value, Value::Int32(42));
            }
        }
    }
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-function-unions/InvalidIntersection.dll"
        ))
        .is_err()
    );
}

#[test]
fn function_union_signatures_preserve_generic_scope_and_reject_invalid_indices() {
    use neoclr::metadata::Type;
    let module = metadata_container::decode(include_bytes!(
        "fixtures/cli-open-function-unions/OpenSignature.dll"
    ))
    .unwrap();
    let echo = module.functions.iter().find(|f| f.name == "Echo").unwrap();
    let Type::Union(parts) = &echo.returns else {
        panic!("expected union");
    };
    assert!(parts.iter().any(|part| matches!(part, Type::Function(shape)
        if shape.returns == Type::MethodTypeParameter(0)
            && shape.parameters == [Type::MethodTypeParameter(0)])));
    assert_eq!(
        echo.parameters.as_slice(),
        std::slice::from_ref(&echo.returns)
    );
    assert!(
        metadata_container::decode(include_bytes!(
            "fixtures/cli-open-function-unions/InvalidOpenScope.dll"
        ))
        .is_err()
    );
}

#[test]
fn nominal_value_unions_bind_constructed_ancestry_before_validation() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-value-unions/Raven.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    let (mut invalid, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-value-unions/Raven.dll"));
    let payload = invalid
        .types
        .iter_mut()
        .find(|t| t.name == "Payload")
        .unwrap();
    let Some(neoclr::metadata::Type::Scoped { module, .. }) = &mut payload.base else {
        panic!("fixture must retain a scoped ValueType base");
    };
    *module = "WrongOwner".into();
    assert!(LoadedProgram::with_modules_and_object_root(&invalid, &seed, &[core], &root).is_err());
}

#[test]
fn tuple_fields_preserve_value_copies_when_replaced() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-tuple-fields/Raven.dll"));
    assert!(app.types.iter().any(|ty| {
        ty.fields
            .iter()
            .any(|field| matches!(field.ty, neoclr::metadata::Type::Tuple(_)))
    }));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn union_fields_preserve_saved_values_when_replaced() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-union-fields/Raven.dll"));
    assert!(app.types.iter().any(|ty| {
        ty.fields
            .iter()
            .any(|field| matches!(field.ty, neoclr::metadata::Type::Union(_)))
    }));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn intersection_fields_preserve_reference_conformance() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-intersection-fields/Raven.dll"));
    assert!(app.types.iter().any(|ty| {
        ty.fields
            .iter()
            .any(|field| matches!(field.ty, neoclr::metadata::Type::Intersection(_)))
    }));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn projected_fields_reduce_after_function_owner_substitution() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-projected-fields/Raven.dll"));
    assert!(app.types.iter().any(|ty| {
        ty.fields
            .iter()
            .any(|field| matches!(field.ty, neoclr::metadata::Type::FunctionReturn(_)))
    }));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn scoped_intersections_preserve_owner_and_method_parameters() {
    use neoclr::metadata::{Instruction, Type};
    let module = metadata_container::decode(include_bytes!(
        "fixtures/cli-open-intersections/ScopedIntersections.dll"
    ))
    .unwrap();
    let holder = module
        .types
        .iter()
        .find(|ty| ty.name.ends_with("Holder"))
        .unwrap();
    let Type::Intersection(parts) = &holder.fields[0].ty else {
        panic!("expected intersection field");
    };
    assert!(parts.iter().any(
        |part| matches!(part, Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. }
        if arguments == &[Type::TypeParameter(0)])
    ));
    let echo = module.functions.iter().find(|f| f.name == "Echo").unwrap();
    let Type::Intersection(parts) = &echo.returns else {
        panic!("expected intersection result");
    };
    assert!(parts.iter().any(
        |part| matches!(part, Type::Constructed { arguments, .. } | Type::Scoped { arguments, .. }
        if arguments == &[Type::MethodTypeParameter(0)])
    ));
    assert_eq!(
        echo.parameters.as_slice(),
        std::slice::from_ref(&echo.returns)
    );
    assert!(
        echo.body
            .iter()
            .any(|op| matches!(op, Instruction::CastClass(ty) if ty == &echo.returns))
    );
}

#[test]
fn scoped_intersection_fields_and_functions_execute_after_substitution() {
    let (app, seed, core, root) =
        fixture::context(include_bytes!("fixtures/cli-open-intersections/Raven.dll"));
    let program = LoadedProgram::with_modules_and_object_root(&app, &seed, &[core], &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_explicit_interfaces_preserve_dispatch_and_provider_validation() {
    let provider = include_bytes!("fixtures/cli-imported-explicit/RavenProvider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-imported-explicit/RavenConsumer.dll").as_slice();
    let (_, seed, mut core, mut root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    let neoclr::metadata::ModuleReference::Assembly { name, revision, assembly } = app.references.as_ref().unwrap()
        .iter().find(|reference| matches!(reference, neoclr::metadata::ModuleReference::Assembly { name, .. } if name == "System.Runtime")).unwrap()
        else { panic!("expected selected core"); };
    core.name = name.clone();
    core.revision = Some(revision.clone());
    core.assemblies[0].name = name.clone();
    core.assemblies[0].full_name = assembly.clone();
    for ty in &mut core.types {
        ty.definition = None;
    }
    for function in &mut core.functions {
        function.definition = None;
    }
    root.module = name.clone();
    root.revision = Some(revision.clone());
    assert!(
        LoadedProgram::with_modules_and_object_root(&app, &seed, &[core.clone()], &root).is_err()
    );
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
    modules[0].functions.retain(|f| !f.name.ends_with(".Read"));
    assert!(LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).is_err());
}

#[test]
fn imported_explicit_interfaces_reject_malformed_mappings() {
    for invalid in [
        include_bytes!("fixtures/cli-imported-explicit/Duplicate.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-explicit/NoBody.dll").as_slice(),
        include_bytes!("fixtures/cli-imported-explicit/WrongReturn.dll").as_slice(),
    ] {
        let error = metadata_container::decode_modules(&[
            invalid,
            include_bytes!("fixtures/cli-imported-explicit/Provider.dll").as_slice(),
        ])
        .unwrap_err();
        assert!(
            error.to_string().contains("MethodImpl")
                || error.to_string().contains("explicit interface"),
            "{error}"
        );
    }
}

#[test]
fn imported_scalar_instance_calls_use_provider_storage() {
    let core_bytes =
        include_bytes!("fixtures/cli-imported-primitive-call/ScalarCore.dll").as_slice();
    let consumer =
        include_bytes!("fixtures/cli-imported-primitive-call/ScalarConsumer.dll").as_slice();
    let (_, seed, root) = fixture::owned_root_context(core_bytes);
    let mut wrong_scope = consumer.to_vec();
    let offset = wrong_scope
        .windows(11)
        .position(|bytes| bytes == b"ScalarCore\0")
        .unwrap();
    wrong_scope[offset..offset + 10].copy_from_slice(b"ScalarFake");
    if let Ok(mut invalid) = metadata_container::decode_modules(&[&wrong_scope, core_bytes]) {
        let invalid_app = invalid.remove(0);
        if let Ok(program) =
            LoadedProgram::with_modules_and_object_root(&invalid_app, &seed, &invalid, &root)
        {
            assert!(
                program.verify().is_err(),
                "scalar binding from a different scope accepted"
            );
        }
    }
    let mut modules = metadata_container::decode_modules(&[consumer, core_bytes]).unwrap();
    let app = modules.remove(0);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    let main = program
        .resolve_function(&neoclr::assembler::parse_function_ref("Main()").unwrap())
        .unwrap();
    assert_eq!(
        main.invoke(vec![], Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}

#[test]
fn imported_generic_interface_upcasts_preserve_type_arguments() {
    let provider = include_bytes!("fixtures/cli-generic-upcasts/Provider.dll").as_slice();
    let consumer = include_bytes!("fixtures/cli-generic-upcasts/Consumer.dll").as_slice();
    for invalid in [
        include_bytes!("fixtures/cli-generic-upcasts/InvalidDowncast.dll").as_slice(),
        include_bytes!("fixtures/cli-generic-upcasts/InvalidArgument.dll").as_slice(),
    ] {
        assert!(metadata_container::decode_modules(&[invalid, provider]).is_err());
    }
    let (_, seed, core, root) = fixture::context(provider);
    let mut modules = metadata_container::decode_modules(&[consumer, provider]).unwrap();
    let app = modules.remove(0);
    modules.push(core);
    let program =
        LoadedProgram::with_modules_and_object_root(&app, &seed, &modules, &root).unwrap();
    program.verify().unwrap();
    assert_eq!(
        program.run(Limits::default()).unwrap().value,
        Value::Int32(42)
    );
}
