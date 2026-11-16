# Structural function metadata qualification — 2026-11-16

The extended CLI producer stores managed structural callables with tag `0x53`,
required feature `0x20`, and a bounded default method signature. No new runtime
callable semantics or Raven compiler behavior is introduced. Raven main imports
simple and nested callable signatures and forwards their existing targets.

## Reproduction

Build Raven main's `src/Raven.Compiler/Raven.Compiler.csproj` for net10.0 with
`UseRavenCoreReference=false` and `NeoClrMetadataProject` pointing to this checkout's
`tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj`.
Use a fresh compiler output directory. Then run (consumer output must be absent):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-functions tests/fixtures/cli-functions
dotnet /path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-functions/Functions.dll -o tests/fixtures/cli-functions/Consumer.dll samples/metadata-forwarding/FunctionConsumer.rvn
cargo test --test cli_functions --test cli_typespec
cargo test -p neoclr-codegen --test console raven_structural_function_imports_execute_natively
dotnet /path/to/rvnc.dll --output-type classlib --refs tests/fixtures/cli-functions/DotNet.dll -o /fresh/ConsumerDotNet.dll samples/metadata-forwarding/FunctionConsumer.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --functions-dotnet /fresh/ConsumerDotNet.dll tests/fixtures/cli-functions/DotNet.dll
python3 scripts/build-api-docs.py --check
```

## Results and limits

- All 199 metadata test groups pass, including public authoring, exact snapshot
  round-trip, FunctionTypeInfo identity, no-result and malformed signature checks.
- Two new interpreter tests and three existing TypeSpec tests pass. Both callback
  shapes preserve behavior and return 42; malformed conventions, arity, void
  parameters and missing feature bits are rejected by C# and Rust readers.
- Native arm64 execution passes for both shapes with managed references,
  reference arena and native GC enabled. The C harness checks result, fault state,
  cleared roots and collection. This is not a scalar-only native profile claim.
- The same Raven source forwards Func delegates on .NET, retaining identity and
  producing 42. The ordinary CLI producer omits structural ldtoken probes because
  ordinary CLI transport cannot express their structural identity.
- API documentation snapshot check passes. No guest API changed; existing host
  metadata APIs have updated XML summaries and manual reference coverage.

The runtime host creates and invokes callables using existing native IR around
Raven's extended CLI forwarding functions. Direct callable binding/invocation in
extended CLI bodies, byref/out, varargs and generic calling conventions remain gaps.
The callable value can retain a managed receiver, so it is intentionally distinct
from CLI FNPTR. No ILSpy loading/decompilation compatibility has been tested.

`provenance.json` records compiler input revisions and artifact hashes. The neoCLR
revision is the parent of this slice, with the committed changes applied. Raven
main needed documentation only; no compiler source modification was required.
