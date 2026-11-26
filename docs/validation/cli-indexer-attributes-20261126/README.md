# Explicit parameter-array markers (2026-11-26)

Raven emits System.ParamArrayAttribute through the ordinary parameter-attribute API
for indexer getters. The extended writer previously rejected that representation,
although its dedicated SetParameterArray path already persisted the same contract.
The writer now validates the selected core identity, empty payload and final vector
shape and emits one standard Param/CustomAttribute marker. Dedicated plus explicit
forms agree; duplicate explicit markers reject. Existing readers need no change.
This is .NET-compatible parameter metadata, not a new instruction or calling convention.

## Validation

- Authored explicit marker, dedicated/explicit deduplication, snapshot roundtrip and
  actual CLR reflection/execution pass. Foreign identity, scalar parameter, duplicate
  explicit markers and malformed return-slot marker reject.
- Raven sample `samples/metadata-forwarding/parameter-array-indexer/Consumer.rvn`
  compiles against System.Runtime1.0 and returns42 in interpreter and native execution.
- Existing authored/global/imported Raven parameter-array consumers also return42
  in both engines (four execution cases per engine).
- Focused interpreter tests:2 pass; native test group:1 pass; API snapshot passes.
- Full Localization is still blocked by RuntimeTypeHandle declaration admission;
  declaration order can expose that before the former indexer blocker. No full-library
  success is claimed. Compiler source, Runtime Contract and default output are unchanged.

## Reproduction

Use the repository .NET SDK environment and copy the rebuilt metadata DLL/PDB into
Raven's driver directory before compilation. Rust checks use CARGO_INCREMENTAL=0.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-parameter-array fresh/authored
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenIndexer.dll samples/metadata-forwarding/parameter-array-indexer/Consumer.rvn
cargo test --test cli_nominal_extended cli_parameter_array
cargo test -p neoclr-codegen --test linking cli_parameter_arrays_execute_natively
python3 scripts/build-api-docs.py --check
```

Refresh matching fixtures before running the Rust checks. No website build is needed
for this metadata writer change; its public behavior is documented in the host API reference.
