# Finally-region authoring — 2026-11-15

The public metadata API now authors the existing bounded normal-exit finally
profile. Result remains the explicit recoverable-error contract; no guest exception
or panic-unwinding semantics change. See the [API reference](../../../api-docs/experimental-metadata.md#finally-region-authoring-2026-11-15)
and [design comparison](../../design/extended-cli-v1.md#symbolic-finally-authoring-2026-11-15).

## Results

- **198/198 C# metadata groups pass**, including the previous regression fixes.
- Public-API-authored Run/Choose/Loop functions execute 12 cases on CLR. Leave
  discards a nonempty stack, multiple exits each run cleanup once, and loops retain
  normal control flow. Choose forces a fat EH clause; the other methods use small
  clauses. Writing does not mutate the authored graph; loaded snapshots retain
  exact bytes and expose immutable clauses.
- Tests reject foreign/null/duplicate region boundaries, unmarked boundaries,
  branch/return exits, nonempty cleanup stacks, potentially faulting operations,
  unassigned locals, handler branches, empty handlers and Leave without a region.
  They also check read-only collection and clear-body behavior, plus native-output
  rejection rather than silent loss of cleanup.
- Raven's existing `FinallyConsumer.rvn`, rebuilt with the matching metadata API,
  passes **12 cases in each execution engine**, and the same source passes all 12
  on .NET through a static facade. Both engines also retain the previous 12 raw-EH
  fixture cases. Interpreter suite: four tests; native linking: one selected test.
- The metadata API snapshot fingerprint check passes. Host C# APIs are documented
  manually; guest RavenDoc selection/reference artifacts are unchanged. No website
  build is required for this host API slice.

Native-format writing is explicitly unsupported for authored finally regions.
Extended CLI persistence runs in both engines through the existing lowering path.
One nonnested handler, static nongeneric I4 storage, straight-line non-faulting
cleanup and normal exits are the current bounds. No source try/using emission,
nested/general EH or panic cleanup is qualified. Raven Runtime Contract settings,
`UseExceptionHandling: false`, language semantics and default output are unchanged.

## Reproduction

Use a fresh output path for Raven (which rejects existing output files). Fixture
PE identities/timestamps may vary on regeneration; `provenance.json` pins the bytes
executed in this validation. C# producer code is
`tools/metadata/NeoCLR.Metadata.Experimental.Tests/FinallyAuthoringChecks.cs`;
its executable command doubles as the host API example.

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" -o target/finally-authoring-20261115/compiler
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --finally-authoring tests/fixtures/cli-finally-authored
dotnet target/finally-authoring-20261115/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-finally-authored/Cleanup.dll -o tests/fixtures/cli-finally-authored/Consumer.dll samples/metadata-forwarding/FinallyConsumer.rvn
dotnet target/finally-authoring-20261115/compiler/rvnc.dll --output-type classlib --refs tests/fixtures/cli-finally-authored/DotNet.dll -o target/finally-authoring-20261115/ConsumerDotNet.dll samples/metadata-forwarding/FinallyConsumer.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --finally-dotnet target/finally-authoring-20261115/ConsumerDotNet.dll tests/fixtures/cli-finally-authored/DotNet.dll
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0
cargo test --test cli_finally
cargo test -p neoclr-codegen --test linking raven_finally_imports_execute_natively
python3 scripts/build-api-docs.py --check
```

.NET uses `/Users/robert/.dotnet`; native validation uses macOS arm64, Xcode's default
toolchain and macOS 26.2 SDK. Unaffected dead-code warnings remain in logs. Logs have
trailing whitespace removed. This slice changes authoring/validation and CLI writing;
no runtime instruction or native codegen implementation changes are needed.
