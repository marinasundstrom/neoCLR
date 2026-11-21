# Initialized array factory — 2026-11-21

Author direction retires checked uninitialized capacity and chooses
`Array<T>.Create(length)`. The public factory returns T[] and its source-owned
internal NewArray<T> helper emits standard newarr. CheckedStorage is removed from
the source library. Runtime, extension and sample callers use the factory. Empty
also uses it. The .NET comparison is ordinary zero/default-initialized newarr;
Array<T> is neoCLR's existing nominal array view. No pinning or allocation opcode
extension is introduced. Negative lengths and allocation limits remain terminal.

Raven's explicitly selected bootstrap Array<T>.Create contract maps directly to
newarr; normal calls to source-owned implementations remain managed calls. The old
CheckedStorage intrinsic is no longer recognized. This changes the neoCLR target
mapping, not ordinary .NET code generation or Runtime Contract selection. Rebuild
compiler/core/reference consumers together. The source helper is admitted only in
source-core mode, preserving the existing ownership boundary.

The Raven sample checks untouched Int32/Byte slots, reference null defaults,
alias identity, an empty array and negative-length failure. Both interpreter and
native tests consume the emitted extended CLI artifact. The first fixture needed
public function visibility for interpreter reflective invocation; the final fixture
uses public entries. A sample Length access exposed the already unsupported ldlen
writer path; that is recorded separately, not worked around in the runtime.

Full 263-source core emission advances from array.reserve to optional parameter
metadata on System.Storage.FileText.AppendAllText. Full-core/default-format
qualification remains incomplete. Legacy ReserveArray authoring/runtime operations
and native reservation services still need removal in a subsequent cleanup slice;
this commit removes their class-library producer, not every historical fixture.

The full legacy reference generator currently fails its existing union case-identity
projection; its minimal storage-only mode also lacks Globalization scaffold types.
A bounded --initialized-array-reference projection updates the established reference's
Array<T>.Create member, validates its Int32 binding and removes CheckedStorage if
present. It preserves unrelated declarations without claiming their regeneration.
The matching XML/manual member entry documents the new API; the older native rendered
snapshot remains a documented publication gap.

Validation commands (repository SDK environments; outputs must be fresh):

```sh
dotnet docs/experiments/raven-target/bin/Debug/net11.0/Probe.dll --initialized-array-reference previous/NeoCLR.CoreProbe.dll fresh/ArrayFactoryCore.dll
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference fresh/ArrayFactoryCore.dll --bootstrap-intrinsics -o fresh/RavenArrayFactory.dll samples/metadata-forwarding/initialized-arrays/Consumer.rvn
cargo test --test cli_nominal_extended raven_array_factory
cargo test -p neoclr-codegen --test linking cli_initialized_array_factory
python3 scripts/build-api-docs.py --check
```

Raven focused baseline: 25 NeoClrProfileTests passed. Final interpreter and native
factory tests passed (five entry outcomes each). The source-core full-build diagnostic
is retained alongside this report. No website build or broad default-format claim.
