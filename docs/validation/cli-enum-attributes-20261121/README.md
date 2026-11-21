# Enum fixed attribute arguments — 2026-11-21

Extended CLI custom attributes now retain local Int32 enum parameter identity and
underlying fixed values. Standard signatures/blobs remain authoritative; constructors
and named assignments are not run by inspection. Raven source semantics are unchanged.

## Validation

- 203/203 C# metadata groups pass. Focused extended authoring compares ordinary and
  extended output against .NET CustomAttributeData, including declared enum identity
  and payload -1. Explicit construction with zero returns 42. Loaded facade data
  retains the enum reference. Invalid parameter tokens reject.
- Nine extended CLI attribute tests pass, covering existing assembly, physical module,
  local constructor and type annotations plus C#/Raven enum data and malformed tokens.
- Three attribute parser unit tests pass, including signed enum payload, truncated
  data and rejected enum resolution alongside primitive/named-data regressions.
- Native macOS ARM64 execution passes the C# and Raven EnumAttributeMain fixtures.
  Both engines verify and execute the same saved artifacts. The stored -1 argument
  would divide by zero if the constructor were run; inspection succeeds. Explicit
  construction with zero produces 42 instead. No exception semantics are introduced.
- Raven compilation against the source-built native core succeeds without diagnostics.
  Runtime tests use the explicit synthetic core, not a fully migrated class library.
- API reference/source fingerprint check passes. Website content is updated without
  an unrelated website build.
- The actual 263-source System.Runtime retry now passes the former enum-argument guard
  and fails with NEOMETA003: `extended CLI type System.Character is outside the
  supported nominal profile`. The full class library and format-default cutover
  remain unqualified.

## Reproduction and provenance

Base neoCLR c525cb682; Raven main 1bd475b26. Compiler binaries are reused from Raven
1bd81e786 (subsequent commits are documentation), with this slice's metadata DLL.
The selected native System.Runtime reference is the source-built 2026-11-14 bundle.
No compiler code or Runtime Contract configuration change.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
mkdir -p fresh/raven
dotnet target/cli-enum-attributes-20261121/compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/raven/RavenEnumAttributes.dll samples/metadata-forwarding/EnumAttributes.rvn
cargo test --test cli_nominal_extended attribute
cargo test --lib cli_metadata::attributes
cargo test -p neoclr-codegen --test linking extended_cli_enum_attributes_execute_natively
python3 scripts/build-api-docs.py --check
dotnet target/cli-enum-attributes-20261121/compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use repository .NET/Xcode SDK environment and fresh output paths. The first Raven
attempt lacked its output parent; creating the directory resolved that filesystem
error. Initial Rust compilation also preceded the copied Raven fixture and required
qualifying the test's Type name; final recorded runs include both corrections.
Final XML-only remarks do not change emission. Hashes identify saved outputs/source.

Imported enum arguments, named enum values, type/array payloads and source-owned
System.Enum remain gaps. See [encoding and research](../../design/extended-cli-v1.md#enum-fixed-attribute-arguments--2026-11-21).
