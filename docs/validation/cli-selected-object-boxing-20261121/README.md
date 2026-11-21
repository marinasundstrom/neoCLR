# Selected external Object boxing — 2026-11-21

This slice ports the existing explicit Object selection through extended CLI signatures,
casts and boxing. It adds no runtime ancestry exception or metadata stream. Ordinary
CLI opcodes/OBJECT signatures are retained; the selected root's TypeRef provides the
neoCLR scope. No .NET execution of a custom-root core is claimed.

## Diagnosis and contract

The previous no-owner bootstrap sample correctly failed. Supplying an explicit Object
provider exposed writer rejection of its cast and bootstrap scope insertion in boxing.
A test combining a separate ValueType shim and root was correctly rejected by the runtime;
that invalid fixture was replaced, not admitted. The final bounded BoxingCore provider
co-owns Object, ValueType and Character. It is authored by C# and consumed by Raven.
Raven emission also needed to recognize this explicitly selected fieldless abstract
ValueType foundation without bootstrap SpecialType classification. Exact provider,
canonical name, shape and Object ancestry remain checked. .NET codegen is unchanged.

## Validation

- `--extended-boxing-core` authors the provider and a boxed Character consumer, checking
  exactly one Object TypeRef with the selected provider scope.
- Raven `--grapheme-boxing-driver` uses a private matching CLI bootstrap and explicit
  Object/Character selection. Missing selection rejects without publishing output;
  positive compilation preserves the one selected Object scope.
- Both authored and Raven consumers preserve ASCII, combining marks, ZWJ emoji and
  flag graphemes in the interpreter. Selecting the wrong runtime root rejects.
- Native macOS ARM64 executes both original PE pairs through Character text bindings;
  each combining-mark round-trip returns 42. No native re-encoding replaces the PE inputs.
- All 58 extended nominal interpreter tests and 203 C# metadata contract groups pass.
- All 25 existing Raven profile tests passed as the pre-change baseline. The new driver
  regression verifies the changed native emission path; no shared binding code changed.
- API reference fingerprints pass. No guest signatures changed; no website build run.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-boxing-core fresh/core
dotnet run --project <Raven>/tools/NeoClrMetadataProbe -- --grapheme-boxing-driver <matching-driver> <neoclr-root> <fresh-output>
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking imported_grapheme_boxing_with_external_root
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Use repository SDK environments and build Raven with the matching NeoClrMetadataProject.
The driver regression reads the committed BoxingCore fixture; regenerate it with the first
command before intentionally refreshing fixtures. Transient output is under
`target/cli-imported-grapheme-boxing-20261121`.

## Remaining work

BoxingCore is not a complete core: scalar/enum imported stack mapping, general imported
reference casts, generic/nested operands, unresolved declaration cycles and generic
TaskRunWork<T> source-core compilation remain open. A native-core fixture attempt also
confirmed that local Int64 primitive authoring and ordinary Unit's local ValueType base
need broader core qualification; this slice does not claim it. Full class-library builds
and default-format cleanup remain prerequisites for completing the migration goal.
