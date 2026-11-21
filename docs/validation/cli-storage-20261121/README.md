# Local struct storage persistence — 2026-11-21

Standard ldobj/stobj with local value TypeDef tokens lower to existing typed storage
operations. No engine semantics, extension flag or Raven compiler source changes.
The original/copy fixture returns 42 after replacing 20 with 22 in the original.

## Validation

- 203/203 C# metadata groups pass. Final focused authoring adds a second struct and
  reference class for token-rejection controls; both ordinary and extended images
  execute on .NET and return 42.
- 24 decoder, 13 CLI loader and 24 extended nominal tests pass (61 total). Both
  images run in the interpreter. Invalid/truncated tokens, wrong local types,
  unsupported token categories and incorrect stack operands are rejected.
- The native macOS ARM64 test executes the final C# and Raven images; both return 42.
- Raven compiles without diagnostics. Copy exercises ldobj; field mutation exercises
  existing field storage. Direct stobj coverage comes from the C# fixture. An initial
  self-assignment probe was rejected by existing Raven syntax; that syntax is unchanged.
- API reference/source fingerprint check passes. No website build.

Scope is local record value types and initialized typed managed storage. Primitive
bindings, TypeRef/TypeSpec storage operands, general byref signatures and uninitialized
local provenance remain gaps. The full-core System.SByte declaration guard is unchanged;
reuse the failure recorded in ../cli-properties-20261121/full-core.log rather than
rerunning that unchanged gate. No full-core execution or format-default claim.

## Reproduction and provenance

Base neoCLR 19ab72fac and Raven main 7836dd10b. The reused Raven compiler was built
from 1bd81e786; subsequent Raven commits only changed documentation. Its metadata
DLL was replaced by this slice's build. Compilation uses the source-built 2026-11-14
System.Runtime reference. Execution uses the explicit synthetic core in the test
harness, not direct linking against that source-core image. C# full-suite evidence
precedes the additional negative-control types; final focused authoring and both
engine runs include them. Hashes identify the retained final artifacts.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/storage-authoring
dotnet target/cli-storage-20261121/compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenStructStorage.dll samples/metadata-forwarding/StructStorage.rvn
cargo test --test cli_nominal_extended --test cil --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_struct_storage_executes_natively
python3 scripts/build-api-docs.py --check
```

Use the repository .NET and Xcode SDK/toolchain environment. See
[format contract](../../design/extended-cli-v1.md#local-struct-storage--2026-11-21).
