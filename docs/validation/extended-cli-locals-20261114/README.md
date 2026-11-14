# Extended CLI typed locals — 2026-11-14

Raven companion documentation commit `57d7a1a34`; compiler implementation is
unchanged. neoCLR changes are in the commit containing this receipt.
[Source/artifact hashes](provenance.json). Work uses unified main, with no
porting-branch integration.

## Implemented mapping

Standard StandAloneSig rows hold LOCAL_SIG blobs using the shared bounded type
grammar. Fat method headers reference those rows; ordinary ldloc/stloc instructions
preserve stores and loads. No required #Nex bit, private opcode, new API signature
or type-system change is introduced. C# declaration reading checks signatures and
header tokens, and preserves image bytes. Runtime decoding already supported these
records and validates local index/type/assignment behavior. The new writer admits
up to 256 locals per method and retains its InitLocals-unset policy, requiring
store-before-load through the existing graph verifier. See the
[.NET comparison and limits](../../design/extended-cli-v1.md#typed-local-signatures-2026-11-14).

The actual Raven sample stores an imported nested tuple, reassigns it through a
second call, and returns it. A second function stores/returns Int32. The decoded
consumer contains those local types. Both engines return 84/42 respectively.
The fixture is direct-driver output, not a manually authored consumer. C# tests
also preserve vector locals and immutable snapshots. Malformed LOCAL_SIG headers,
counts, Void elements and invalid method-header signature tokens reject; runtime
tests additionally reject invalid local indexes and uninitialized loads.

## Focused validation

| Command/check | Result |
| --- | --- |
| Previous compiler bundle with the same Raven source | Expected exit 1 / NEOMETA003: [before](cli-locals-before.log) |
| Metadata driver `--extended-locals tests/fixtures/cli-locals` | [Passed](cli-locals-api.log), including graph rejection of unassigned loads |
| Direct `rvnc neoclr --extended-cli --library` | Exit 0 [without diagnostics](cli-locals-raven.log) |
| `cargo test --test cli_extended_locals --test cli_extended_modules` | Five tests [passed](cli-locals-runtime.log) |
| `cargo test -p neoclr-codegen --test linking raven_typed_locals` | One test, two native arm64 execution cases [passed](cli-locals-native.log) |
| Metadata driver `--extended-typespecs /tmp/cli-locals-regression` | Existing structural groups [passed](cli-locals-regression.log) |
| `python3 scripts/build-api-docs.py --check` | [Passed](cli-locals-api-snapshot.log) |

Use the matching SDK via DOTNET_ROOT=/Users/robert/.dotnet and that directory first
on PATH. [Compiler build](cli-locals-compiler.log) uses Raven.Compiler.csproj,
`-f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false`, with
NeoClrMetadataProject pointing at this checkout. Compiler output is in
`target/cli-locals-20261114/compiler`. The direct driver uses the core at
`target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll`,
`--reference tests/fixtures/cli-authoritative/tuple-library.dll`,
`-o tests/fixtures/cli-locals/TupleConsumer.dll`, and
`samples/metadata-forwarding/ForwardLocals.rvn`. The previous bundle for the negative
control is `target/cli-modules-20261114/compiler`. Native tests use XcodeDefault
and MacOSX26.2 SDK.

Raven syntax, binding, inference, assignment semantics, Runtime Contract settings,
.NET backend and default native output selection remain unchanged. C# loaded-body
editing, local debug names/scopes, branches, exception regions, address-taking,
explicit initialization, arithmetic and general application output remain gaps.
This is a bounded persistence extension, not a complete CIL writer. Older C# readers
reject the newly admitted standard table. The existing runtime reader needs no
implementation change for these cases.
