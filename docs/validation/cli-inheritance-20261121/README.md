# Extended CLI local interface inheritance — 2026-11-21

Ports the existing [interface inheritance contract](../../interface-inheritance.md)
using standard InterfaceImpl rows, without changing Raven or runtime semantics.
No new #Nex field/feature or signature code is introduced. Local nongeneric
interfaces retain the existing 0x08 admission; methods/Self retain 0x40.

## Validation

- 202/202 C# metadata groups pass. The new group writes a diamond hierarchy and
  reads the direct edges, transitive introspection closure and unchanged declaration
  ownership. Snapshot bytes round-trip exactly. Both readers reject invalid owners,
  unsupported TypeRef bases, self-edges, longer cycles and duplicate direct edges.
- 16 focused Rust tests pass: two new persistence tests, three existing persisted
  Self tests and eleven existing interface inheritance semantic tests. A missing
  inherited Copy method fails verification for both C# and Raven fixtures.
- The Raven main compiler, rebuilt with this slice's metadata project, emits the
  same diamond from InheritedSelfContracts.rvn. Both interpreter and native arm64
  execute the C# and Raven fixtures, each returning 42. Native checks use the existing
  managed reference/GC harness with UBSan and bounds instrumentation.
- The ordinary .NET inheritance comparison prints 42, True, 4, 3, unchanged. Existing
  research in the interface inheritance guide is reused; Self itself remains a
  neoCLR extension and has no identical .NET contract.
- API reference snapshot check passes. Existing host APIs receive updated manual
  coverage; there is no new guest API/reference signature and no website build.

## Reproduce

From neoCLR, with the matching .NET SDK and native build environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-inheritance tests/fixtures/cli-inheritance
dotnet build /path/to/Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject=/path/to/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -o /fresh/compiler
dotnet /fresh/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-ownership samples/metadata-forwarding/InheritedSelfContracts.ownership.json -o /fresh/RavenInheritance.dll samples/metadata-forwarding/InheritedSelfContracts.rvn
cargo test --test cli_inheritance --test cli_self --test interface_inheritance
cargo test -p neoclr-codegen --test console extended_inherited_self_contracts_dispatch_natively
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0
dotnet run --project docs/experiments/interface-inheritance-dotnet
python3 scripts/build-api-docs.py --check
```

Raven requires a fresh output path; copy the output into the fixture directory
before executing the Rust probes. The final-fixture and native-final logs recheck the exact saved fixtures after
regenerating the C# image (its MVID is fresh on each write). Original artifact hashes, runtime parent and
Raven compiler revision are recorded in provenance.json. No Raven compiler source
or Runtime Contract configuration behavior changed.

## Limits and interpretation

The native-IR test implementation Count declares only Derived. Its inherited
Factory methods satisfy Self substitution, and the caller names the original
Factory::Create declaration. This proves transitive conformance from persisted
edges; it does not claim that implementation classes or Self dispatch bodies are
already emitted as extended CLI. Raven's persisted Answer method also executes.

Readers bound the graph to 4096 edges, 256 direct bases and paths of 256 definitions.
They preserve original declarations rather than flattening inherited members.
Generic/external base interfaces, class implementations, property/default bodies
and extended CLI generic/Self call bodies remain separate migration gaps. Object/
ValueType ancestry, exception-free execution and nullable-reference custom-attribute
policy are unchanged.
