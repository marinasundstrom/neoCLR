# Integer comparison branches — 2026-11-14

Author-directed extended metadata slice, on neoCLR and Raven unified main.
Supports I4 beq/bne.un/blt/ble/bgt/bge, long and short forms. Existing semantic
comparison + branch IR persists as one long CLI comparison branch when adjacent;
labels prevent fusion. Raven binding, lowering, Runtime Contract settings and
default native/.NET emission are unchanged. No new #Nex extension or runtime opcode.

## Results

- Raven sample: 36 inputs (six relations × six pairs including equality, negatives
  and Int32 extremes) in native and extended output: **72 cases per engine**, all
  passing in interpreter and native arm64 (`runtime.log`, `native.log`).
- Persisted bodies: every Raven method decodes to a direct comparison branch;
  C# declaration snapshots preserve original bytes (`persisted.log`, `report.log`).
- Decoder: 15 tests passed including all six short/long forms, negative offsets,
  malformed targets/truncation. Flow: five tests passed, including 60 direct
  comparison cases, insufficient/mixed operands and existing branch regressions.
  `backedge.log` reruns the comparison test with an additional backward loop.
- Previous Raven branch sample: 48 cases passed in interpreter (included in
  `runtime.log`). Existing native branch evidence remains in the preceding slice.
- C# authoring tests pass all six writer mappings, label barriers, snapshot
  preservation and invalid labels (`metadata.log`). API fingerprint check passed.
- Compiler build passed; compiler source did not change. No website build or
  unrelated full-suite run. Existing Rust dead-code warnings remain in logs.

## Reproduction

Use local .NET 10 and the Xcode SDK/toolchain for Rust native linking. These are
commands from the neoCLR repository; emission needs fresh output paths. Remove
only the named generated fixtures before regenerating.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-comparison-branches-20261114/compiler
dotnet target/cli-comparison-branches-20261114/compiler/rvnc.dll neoclr --extended-cli --library -o tests/fixtures/cli-comparison-branches/Branches.dll samples/metadata-forwarding/ComparisonBranches.rvn
dotnet target/cli-branches-20261114/compiler/rvnc.dll neoclr --library -o tests/fixtures/cli-comparison-branches/native/Branches.dll samples/metadata-forwarding/ComparisonBranches.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-branches target/cli-comparison-branches-20261114/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --comparison-branch-report tests/fixtures/cli-comparison-branches/Branches.dll tests/fixtures/cli-comparison-branches/bodies.json
cargo test --test cil --test cli_branch_flow --test cli_comparison_branches --test cli_branches
cargo test -p neoclr-codegen --test linking raven_comparison_branches
python3 scripts/build-api-docs.py --check
```

The preceding compiler produced the native baseline. Both use the self-contained
host-primitive bootstrap without an explicit core library; no porting-branch merge
or broad source-core qualification is claimed. `provenance.json` records revisions,
fixture/source hashes and both compiler/metadata binaries.

## Limits and compatibility

Unsigned ordering, floating/unordered and reference comparisons, switch and EH
remain gaps. The ordinary global-only scalar importer remains straight-line.
`bne.un` supports I4 inequality here; this does not qualify unordered floating-point
semantics. The signed inverse mappings are valid for I4 and must be reconsidered
when admitting NaN-capable types. No type-system or Object/ValueType changes.

Rust host consumers must handle `Operation::BranchCompare(Comparison, usize)` in
exhaustive matches. Its target is an absolute CIL byte offset. Existing work/state
budgets and CFG validation apply. Execution lowering expands into existing
comparison/branch operations; this slice makes no native performance claim.
