# Unsigned comparison branches — 2026-11-14

Author-directed metadata slice on neoCLR and Raven unified main. Adds unsigned
I4 bge.un/bgt.un/ble.un/blt.un in short/long forms and standalone clt.un/cgt.un.
C# and Rust extended metadata paths admit UInt32 signatures using standard
ELEMENT_TYPE_U4, with distinct declaration/storage identity and I4 stack values.
Adjacent comparison/branch fusion stops at labels. No new runtime opcode, #Nex
flag, type semantics, compiler lowering or Runtime Contract configuration.

## Results

- Raven `UnsignedBranches.rvn`: six relations × six pairs × two formats = **72
  cases per engine**, all passed in interpreter and native arm64. Pairs cover zero,
  equality, UInt32.MaxValue, 0x80000000 and 0x7fffffff. Lt exercises a UInt32 local,
  store/load and a UInt32 forwarding call/return (`runtime.log`, `native.log`).
- Actual Raven method bytes contain direct unsigned comparison branches; declaration
  snapshot writing is byte-exact (`runtime.log`, `report.log`). UInt32 parameter,
  return and local types survive both formats (`declarations.log`).
- Decoder: 15 tests; flow: five tests including 100 signed/unsigned comparison
  cases across both operand widths, malformed operands/targets, joins, maxstack,
  initialization and backward control flow (`flow.log`).
- Existing signed Raven comparison tests (72 interpreter cases and persisted bytes)
  and three extended-local regressions passed (`runtime.log`).
- C# writer checks pass all ten comparison branch mappings, label barriers, snapshot
  preservation and invalid labels (`metadata.log`). API fingerprint check passed.
- Compiler build passed. Existing Rust dead-code warnings remain. No compiler source
  changes, website build, broad source-core qualification or full-suite run.

## Reproduction

Run from neoCLR with local .NET SDK and Xcode SDK/toolchain for native Rust linking.
Raven emission requires fresh outputs; remove only the named generated artifacts.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-unsigned-branches-20261114/compiler
dotnet target/cli-unsigned-branches-20261114/compiler/rvnc.dll neoclr --extended-cli --library -o tests/fixtures/cli-unsigned-branches/Branches.dll samples/metadata-forwarding/UnsignedBranches.rvn
dotnet target/cli-comparison-branches-20261114/compiler/rvnc.dll neoclr --library -o tests/fixtures/cli-unsigned-branches/native/Branches.dll samples/metadata-forwarding/UnsignedBranches.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-branches target/cli-unsigned-branches-20261114/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --comparison-branch-report tests/fixtures/cli-unsigned-branches/Branches.dll tests/fixtures/cli-unsigned-branches/bodies.json
cargo test --test cil --test cli_branch_flow
cargo test --test cli_unsigned_branches --test cli_comparison_branches --test cli_extended_locals
cargo test -p neoclr-codegen --test linking raven_unsigned_branches
python3 scripts/build-api-docs.py --check
```

The signature-only assertion was added after the runtime run and passed separately
with `cargo test --test cli_unsigned_branches uint32_declarations`. Both images use
host-primitive bootstrap without an explicit core library. Native baseline uses the
preceding compiler. See `provenance.json` for revisions and binary/source hashes.

## Limits

Floating-point unordered and reference comparisons, switch and EH remain gaps.
Unsigned semantics interpret I4 bits, not floating-point NaNs. Existing scalar
union alternatives remain Int32/Boolean; ordinary global-only scalar loading is
still straight-line. UInt32 arrays/tuples use the generic signature grammar but
are not newly qualified executable consumers here. Raven semantics, .NET defaults,
native output defaults and Object/ValueType ancestry remain unchanged.

Rust host consumers must handle the added unsigned `Comparison` variants and
`Operation::LessUnsigned`/`GreaterUnsigned`. Existing CFG and budget checks apply.
This persistence slice makes no performance claim.
