# Borrowed span migration, 2026-12-20

Validated on macOS ARM64 with the Raven main sources committed as `e4b5a17a9`.
Build the net10.0 compiler with `NeoClrMetadataProject` pointing to this
checkout's NeoCLR.Metadata.Experimental project and use the matching
source-owned System.Runtime. Older binaries reference different type identities.

## Compiler and metadata

- Raven main passed 23 tests across ArraySliceTargetTests, SpanTypeSemanticTests,
  SpanCodeGenTests and RangeAndIndexCodeGenTests on net11.0. They cover target
  selection, invalid helper shapes and ordinary .NET span and array behavior.
- Both metadata tool checks passed. Run the experimental metadata test project
  with `--memory-views` and `--extended-memory-views <output>`. The second command
  regenerated the seven memory-view images under tests/fixtures/cli-memory-view-declarations.
  The valid and malformed cases use the new names with unchanged numeric tags.
- Compiling the [field, array, readonly write and conversion probes](../memory-views-20261019/)
  against the new native library produced RAV2811, RAV2812, RAV0131 and RAV1503.
  Both [capture probes](../../../runtime/System.Runtime/test/MemoryLifetimeTests/)
  produced RAV2205. The [boxing probe](../../experiments/memory-object/Borrowed.rvn)
  produced RAV1504.

## Consumers

The [integer consumer](../memory-views-20261019/consumer.rvn) and
[byte-window consumer](../memory-views-20261019/native-memory.rvn) returned
zero under the interpreter. The latter uses the current Result.Failure case.
The [website sample](../../experiments/native-spans/Main.rvn) checks array
ranges, implicit conversions, writable and readonly Slice calls, shared
writes, independent ToArray storage and empty windows. The website excerpt
was rendered from this source. Native execution coverage is limited to the
byte-view profile. General native element support remains open.

The sample printed `spans passed` under the interpreter and as an AOT
executable built with the HTTP profile for the networking-enabled bundle.
The source library rebuild included all 20 assemblies in the API snapshot,
including Neo.Web and the optional PostgreSQL provider. The native reference
render and `python3 scripts/build-api-docs.py --check` passed. The manual
reference covers the ref-like modifier omitted by the renderer.

## Runtime checks

Release tests passed for the memory_views and cryptography integration suites
(10 and 7), runtime memory_view filter (17), cli_nominal_extended memory_view
filter (1), neoclr-codegen library memory_view filter (12) and linking
memory_view filter (1). The latter executes the regenerated extended CLI
declarations natively. See [captured results and hashes](checks.json).
