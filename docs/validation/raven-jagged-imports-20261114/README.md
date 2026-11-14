# Raven jagged-array import validation — 2026-11-14

Raven companion commit: `6110a1443` on unified main. neoCLR changes are in the
commit containing this receipt. [Source and artifact hashes](provenance.json).
The porting branch is untouched. This closes the jagged callable-import gap from
[the preceding metadata slice](../extended-cli-arrays-20261114/README.md).

## Contract and scope

Two admission checks excluded vectors whose elements were vectors: Raven's
neoCLR-owned symbol-only callable check and the metadata API's
`AssemblyBuilder.CreateFunctionReference`. Both now recurse into vector elements,
reusing existing mapping and nested ownership/scope checks. The supported contract
remains rank-one, non-fixed arrays at each level. No syntax, .NET backend, Runtime
Contract binding, array semantics, metadata encoding or default-format change occurs.

This uses .NET's established jagged-array model (nested vector types) and the
existing [SZARRAY mapping/research](../../design/extended-cli-v1.md#vector-arrays-2026-11-14).
It removes profile restrictions without inventing a new type category. General
multidimensional/fixed-array import support and arbitrary element-type qualification
remain separate. The public host signature is unchanged; the manual API reference
and XML parameter summary now describe recursive vectors.

## Executed checks

The updated [Raven sample](../../../samples/metadata-forwarding/ForwardArray.rvn)
contains vector and jagged forwarders, built by the actual `rvnc` direct driver.
The checked-in `ArrayConsumer.dll` is that driver output, not probe-generated output.
Both engines execute four cases: direct supplier vector/jagged calls and Raven
vector/jagged calls. Each returns 42. The jagged test replaces a returned outer slot
and reads the original outer reference, detecting a copied outer wrapper.

| Check | Result |
| --- | --- |
| Raven NeoClrProfileTests targeted baseline | 21 passed: [baseline](jagged-baseline.log) |
| New array-import compiler probe before the fix | Expected NEOMETA001 at EchoJagged: [reproduction](jagged-before.log) |
| Metadata driver `--authored-array-references` | [Passed](jagged-api.log): interning, native/extended round-trip, nested generic scope/foreign ownership, Void-element rejection |
| Raven probe `--extended-array-imports <core> <supplier> <sample> <output>` | [Passed](jagged-probe.log): vector/jagged return and parameter shapes, names, namespaces, native default/local jagged identity |
| Direct `rvnc neoclr --extended-cli --library` | Exit 0 [without diagnostics](jagged-cli.log) |
| `cargo test --test cli_arrays` | Three tests [passed](jagged-runtime.log), including four forwarding cases and existing malformed/TypeSpec coverage |
| `cargo test -p neoclr-codegen --test linking extended_cli_array_forwarders` | One test, four native arm64 execution cases [passed](jagged-native.log) |
| Unchanged Raven NeoClrProfileTests, `--no-build --no-restore` | 21 passed again: [profile check](jagged-profiles.log); new emitter behavior is covered by the freshly built probe/driver above |
| Raven touched-file whitespace formatting | [Passed](jagged-format.log) |
| `python3 scripts/build-api-docs.py --check` | [Passed](jagged-api-snapshot.log) |

The broader metadata `--authored-references` command failed **before** changing its
implementation at `AuthoredFunctionReferenceChecks.cs:46`: its GenericInstance
method-reference case expected an ArgumentException that was not thrown.
[Baseline log](jagged-api-baseline.log). That pre-existing method-reference expectation
is outside this function-import fix; the focused authored-array checks pass. This
receipt does not claim that broader group or a full platform suite passes.

## Reproduction

Use the matching SDK with `DOTNET_ROOT=/Users/robert/.dotnet` and its directory first
on PATH. [Compiler build](jagged-compiler.log) uses `Raven.Compiler.csproj -f net10.0`,
`-m:1 --disable-build-servers`, `UseRavenCoreReference=false`, and
`NeoClrMetadataProject` pointing at this checkout. [Probe build](jagged-probe-build.log)
uses the same project reference. Builds were serialized after concurrent attempts
returned incomplete build-failure output; successful logs above are the final builds.

The direct driver command from the [sample README](../../../samples/metadata-forwarding/README.md#vector-arrays)
uses `target/jagged-imports-20261114/compiler/rvnc.dll`, the hashed core at
`target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll`,
`tests/fixtures/cli-arrays/array-library.dll`, and the sample source; output is
`target/jagged-imports-20261114/ArrayConsumer.dll`, copied to the fixture directory.
Native tests use XcodeDefault toolchain and MacOSX26.2 SDK. Earlier historical
validation receipts and their observed failures are preserved unchanged.

A probe assumption that all native-output imports of extended dependencies must
fail was corrected: the existing legacy tuple/composition guard is not universal
for symbol-authored array references. The final probe verifies native default
selection on a local identity function. This slice qualifies extended-to-extended
array calls only, not mixed-format dependency execution.
