# Imported structural constraints — 2026-11-27

## Imported structural method bounds (2026-11-27)

Extended CLI structural union/intersection method bounds now admit closed nongeneric
imported reference constituents. GenericParamConstraint still points to a TypeSpec;
its existing 0x51/0x52 composition contains CLASS signatures with TypeRef-coded leaves.
The TypeRef/AssemblyRef retains the dependency identity. No new flag, table or opcode
is introduced. This follows CLI scoping while preserving neoCLR structural semantics;
ordinary .NET cannot interpret the structural signature extensions.

The C# writer/reader retain scoped constituent identities and expected reference
categories. Inspection can retain unresolved references; explicit resolver use checks
provider identity/category, and full linking/verification checks actual definitions,
including intersection extension eligibility. The Rust reader now preserves scoped
reference constituents for that existing validation path. Missing/value providers and
a sealed intersection constituent reject; an unused generic method does not bypass
intersection validation. Authoring imported intersections still requires definition
snapshots, and explicit DeclareClassBase facts remain necessary for host-side class
conformance where required by that existing API.

Raven needs no compiler source change. The source sample separately compiles the
provider, a direct importing caller, and a consumer that declares imported structural
bounds and forwards its generic parameter. Both consumers return 42 in both engines;
a caller supplying Root alone to the intersection is rejected by RAV0320. Synchronize
the matching metadata DLL/PDB beside rvnc. Runtime Contracts, nullable annotations,
ordinary .NET emission and format defaults are unchanged. This is native extended
persistence, not a new temporary carrier encoding.

Constructed/open and mixed nested structural bounds, full implementation-library
compilation, default-output cleanup and final integration handoff remain open.

## Validation and reproduction

- C# authoring verifies both kinds, scoped facade resolution, exact snapshots and value-provider rejection.
- Sixteen constraint-filtered runtime tests pass; the imported_structural filter additionally covers the unused sealed-constituent test (three tests including two overlapping checks).
- The native linking test executes the authored consumer against its provider.
- Raven provider/direct caller/generic forwarder compile against full extended core; both callers return 42 in interpreter and JIT. Invalid.rvn remains an intentional compile-negative probe.
- API snapshot validation is required; no full-suite, website-build or performance claim.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-structural-constraints tests/fixtures/cli-imported-structural-constraints
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended constraint
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended imported_structural
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking imported_structural
python3 docs/validation/cli-structural-imports-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Build the runtime/codegen binaries and sync the matching C# metadata bridge beside
rvnc before running the Raven script. Results and hashes identify the tested artifacts.
