# Extended CLI switch validation — 2026-11-14

Author-directed metadata slice based on neoCLR `4d244f728`. Raven unified main
compiler code remains at `020a7e1d4`; companion documentation revision is recorded
in provenance.json. No source-language, Runtime Contract or match-lowering changes.

## Evidence

- C# authoring: standard CLI, extended CLI and native switch output; copied owned
  labels, empty/repeated targets, table-end-relative offsets, backward switch
  targets, snapshot roundtrip, missing/foreign labels. 21 direct CLR outcomes.
- Raven SwitchConsumer.rvn: four exported functions × seven inputs × two matching
  supplier/consumer persistence formats = 56 cases per neoCLR engine. Covers calls,
  locals, conditionals, negative/high indices, zero-based selection, default paths,
  empty/repeated targets and a backward table loop. Native macOS arm64 execution.
- Same Raven source on ordinary .NET: 28 outcomes pass. A static facade exposes
  the same CLI switch bodies because ordinary .NET imports do not decode the
  temporary namespaced-global projection. The facade is test-only.
- Authored native supplier: 21 additional direct cases per engine. Native consumers
  compile against the native supplier; extended consumers against the extended one.
  Native imports pin the supplier identity; the artifacts are not interchangeable.
- Three live null/reference stack cases pass both engines, including repeated
  targets requiring separate reconciliation adapters. Four malformed flows reject
  reference indices, underflow, out-of-body fallthrough and incomplete assignment.
- CLI decoder: 18 tests pass, including truncated/oversized tables, shared offset
  base, negative displacement, non-boundary/out-of-method targets and invalid dead
  bytes. Prior literal-null flow regression: three tests pass.
- Native scalar path: ten inputs match interpreter execution and expected results, with a surviving stack value, empty tables and unsigned fallthrough.
- API source/reference fingerprint check passes. Host API manual/XML contracts
  updated; no guest API changes or website build.

The native interpreter already implemented Switch. This slice completes native
codegen admission, CFG/alias analysis and emission for scalar/value profiles.
Emission uses comparison dispatch, preserving block arguments on all edges. It
makes no jump-table performance claim. The existing Windows stack experiment
remains restricted; Windows execution is not qualified here. Reference cases use
the existing reference-arena test foundation from tests/support/cli_nominal.rs.

## Reproduction

Use DOTNET_ROOT=/Users/robert/.dotnet with that directory first on PATH, and the
XcodeDefault toolchain/MacOSX26.2 SDK for Rust/native commands. Compiler outputs
are in target/cli-switch-20261114/compiler. Remove only generated fixture output
files before regenerating; rvnc requires fresh paths.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-switch-20261114/compiler
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --switch tests/fixtures/cli-switch
dotnet target/cli-switch-20261114/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-switch/Switches.dll -o tests/fixtures/cli-switch/Consumer.dll samples/metadata-forwarding/SwitchConsumer.rvn
dotnet target/cli-switch-20261114/compiler/rvnc.dll neoclr --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-switch/native/Switches.dll -o tests/fixtures/cli-switch/native/Consumer.dll samples/metadata-forwarding/SwitchConsumer.rvn
dotnet target/cli-switch-20261114/compiler/rvnc.dll --output-type classlib --refs tests/fixtures/cli-switch/DotNet.dll -o target/cli-switch-20261114/ConsumerDotNet.dll samples/metadata-forwarding/SwitchConsumer.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --switch-dotnet target/cli-switch-20261114/ConsumerDotNet.dll tests/fixtures/cli-switch/DotNet.dll
cargo test --test cil --test cli_switch --test cli_null_flows
cargo test -p neoclr-codegen --test linking switch
cargo test -p neoclr-codegen --test scalar native_switch
python3 scripts/build-api-docs.py --check
```

Metadata/runtime changes are contained in this commit. Exact compiler, core,
fixture and source hashes are in provenance.json. Logs have trailing whitespace
normalized. Existing unrelated compiler warnings remain visible in logs.

## Semantics and remaining scope

[.NET switch semantics](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.switch?view=net-10.0)
use an I4 index and displacements relative to the complete table's end. Negative
and high indices fall through. Each successor contributes to stack/assignment
verification, and switch fan-out counts against the bounded CFG work budget.
No new execution opcode, #Nex feature flag or type-system change. Public additions
are `cil::Operation::Switch` and host-SDK `OpCode.Switch`/label-array Emit overloads.

EH, broader reference common-supertype joins, nullable signature persistence,
ordinary .NET namespaced-global imports and native jump-table optimization remain
separate gaps. Raven source match lowering is deliberately unchanged; this sample
qualifies real switch bodies through imported functions, not compiler switch
selection for source patterns.
