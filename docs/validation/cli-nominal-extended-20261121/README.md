# Extended CLI root nominal persistence — 2026-11-21

This slice ports the existing ordinary CLI nominal profile into the extended C#
writer/reader, preserving System.Object/System.ValueType ancestry and Raven semantics.
Standard CLI TypeRef, TypeDef, Field, MethodDef and MemberRef rows remain authoritative;
no new nominal type tag or extension feature bit is introduced. Structural signatures
can contain admitted local nominal types without inventing nominal tuple declarations.

## Behavior and validation

- 203/203 C# metadata contract groups pass. The new group authors root Cell/Pair
  declarations, Int32 instance fields, constructors, static reads and a named tuple
  forwarding signature. Snapshot ancestry, value classification and member ownership
  round-trip. The existing ValueType-base group also verifies that an explicitly
  selected foundation assembly is retained instead of replaced by the default core.
  The ordinary CLI version of the nominal probe also returns 42 for
  both class and struct execution on .NET.
- 34 initial focused Rust tests pass across CIL decoding, existing ordinary nominal
  admission, interface inheritance, Self and the new profile. After the compiler
  correction, all three new profile tests pass against the final artifacts (35 distinct
  Rust contract tests including the added tuple execution test).
- Raven ClassMain returns 42 after construction and static field access. StructMain
  creates a value, mutates a copy through ldloca, checks the original is unchanged,
  and reads through the static method's ldarga receiver. Both engines return 42.
- The tuple host creates a Cell reference and Pair value, calls persisted Echo and
  checks the reference is identical and the value payload remains 17 before returning
  42. Both C# and Raven artifacts pass both engines. The host uses existing native IR
  for tuple construction; no extended CLI tuple-construction encoding is claimed.
- Native validation runs two test cases with eight executable invocations: the two
  existing ordinary CLI class/struct paths and three paths for each extended fixture.
  It uses the existing macOS arm64 reference-arena host and explicit selected core.
- Negative metadata tests reject CLASS/VALUETYPE mismatch, unsealed value declarations,
  unsupported static storage flags and out-of-range argument addresses. CIL tests
  cover both short/long address encodings and truncated operands. Existing core
  identity, field ownership and constructor negative tests remain passing.
- API reference snapshot check passes. Existing host API docs and website feature
  status are updated; guest reference signatures are unchanged. No website build.

## Compiler correction found during the port

The original nominal tuple source failed NEOMETA001 before persistence. The source
was semantically valid, but CallableSignature.TryType imposed a primitive-or-tuple-only
filter in addition to its recursive target checks. The author directed fixing gaps
when encountered. The filter is removed: every component now uses existing recursive
admission, while tuple and component capabilities remain required.

Raven's pre-change tuple baseline passes 8 tests; the post-change set passes 10,
including new shared identity/capability rejection coverage and an ordinary .NET
runtime check of nominal tuple forwarding. No binding, syntax, semantic-model API,
Runtime Contract option or default .NET behavior changes. The fix belongs to the
shared compiler; ValueTuple versus structural persistence remains target-owned.
`RejectedNominalTuple.rvn` and `nominal-tuple-before.log` preserve the original failing
repro; the same source shape now compiles as the active NominalContracts.rvn sample.

## Reproduction

From neoCLR, with .NET and native SDK paths configured:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --extended-nominal tests/fixtures/cli-nominal-extended
dotnet build /path/to/Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject=/path/to/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -o /fresh/compiler
dotnet /fresh/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o /fresh/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test cli_nominal_extended --test cli_nominal --test cli_inheritance --test cli_self --test cil
cargo test -p neoclr-codegen --test linking cli_nominal_classes_and_structs_execute_natively
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0
python3 scripts/build-api-docs.py --check
```

Copy fresh RavenNominal.dll into the fixture directory before running Rust tests.
Raven output paths must not exist. C# fixture regeneration changes its MVID, so validate
and record the resulting artifact rather than comparing it to a prior hash.

From Raven:

```sh
dotnet test test/Raven.CodeAnalysis.Tests/Raven.CodeAnalysis.Tests.csproj --filter 'FullyQualifiedName~PortableTupleSignatureTests|FullyQualifiedName~TupleElementNamesAttributeEmissionTests|FullyQualifiedName~StructuralTupleTypeSymbolTests' -p:WarningLevel=0
```

Raven's focused tests target net11.0; the driver qualification targets net10.0.
Both are unified main. The final metadata DLL was refreshed from the final C# test
build in the driver output before compiling the saved Raven fixture. Provenance records the parent revisions, changed compiler
source and actual built/consumed artifacts. The nominal test core is a minimal explicit
Object/ValueType implementation with the exact assembly identity requested by each
artifact; it does not claim full core-library migration. Compiler configuration still
uses the existing explicit `--core-reference` option.

## Remaining profile scope

Nominal storage here is mutable Int32 instance fields; nominal methods are static or
constructors on nongeneric root classes/structs. General instance/virtual members,
class inheritance/interface implementation, richer/readonly/static fields, attributes,
generics and external nominal member imports remain migration work. Address lowering
requires initialized locals and does not admit addresses of existing managed pointers.
These are incomplete persistence paths, not new language rules. The compiler tuple
gap found here is fixed, rather than reclassified as a permanent semantic restriction.
