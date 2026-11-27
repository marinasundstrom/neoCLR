# Constructed structural constraints — 2026-11-27

## Constructed structural method bounds (2026-11-27)

Closed reference constructions now persist as constituents of extended union/
intersection method bounds, both local and imported. GenericParamConstraint still
points to the structural TypeSpec; a constructed leaf uses ordinary GENERICINST
(0x15), CLASS (0x12), its TypeDefOrRef-coded definition, argument count and argument
signatures. Existing composition feature bits and scoped identity remain unchanged.
This reuses .NET's construction encoding while retaining neoCLR's structural grouping;
ordinary .NET readers still cannot interpret the structural composition tags.

C# authoring validates closed constituent ownership/scopes, the reader retains generic
arguments in the facade, and the Rust decoder admits closed local/scoped constructions
for existing constraint verification. No new opcode, runtime representation or generic
variance is introduced. The qualification checks that First<Int64> does not satisfy
First<Int32>, rejects value providers and unused sealed intersection constituents,
and preserves the current rejection of open structural bound persistence.

Raven local, importing and generic-forwarding samples compile unchanged against full
extended core and return 42 in both engines. The local source also returns 42 on .NET;
a missing intersection requirement still produces RAV0320. No compiler source,
Runtime Contract, nullable-reference or default-output change. Synchronize the matching
metadata DLL/PDB beside rvnc. This is native extended persistence, not a carrier bridge.

Open and mixed nested structural bounds, nominal constructed-bound paths, full
implementation-library compilation, default-format cleanup and handoff remain open.

## Validation

C# authoring checks local/imported constructions, facade argument retention, exact
snapshots, value-provider resolution and open-bound rejection. Four focused runtime
tests cover scope/order, value/missing providers, invariant argument mismatch and an
unused sealed intersection bound. The native linking test executes the authored pair.
Raven Local/Consumer/Forward each return 42 on both engines; Local also runs on .NET.
Invalid.rvn is an intentional RAV0320 compile-negative probe. Results/hashes record the
actual commands and artifacts; no full-platform or performance qualification is implied.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constructed-structural-constraints tests/fixtures/cli-constructed-structural-constraints
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended constructed_structural
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking constructed_structural
python3 docs/validation/cli-constructed-structural-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Build runtime/codegen and synchronize the matching C# metadata bridge beside rvnc
before running the Raven script. The deliberately mismatched provider changes the
InterfaceImpl TypeSpec argument from Int32 to Int64 while preserving assembly identity
and the consumer's required First<Int32> bound.
