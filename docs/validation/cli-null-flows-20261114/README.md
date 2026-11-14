# General literal-null flows — 2026-11-14

Author-directed bounded continuation of extended CLI metadata alignment. Runtime
source is based on neoCLR `fe0de0ab3`, with this commit's changes. Raven unified
main companion: `020a7e1d4` (nullable array local admission). Both targets use the
matching C# metadata project; no changes to Object/ValueType ancestry, Raven
nullability, Runtime Contract settings or default output-format selection.

## Results

- Raven `samples/metadata-forwarding/NullFlows.rvn`: local initialization and
  assignment, calls, conditional expressions and loops. Four functions × four
  input cases × two formats = 32 executions per neoCLR engine. Null and non-null
  inputs, both branch outcomes, zero and one loop iteration. Same source compiled
  for ordinary .NET: 16 executions pass. Two expected RAV0403 suppression warnings.
- Eighteen exact CIL cases run first on the CLR, then on the interpreter and native
  backend: null return/store/dup, null below other call arguments, both merge
  directions, all-null merge, conditional taken-edge adapter and live-stack
  backedge. Non-null results must retain the input allocation's identity.
- Four C# authored defaults run on all three runtimes: return, store, call and
  nested-array return. The destination reference type is materialized correctly.
- Six malformed CIL flows reject, including integer-zero reference returns,
  null in Int32 storage/arguments, null arithmetic, incompatible joins and
  uninitialized declared locals. Existing reference-comparison regression passes.
- C# checks exact ldnull/ret persistence and snapshot roundtrip, and reject an
  attempted fold that would erase observable local initialization.
- `PortableNullableArrayLocalTests`: one focused regression passes; array support
  remains opt-in and ordinary .NET preserves reference identity/null.
- Existing CLI decoder (17 tests), nominal reader (6 tests), reference branch
  (2 tests), and native nominal class/struct execution pass. API source/reference
  fingerprint check passes. No website build or broad platform matrix was run.

Native execution uses macOS arm64 and the existing reference-arena test profile,
with explicit test foundation from `tests/support/cli_nominal.rs`, through
`extended_reference_host`. This is not qualification of every production profile.
`provenance.json` identifies exact fixtures, source and compiler bundle hashes.

## Reproduction

Use the local .NET SDK (`DOTNET_ROOT=/Users/robert/.dotnet`) and Xcode SDK/toolchain
for Rust native linking. Raven compiler requires fresh output paths; remove only
these generated fixture outputs before regeneration.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-null-flows-20261114/compiler
dotnet target/cli-null-flows-20261114/compiler/rvnc.dll neoclr --extended-cli --library -o tests/fixtures/cli-null-flows/Branches.dll samples/metadata-forwarding/NullFlows.rvn
dotnet target/cli-null-flows-20261114/compiler/rvnc.dll neoclr --library -o tests/fixtures/cli-null-flows/native/Branches.dll samples/metadata-forwarding/NullFlows.rvn
dotnet target/cli-null-flows-20261114/compiler/rvnc.dll --output-type classlib -o target/cli-null-flows-20261114/NullDotNet.dll samples/metadata-forwarding/NullFlows.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --null-dotnet target/cli-null-flows-20261114/NullDotNet.dll
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --null-flows tests/fixtures/cli-null-flows
dotnet test ../Raven/test/Raven.CodeAnalysis.Tests/Raven.CodeAnalysis.Tests.csproj --filter FullyQualifiedName~PortableNullableArrayLocalTests -p:WarningLevel=0
cargo test --test cli_null_flows --test cli_reference_branches --test cli_nominal --test cil
cargo test -p neoclr-codegen --test linking null_
cargo test -p neoclr-codegen --test linking ordinary_cli_nominal_classes_and_structs_execute_natively
python3 scripts/build-api-docs.py --check
```

## Scope and findings

The CLI null verification marker adapts to admitted reference consumers and joins;
integer zero and value defaults are not null. Typed null slots and edge adapters
are execution-only; persisted signatures, declared locals and snapshots are intact.
No new runtime opcode, table or extension flag. This follows
[ECMA-335 III.1.8.1.2.3 and III.3.45](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).

Initial validation exposed two bounded implementation issues: Raven rejected
nullable array locals before its existing ABI projection, and native array casts
require known backing storage. The companion fixes local admission; runtime
lowering materializes destination nulls instead of casting. Generated locals,
lowered instructions and CFG work/state are bounded. No performance claim.

Nullable method-signature annotations remain outside extended persistence and are
still rejected. The Raven sample explicitly uses suppression at nonnullable
boundaries to demonstrate runtime flow without claiming annotation persistence.
A direct null-valued conditional-expression arm also remains a separate portable
lowering gap. Different non-null reference common-supertype joins, general object
cgt.un, switch, EH, broader body instructions and reference library profiles remain
unqualified. These are implementation gaps, not alternate language semantics.
