# Extended CLI callback bodies — 2026-11-20

This slice ports existing structural function binding/invocation to authoritative
CLI bodies. It follows the existing [function contract](../../function-types.md)
and [extended encoding](../../design/extended-cli-v1.md#callback-bodies--2026-11-20).
The compiler source and Raven semantics are unchanged.

## Reproduction

Build Raven main against this checkout's metadata API:

```sh
dotnet build /path/to/Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject=/path/to/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -o /fresh/compiler
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-callbacks tests/fixtures/cli-callbacks
dotnet /fresh/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-functions/Functions.dll -o /fresh/Callbacks.dll samples/metadata-forwarding/CallbackConsumer.rvn
dotnet /fresh/compiler/rvnc.dll --output-type classlib --refs tests/fixtures/cli-functions/DotNet.dll -o /fresh/CallbacksDotNet.dll samples/metadata-forwarding/CallbackConsumer.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --callbacks-dotnet /fresh/CallbacksDotNet.dll tests/fixtures/cli-functions/DotNet.dll
cargo test --test cli_callbacks --test cli_functions --test cli_typespec --test cil --test cli_metadata --test cli_nominal --test function_types
cargo test -p neoclr-codegen --test console raven_binds_and_invokes_callbacks_natively
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0
python3 scripts/build-api-docs.py --check
```

Rust fixture tests consume `tests/fixtures/cli-callbacks/Callbacks.dll`; replace that
file with the fresh compiler output when regenerating. Raven requires absent output
paths. The existing structural-function supplier fixtures remain unchanged.
`provenance.json` records actual compiler inputs and fixture hashes.

## Coverage

- Raven binds local Increment, calls imported Echo, binds imported Echo itself and
  invokes nested function results. Both exported Run methods return 42 in the
  interpreter and native arm64 engine. Binding/invocation live inside Raven-emitted
  extended CLI bodies; the host only enters exported methods.
- The same Raven source returns 42 on .NET using ordinary Func transport.
- Public C# authoring covers static binding, no-result invocation, typed function
  locals, TypeSpec-owned MemberRefs, exact snapshot writing and ordinary CLI execution.
  Runtime-defined callable members correctly reject MethodDef resolution.
- Rust accepts callvirt and call Invoke; rejects signature mismatches, invalid
  targets, escaping ldftn, wrong constructor use, interior branch entries and
  insufficient maxstack. Raw CIL decoder tests cover tokens and truncation.
- Existing native Function tests and adjacent CLI/nominal/TypeSpec suites retain
  their behavior. The old raw-decoder expectation that callvirt is unknown was
  updated: a missing operand is now a truncation error, while invalid operands
  remain rejected.
- The native harness uses managed references, reference arena and native GC, checks
  result/fault state, cleared roots and collection, and runs with UBSan/bounds checks.
  It also executes the authored no-result callback case. This is not a scalar-only
  profile qualification.

All 200 C# metadata test groups pass. API snapshot validation passes; no guest API
or reference assembly changed. See recorded test logs for exact test counts.

## Remaining gaps

This ports nongeneric global static bindings. Instance/closure bindings, ldvirtftn,
generic targets, arbitrary method-pointer storage and calli remain unsupported by
this extended CLI profile. These are porting gaps; existing native semantics are
unchanged. Required structural-function feature bit 0x20 is reused; no opcode or
nominal delegate type is added. Tooling must recognize the structural TypeSpec owner;
ILSpy compatibility is not claimed. C# reading validates declarations and preserves
bodies; Rust loading supplies executable validation. Broader migration remains active.
