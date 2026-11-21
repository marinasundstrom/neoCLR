# Imported nominal signature emission — 2026-11-21

Baseline neoCLR b02276376 / Raven 6ba74a1de. Raven compiler source under `src`
is unchanged since build 548420ba5 (checked against unified main). A copied compiler
uses the rebuilt metadata DLL; source semantics and Runtime Contract configuration
are unchanged. Checked fixture/compiler hashes are in [sha256.txt](sha256.txt).

## Evidence

- Focused C# authoring emits ordinary TypeRef-backed VALUETYPE parameter/result bytes,
  retains exact provider identity, round-trips snapshot bytes, accepts class imports,
  rejects inconsistent signature tags and rejects a resolved provider with the wrong
  nominal category. Its struct-forwarding assembly also executes on .NET and returns
  field value 42. [Output](authoring.log).
- Existing `--extended-nominal` authoring regression passes, including .NET comparisons.
  [Output](authoring-regression.log).
- The new Raven sample compiles successfully (exit 0, no diagnostic output) using the
  matching metadata library and existing RavenValueBoxes provider. [Log](raven.log).
- `authored_and_raven_imported_values_execute` passes for both persisted consumers.
  The harness constructs Payload(42), forwards it and reads 42. Raven's property is
  read through its public getter, not its private backing field. [Output](interpreter.log).
- `authored_and_raven_imported_values_execute_natively` passes for both pairs through
  actual dependency-set loading and macOS ARM64 emission/execution. [Output](native.log).
- API reference fingerprints pass. Host metadata contracts are covered in the manual
  API reference; no guest signatures, snapshot generation or website build changed.

Facade authoring uses fresh MVIDs per run. The final runtime fixtures were copied
from successful authoring/Raven runs, then both engine checks were rerun against those
exact persisted bytes. The additional final .NET oracle run has its own MVID and does
not replace the validated fixture. XML summaries and removed unused variables do not
change the compiler contract.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-signatures fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/regression
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-nominal-extended/RavenValueBoxes.dll -o fresh/RavenValueForward.dll samples/metadata-forwarding/imported-values/Consumer.rvn
cargo test --test cli_nominal_extended authored_and_raven_imported_values
cargo test -p neoclr-codegen --test linking authored_and_raven_imported_values_execute_natively
python3 scripts/build-api-docs.py --check
```

Use repository .NET/Xcode SDK environments and create output parent directories.

## Remaining scope

Imports are top-level and nongeneric. Standard category tags are signature expectations;
actual declarations remain authoritative. No consumer-side #Nex hints are added.
Imported value opcode operands, explicit Character binding, generic/nested imports,
unresolved cyclic value declarations, full source-core compilation and final format
selection cleanup remain migration gaps. Existing source-core generic and imported
Character isinst failures were not rerun because their admission paths did not change.
