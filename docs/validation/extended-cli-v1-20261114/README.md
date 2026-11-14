# Extended CLI v1 validation — 2026-11-14

Host: macOS arm64. C# producer/reader target .NET 10 using SDK
11.0.100-rc.3.26522.148. These are neoCLR-extended images, not CLR-executable
structural tuple assemblies. Ordinary ECMA-style tables are authored and inspected
with System.Reflection.Metadata; neoCLR executes the new signature/import codes.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-cli /tmp/neoclr-extended-cli-checked
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-build -- --tuple-imports /tmp/neoclr-extended-legacy-check
cargo test --test cli_extended --test cli_nominal --test cli_metadata --test metadata_container --test structural_tuples
cargo test -p neoclr-codegen --test linking
cargo test -p neoclr-codegen --test linking extended_cli_namespace_tuple_imports_execute_natively
python3 scripts/build-api-docs.py --check
```

Cargo uses SDKROOT pointing to MacOSX26.2.sdk and the XcodeDefault toolchain first
in PATH, as in the previous nominal slice. The installed CommandLineTools SDK and
linker are incompatible; no platform implementation change was made.

- [C# metadata API](metadata-api.log): authored definition view → extended writer →
  immutable reader → existing tuple import API → consumer writer; unified reader
  dispatch, namespace MemberRef resolution, exact resolver identity and snapshot
  byte preservation pass. Nested named tuple parameters/results, two namespaces
  sharing a short function name and an unnamespaced function are represented.
  Bad signature tags/arity/UTF-8, nil import scope, unsupported versions/output,
  missing/wrong resolver and incompatible legacy output are rejected.
- [Legacy tuple regressions](legacy-tuples.log): existing authored tuples, imported
  signatures, names, value operations and legacy native emission still pass.
- [Rust runtime](runtime.log): **43 tests pass** (6 extended CLI, 9 scalar CLI,
  6 nominal CLI, 6 native containers, 16 structural tuple semantics). The host
  constructs ((20,22),42), forwards it through consumer and library, reads every
  element and returns 84. Mutation checks cover recognition/version/features,
  ownership tokens, invalid tuple signatures, missing/wrong identities, result and
  parameter mismatch, visibility and namespace mismatch. Every truncated prefix of
  both extended fixtures fails without panicking. Import contracts survive native
  envelope transport. Existing duplicate-qualified-signature rejection is preserved.
- [Native linking](native-linking.log): **21 tests pass**, including both ordinary
  CLI profiles and extended tuple imports, scope/access/identity validation and
  specialization regressions. The extended host was then strengthened to read all
  three elements; the [focused rerun](native-tuple.log) returns 84 in compiled arm64.
- [API reference](api-snapshot.log): fingerprints pass. New host APIs are documented
  manually with source XML summaries; guest signatures remain unchanged. Website
  content reviewed; no unrelated website build.

There are 64 distinct focused Rust tests, plus the C# contract groups. The native
rerun is repeat evidence for one test, not an additional distinct test.

The C# project initially hit a pre-existing missing XML summary for OpCode.ValueIs;
its neighboring ValuePack summary also described the wrong operation. Both summaries
were corrected without behavior changes. Final C# checks use the normal project
warnings-as-errors settings, without the temporary NoWarn=1591 diagnosis override.

No Raven compiler source, language semantics or Runtime Contract setting changed.
The current compiler-facing dependency is extended, but Raven's default emitter
has not migrated to the new output. Ordinary nominal hierarchy, tuple value semantics
and load-set uniqueness rules remain unchanged. Union/intersection persistence and
broader declaration/body support are subsequent separately committed slices.
