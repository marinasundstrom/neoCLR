# CLI cleanup metadata and normal-exit finally — 2026-11-14

Author clarification: preserve exception-free semantics, focus on metadata and
cleanup. No guest exceptions, Raven try/using policy changes or Panic unwinding.
See [the precise admitted profile](../../design/extended-cli-v1.md#cli-cleanup-metadata-and-normal-exits-2026-11-14).

Results:

- Standard small/fat finally clauses and exact extended snapshot round-trip;
  ordinary/extended C# immutable clause inspection; catch/filter/fault snapshot
  preservation. Twelve producer cases match CLR execution.
- Raven main `3dd4a2a1a` (compiler code `020a7e1d4`), built with the matching metadata
  project: 12 imported-function cases pass in the interpreter and native engine
  (macOS arm64), and the same Raven source passes all 12 cases on .NET.
- Four cleanup contract tests pass, including malformed boundaries, missing
  endfinally, nonempty cleanup stack, illegal protected exits, fault-capable
  instructions, non-executable clause kinds and chained-section inspection.
- 19 decoder tests, four PE tests and three switch regression tests pass.
- API snapshot/source fingerprint check passes; host SDK APIs are manually
  documented and do not change the guest reference assembly. No website build.
- Full C# metadata harness: **185/197**, with the same 12 failure names and messages
  on unchanged `31983005c` in an isolated checkout. These pre-existing generic,
  interface, argument-store, String and fixture-limit failures are not fixed here.
  Both full logs are retained; they are not reported as a passing suite.

`provenance.json` pins compiler/core/fixture hashes. Original fixture generation
and the final regeneration have the same code offsets; PE timestamps/MVIDs can
change between runs. The checked-in fixture bytes are the ones executed by both
engines. The generator uses reserved body space to encode standard clauses; it
is not an authored-EH graph API. Existing runtime IR implements cleanup through
bounded per-leave expansion, with no new native engine operation.

## Reproduction

Use .NET from `/Users/robert/.dotnet`. Native tests used the Xcode macOS 26.2 SDK
and default toolchain. Commands below assume a fresh fixture output path (rvnc
requires a new output file); rebuild producer and consumer together.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/cli-finally-20261114/compiler
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --finally tests/fixtures/cli-finally
dotnet target/cli-finally-20261114/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-finally/Cleanup.dll -o tests/fixtures/cli-finally/Consumer.dll samples/metadata-forwarding/FinallyConsumer.rvn
dotnet target/cli-finally-20261114/compiler/rvnc.dll --output-type classlib --refs tests/fixtures/cli-finally/DotNet.dll -o target/cli-finally-20261114/ConsumerDotNet.dll samples/metadata-forwarding/FinallyConsumer.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --finally-dotnet target/cli-finally-20261114/ConsumerDotNet.dll tests/fixtures/cli-finally/DotNet.dll
cargo test --test cli_finally --test cil --test pe --test cli_switch
cargo test -p neoclr-codegen --test linking raven_finally_imports_execute_natively
python3 scripts/build-api-docs.py --check
```

Raven Runtime Contract options and native default output are unchanged. This
sample qualifies imported CLI cleanup, not Raven emission of EH constructs.
Normal completion runs cleanup exactly once per leave. Nested handlers, handler
branches, calls/division/allocation and exceptional unwinding remain rejected;
host budget termination has no cleanup guarantee. General authored EH editing and
future panic cleanup remain separate tasks.
