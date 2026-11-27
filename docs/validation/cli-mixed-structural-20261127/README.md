# Mixed structural grouping — 2026-11-27

## Mixed structural grouping (2026-11-27)

Extended CLI now preserves closed mixed union/intersection groups already supported
by the native metadata API, such as Root & (First | Second) and (Root & First) | Second.
The existing structural TypeSpec tags recursively encode the groups. There is no
flattening across different operators, distributive rewrite, synthetic definition,
new opcode or feature bit. This reuses the CLI TypeSpec/table envelope; unlike ordinary
.NET nominal constraint lists, interpreting these structural groups requires neoCLR's
existing extension semantics. Intersections still require eligible reference leaves,
including through a nested union; scalar alternatives nested below an intersection
reject. Runtime constraint semantics and both execution engines are unchanged.

API-authored native and extended versions both return 42 in interpreter and JIT.
Exact snapshots retain the opposite-kind child, and tests reject incomplete arguments
and malformed scalar-under-intersection metadata. Previous scalar-union and interface-
intersection authoring regressions also pass.

Raven qualification is incomplete and is recorded without a workaround: source
Root & (First | Second) rejects with RAV0364; (Root & First) | Second rejects with
RAV0103. Importing the authored mixed provider fails in NativeAssemblySymbol.MapView,
which calls CreateIntersectionTypeSymbol; IntersectionTypeSymbol currently requires
nominal interface/extendable-class bounds and rejects the nested union. The checked-in
probes reproduce these failures. They are compiler source/import gaps retained for
the author-directed integration work, not successful Raven consumers. No compiler
source, Runtime Contract, nullable-reference or format-default change is made.

Open structural bounds, nominal constructed bounds, these mixed Raven gaps and the
full-library/default-format/handoff gates remain open. The native/extended comparison
qualifies persistence only, not complete platform or compiler support.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-mixed-structural-constraints tests/fixtures/cli-mixed-structural-constraints
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended mixed_structural
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking mixed_structural
python3 docs/validation/cli-mixed-structural-20261127/run.py
python3 scripts/build-api-docs.py --check
```

The C# generator's optional core-path argument authors the same native and extended
program against full extended System.Runtime. The runner records all three expected
Raven failures before executing both formats in both engines. Existing runtime/codegen
binaries are sufficient because no Rust implementation changed. Sync the matching
metadata DLL/PDB beside rvnc first. The fixture's malformed blob is intentionally
shortened to replace the nested reference union with Int32 | Boolean; the reader must
reject its use beneath an intersection despite the union being independently valid.

Compiler locations: Raven src/Raven.CodeAnalysis.NeoClr/NativeAssemblySymbol.cs MapView
and src/Raven.CodeAnalysis/Symbols/Constructed/IntersectionTypeSymbol.cs constructor.
No compiler fix or successful mixed-source .NET comparison is claimed.
