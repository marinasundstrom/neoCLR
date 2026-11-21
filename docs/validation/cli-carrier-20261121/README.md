# Carrier storage — 2026-11-21

Extended CLI now retains Byte fields, local struct payload fields and local mutable
field addresses (standard ldflda). Native storage and Raven semantics are unchanged.

## Validation

- 203/203 C# metadata contract groups pass. Focused authoring compares ordinary and
  extended images on .NET: stfld truncates 257 to byte 1, a nested payload retains 41
  in a copy after address mutation of the original to 99, and the result is 42.
  Facade field signatures retain the nested payload identity; a recursive inline
  layout mutation rejects.
- 13 CLI loader and 43 extended nominal tests pass (56 total), including C#/Raven
  copy/truncation/address execution and recursive-layout rejection.
- Both saved images return 42 in native macOS ARM64 execution. Raven compiles without
  diagnostics, emits its ordinary field-address pattern and preserves copy isolation.
  Raven explicitly converts int to byte; the C# image additionally tests implicit
  stfld truncation without a preceding conversion.
- API reference/source fingerprint check passes. No unrelated website build.
- Reduced Choice union advances from field storage to `extended CLI imports require
  global functions`. Complete union emission/execution is not yet qualified.
- Actual 263-source System.Runtime retry reports unsupported field
  System.AttributeUsageAttribute.<AllowMultiple>k__BackingField (flags 0x1), a Boolean
  backing field. Other primitive field kinds, readonly flags and imported instance
  methods remain migration work. No full-core or format-default claim.

## Findings and bounds

The native Choice audit shows a Byte <Tag> and nested First/Second value payloads.
These use ordinary U1 and VALUETYPE FIELD signatures; no custom carrier format is
introduced. Raven's normal nested-field access additionally needed ldflda. That
instruction now maps to existing runtime FieldAddress, with addressed struct receivers
and exact managed field types. Temporary value receivers cannot supply writable field
addresses. The sample qualified Carrier.Payload explicitly after Raven rejected an
unqualified nested type name; source resolution behavior was not changed.

C# and Rust readers reject recursive/deep inline layouts, following only value fields
and stopping at reference storage. Existing writer layout validation remains in force.
New support does not admit readonly/imported field addresses, generics or arbitrary
primitive fields. Those limits are migration gaps, not new language semantics.

## Provenance and reproduction

Base neoCLR ce0e3aa06 and Raven 4568d03e8. Compiler source is unchanged from the
548420ba5 build; intervening Raven commits are documentation-only. The copied compiler
uses the rebuilt matching metadata DLL. Final diagnostic wording and XML remarks do
not change emitted bytes. Artifact/compiler hashes are recorded in SHA256SUMS.
Runtime tests supply the existing synthetic selected core; Raven uses the earlier
native core reference. Neither fixture proves complete source-core readiness.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenCarrierStorage.dll samples/metadata-forwarding/CarrierStorage.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_carrier_storage_executes_natively
python3 scripts/build-api-docs.py --check
dotnet matching-compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use the repository .NET/Xcode SDK environment and fresh output directories.
[Encoding](../../design/extended-cli-v1.md#carrier-field-storage-and-addresses--2026-11-21).
