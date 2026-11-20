# Extended CLI interface and Self declarations — 2026-11-20

This ports existing [Self semantics](../../self-types.md), without adding a new type
system rule. Standard TypeDef MethodList ownership and abstract MethodDef flags/RVAs
carry bodyless contracts. Required feature 0x40 admits interface methods and the
owner-bound Self signature code 0x54; SZARRAY recursively carries Self[].

## Reproduction

Build Raven main against the matching metadata project (all paths below are relative
to neoCLR except the explicit Raven/temporary paths):

```sh
dotnet build /path/to/Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject=/path/to/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -o /fresh/compiler
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-self tests/fixtures/cli-self
dotnet /fresh/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-ownership samples/metadata-forwarding/SelfContracts.ownership.json -o /fresh/RavenSelf.dll samples/metadata-forwarding/SelfContracts.rvn
cargo test --test cli_self --test self_types --test cli_callbacks --test cli_typespec --test cli_nominal
cargo test -p neoclr-codegen --test console extended_self_contracts_dispatch_natively
cargo test -p neoclr-codegen --test console raven_binds_and_invokes_callbacks_natively
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0
python3 scripts/build-api-docs.py --check
```

For fixture regeneration, copy fresh RavenSelf.dll to `tests/fixtures/cli-self/`.
Raven output paths must not exist. The ownership manifest selects the existing
RuntimeSelfTypeContract marker in NeoCLR.CoreProbe; no compiler code or option was
added. Direct ordinary .NET execution is not an equivalent Self contract: .NET's
explicit generic TSelf is intentionally different, as recorded in the Self guide.

## Evidence and scope

- C# authoring/readback retains static and instance interface ownership, Self and
  Self[] signatures, canonical SelfTypeInfo declaring-type identity and exact bytes.
  Readers reject stripped feature admission, global Self, mismatched HASTHIS,
  nonabstract methods and abstract declarations with nonzero RVA.
- Raven emits the same contract category with its ordinary existing semantic
  projection. Both C# and Raven artifacts are decoded and supplied to an existing
  native-IR Count implementation and generic Make<T> caller. The persisted contract
  controls substitution and conformance, and its Create implementation returns 42.
  The Raven-emitted Answer method also executes and is checked to return 42.
- Both interpreter and native arm64 execution pass. Native execution uses the
  existing generic Self specialization, managed reference/GC host harness and
  UBSan/bounds checks. Missing and mismatched implementations are rejected.
- 201 C# metadata groups pass, including existing Self contracts. Focused Rust
  suites cover the new encoding and existing Self/CLI/nominal/TypeSpec behavior.
  API snapshot checks pass; guest API/reference assembly is unchanged.
- Callback native tests recheck the shared executable harness after extraction.
  Artifact hashes and source revisions are in `provenance.json`.

The test host deliberately uses existing native IR for implementations and generic
Self calls. This slice does not claim extended CLI implementation-class, generic
method, inherited-interface, property/default-body or callself-body emission.
These remain migration gaps, not changed Raven rules.

## Separate native-engine finding

An initial direct nongeneric CallSelf probe failed native selection with
`unsupported value instruction: CallSelf`. The native linker enters static Self
specialization only when generic declarations are present (`runtime/codegen/src/linking.rs`);
the standalone selection path has a similar gate. The existing documented
static generic-bound route passes. Track and fix the direct-call gap separately;
this metadata declaration slice does not alter dispatch behavior to conceal it.

Nullable-reference annotations remain ordinary custom attributes by the author's
2026-11-20 direction. No new nullability signature or enforcement is introduced.
