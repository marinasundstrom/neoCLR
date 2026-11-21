# Extended module constants — 2026-11-21

Port the existing finite Double/public-or-internal assembly constant contract through
standard global literal fields and Constant rows. Namespace ownership uses #Nex
required feature 0x80 and FieldDef namespace targets; no new constant value encoding
or runtime storage/instruction is added. ModuleDefinition.Constants and Rust
AssemblyMetadata.constants retain existing identities and exact bits. Older readers
reject the required feature rather than silently losing namespace semantics.

## Validation

- 203/203 C# metadata contract groups pass. Final targeted authoring also checks
  constant-only assemblies, exact negative zero, public/internal visibility, standard
  .NET reflection GetRawConstantValue, missing feature admission, bad namespace owners,
  wrong Constant parent/type/blob size and nonfinite values.
- Eight focused Rust nominal tests pass, including constant-only decoding, malformed
  constants and cross-assembly Raven constant imports. Existing class/struct/interface
  paths retain their behavior when constant rows precede instance fields.
- Two native tests pass: nominal fixtures execute 26 entries (C#/Raven twelve scalar
  entries plus tuple forwarding); the cross-assembly constant consumer adds one.
- Raven project compilation emits local constants and the constant-only library plus
  reference consumer emit without diagnostics. An external attempt to read the internal
  NegativeZero yields RAV0500 and publishes no output. No compiler case was added.
- API reference/source fingerprint check passes. No website build was needed.

Saved C# fixtures originate from the first successful constant-only authoring run.
Later authoring adds reflection and malformed-feature checks without changing emitted
program bodies. The full metadata suite precedes final targeted checks and more
specific top-level rejection diagnostics. Rust/native logs qualify the saved artifacts;
provenance hashes identify them and the compiler/metadata pair.

The broader cli_metadata regression exposed a stale test expectation: InterfaceImpl
was still described as unsupported after earlier interface slices admitted it. The
test now selects FieldPtr, which remains outside the optimized #~ profile, preserving
the explicit unsupported-table check. This corrects the expectation, not the loader's
interface behavior. Final combined loader/nominal results are in regression-fixed.log: 13 general loader
and 8 nominal tests pass (21 total).

## Full-library recheck and next work

Reused the original full-source System.Runtime migration project from
../cli-project-20261121/full-core.rvnproj (same source hashes and ownership manifest).
The driver exits 1, reports NEOMETA003 specifically for unsupported assembly custom
attributes, and publishes no assembly. Constants no longer have an admission guard;
attributes, source core declarations, generics and other members still need porting.
The nominal and constant-only fixtures do not establish full-library readiness.
Default extended output and selector removal remain contingent on that end-to-end gate.

## Reproduction

Use repository .NET/Xcode SDK environments as in adjacent records. Rebuild the C#
metadata library and replace the compiler's matching metadata DLL before emission;
Raven main 19e0e5d90 is unchanged. Use fresh direct-output paths.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-constants-20261121/negative-authoring
dotnet target/cli-project-20261121/compiler/rvnc.dll neoclr --project samples/metadata-forwarding/NominalContracts.rvnproj
dotnet target/cli-project-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-constants-20261121/raven/Constants.dll samples/metadata-forwarding/Constants.rvn
dotnet target/cli-project-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference target/cli-constants-20261121/raven/Constants.dll -o target/cli-constants-20261121/raven/ConstantConsumer.dll samples/metadata-forwarding/ConstantConsumer.rvn
cargo test --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
cargo test -p neoclr-codegen --test linking extended_cli_module_constants_import_natively
python3 scripts/build-api-docs.py --check
```

Copy emitted fixture DLLs/report into tests/fixtures/cli-nominal-extended before Rust
execution. ConstantsOnly.dll is the C# constant-only fixture; RavenConstants.dll is
Constants.dll renamed for fixture clarity. Both preserve their authored assembly identities.
