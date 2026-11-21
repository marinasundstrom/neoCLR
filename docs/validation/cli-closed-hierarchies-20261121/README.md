# Closed hierarchy persistence — 2026-11-21

Required #Nex feature 0x400 appends a counted unique TypeDef-token list after the
memory-view section. Ordinary Abstract/Sealed, Extends and InterfaceImpl stay unchanged.
This ports existing assembly-local direct-child restrictions; open branches remain
extensible. No permits list, instruction or source-language redesign is introduced.
See ../../design/extended-cli-metadata.md for layout, .NET comparison and tradeoffs.

Validation:
- Authored closed class with protected constructor and inherited field returns 42
  on .NET and both neoCLR engines. CLR control tests ordinary inheritance only;
  it does not enforce the neoCLR closure extension.
- Authored closed interface, open derived interface and direct/indirect implementations
  retain IsClosedHierarchy and exact direct-child introspection views. The context
  explicitly supplies a minimal Object/ValueType dependency snapshot.
- Exact immutable snapshot bytes round-trip. The fixture also includes the preceding
  memory-view section to verify composition of optional sections.
- Duplicate tokens, wrong token category, a nonabstract marked class and a missing
  required feature reject in both readers.
- Raven sealed class/interface sample returns 42 in both engines. Unified compiler
  source remains 8b49fc998; the bundle refreshes the metadata DLL. Runtime Contracts
  and source semantics are unchanged.
- Host-authored external modules linked against each decoded fixture reject direct
  extension/implementation of the closed roots, and admit extension of open Child or
  OpenContract. These are shared runtime-linker checks, not newly implemented rules.
- 203 C# metadata contract groups, 88 nominal interpreter tests, the focused native
  test (authored and Raven entry executions), and the API check pass; adjacent logs
  retain the evidence.
- All 263 full-core sources are attempted. First current diagnostic is .Completed<T>
  generic declaration category (nested generic ownership), not a closed-family error.
  First-error order does not establish full-library qualification. Default switch and
  remaining generic/import/body gates stay open.

Reproduce with repository SDK environments and fresh outputs:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-closed-hierarchies fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenClosedHierarchies.dll samples/metadata-forwarding/closed-hierarchies/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_closed_hierarchies
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory and invoke `neoclr --project <copy>`
with the same compiler to repeat full-core admission. No source files were excluded.
