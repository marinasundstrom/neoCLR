# Type-level attributes — 2026-11-21

Extended CLI now retains standard CustomAttribute rows owned by local TypeDef
(class, struct and interface in the fixtures), without a new #Nex bit. Existing
String/Int32/Boolean fixed and named data maps to existing public metadata/introspection
views and runtime TypeDef custom attributes. Assembly/module ownership remains distinct.

## Validation

- 203/203 C# metadata groups pass. Ordinary and extended CLI images compare against
  .NET CustomAttributeData for all three declaration kinds, including a named field
  assignment. Loaded attributes are immutable; introspection reads data without
  executing constructors. Final focused authoring also verifies the failure control.
- 13 ordinary CLI loader and 31 extended nominal tests pass (44 total), including
  both C# and Raven type annotations and malformed target rejection. Final focused
  tests repeat the two affected cases after adding explicit constructor failure.
- The native macOS ARM64 test executes the C# and Raven samples. Normal explicit
  construction returns 42. The final control explicitly constructs with the stored
  attribute value 7 and produces terminal DivideByZero in both engines; reading its
  metadata succeeds. .NET's equivalent explicit call throws DivideByZeroException.
  This preserves neoCLR's exception-free failure semantics.
- Mutation tests reject nil/pseudo/out-of-range TypeDef owners, member targets,
  and out-of-range assembly/module targets. Existing constructor/blob rejection tests
  remain in the suite. No annotation is promoted from its type to assembly/module.
- Raven source emits without diagnostics using the source-built native core reference.
  No compiler source or Runtime Contract configuration changes.
- API reference/source fingerprint check passes. XML/manual API docs, format, roadmap,
  sample guide, website feature content and both integration documents are updated.
  No unrelated website build.
- The actual 263-source System.Runtime project is retried and fails with NEOMETA003:
  `extended attributes require primitive arguments`. AttributeUsage enum payloads
  remain unsupported, along with other ObsoleteAttribute prerequisites (readonly
  String/Boolean storage and broader source-core declaration admission). This does
  not qualify the full class library or the format-default switch.

## Reproduction and provenance

Base neoCLR 5b65163ce; Raven main 2e0cea8d2. Reuse the compiler built from Raven
1bd81e786 (subsequent Raven commits only changed documentation), replacing its
metadata DLL with this slice's build. Final XML remarks do not change emission.
The reference is the source-built 2026-11-14 System.Runtime; runtime tests instead
supply the explicit synthetic core, as in the preceding local-attribute slice.
No full source-core execution or external primitive import is claimed.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/type-attribute-authoring
dotnet target/cli-type-attributes-20261121/compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenTypeAttributes.dll samples/metadata-forwarding/TypeAttributes.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test --test cli_nominal_extended type_attribute
cargo test -p neoclr-codegen --test linking extended_cli_type_attributes_preserve_native_execution
python3 scripts/build-api-docs.py --check
dotnet target/cli-type-attributes-20261121/compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use the repository .NET and Xcode SDK/toolchain environment and fresh output directories.
The complete suites precede only the explicit failure-control entry point; final
focused C# and engine runs include it. Hashes identify those final saved artifacts.
[Encoding and limits](../../design/extended-cli-v1.md#type-level-custom-attributes--2026-11-21).
