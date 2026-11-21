# Abstract class and abstract-override persistence — 2026-11-21

Port existing runtime abstract-class semantics using ordinary TypeDef.Abstract and
bodyless MethodDef.Abstract/Virtual flags. New slots retain NewSlot; abstract overrides
reuse the inherited slot. There is no new extension tag or instruction. Interface
Self admission and interface representation remain unchanged.

## Findings and fixes

The first simple abstract hierarchy already ran in both engines. Extending it with
an abstract intermediate override exposed three gaps: detached MethodDefinition
rejected 0x446; ordinary CLI authoring forced NewSlot for every abstract method; native
metadata inspection rejected abstract overrides and then lost the Abstract bit when
projecting snapshot flags. These are corrected while preserving owner/signature checks.
The existing value-override test now permits the detached class declaration and rejects
its attachment to a value owner, instead of rejecting valid flags unconditionally.

Raven's neoCLR adapter selected AddOverride before AddAbstractMethod, dropping
abstractness and producing an empty concrete method. It now emits virtual, abstract
and override declarations through one standard CLI-flag path. This removes mutually
exclusive helper selection for independent flags, directly serving the author's
compiler-simplification objective. No syntax/binding, .NET emission or Runtime Contract
configuration change is needed. Platform-specific slot ownership remains explicit.

The older NativeAssemblyDefinition.CreateReferenceAssembly API still rejects class
inheritance explicitly. That separate projection gap is recorded in the migration
checklist; this slice qualifies native snapshots and extended persistence, not an
inherited-class reference projection.

## Validation

- 203/203 C# metadata contract groups pass. The nominal fixture runs the hierarchy on
  .NET, checks native snapshot abstract/reuse flags, extended snapshot round-trip,
  zero RVA and abstract class flags, and malformed owner/RVA/virtual-flag rejection.
- 11 focused Rust tests pass: extended nominal 6, interface inheritance 2, Self 3.
  They inspect abstract/reuse flags, execute dispatch, and check that shared runtime
  verification rejects construction of an abstract class and direct abstract calls
  with an abstract-specific error.
- One focused native test passes with sixteen executions: C# and Raven seven scalar
  entries plus nominal tuple forwarding. AbstractMain dispatches through ValueSource's
  concrete Calculate method, IntermediateSource's abstract override, and ConcreteSource's
  Read implementation, returning 42.
- Raven VirtualClassDeclarationTests pass in Debug and Release (2 cases), both before
  changes and with the new abstract intermediate regression. The test checks portable
  capability admission, .NET execution and the inherited reflection slot identity.
- A fresh net10.0 compiler build with the changed metadata project succeeds. The final
  Raven fixture is emitted by that build. An initial overlapping driver/test build
  failed to resolve the metadata dependency; a serial restore/build succeeded without
  a project-file workaround. Use sequential SDK builds with different project properties.
- Touched Raven C# files were formatted with dotnet format whitespace --no-restore;
  workspace-load warnings were reported. API snapshot/source fingerprint check passes.
  No website build was needed.

## Reproduction

Use the repository .NET SDK and Xcode SDK environment as in adjacent evidence.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-abstract-20261121/complete-fixture
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet test ../Raven/test/Raven.CodeAnalysis.Tests/Raven.CodeAnalysis.Tests.csproj --filter FullyQualifiedName~VirtualClassDeclarationTests -p:WarningLevel=0
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -o target/cli-abstract-20261121/compiler
dotnet target/cli-abstract-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-abstract-20261121/qualified/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test cli_nominal_extended --test cli_inheritance --test cli_self
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
python3 scripts/build-api-docs.py --check
```

Use a fresh Raven output path, copy fixture DLLs/report into
`tests/fixtures/cli-nominal-extended` before Rust/native tests, and retain the matching
compiler/metadata pair. Provenance records parent commits, changed compiler source
and actual built inputs. Tests reuse the explicit minimal selected Object/ValueType
foundation; this does not claim whole-core migration.

Interface implementations/invocation, generic and external relationships, final
method flags, broader casts/joins and the old reference projection remain gaps.
Existing abstract semantics come from class-dispatch.md and class-semantics.md;
this is a persistence/API port with corresponding .NET execution evidence.
