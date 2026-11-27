# Imported nominal method constraints — 2026-11-27

## Imported nominal method constraints (2026-11-27)

Extended method generic parameters now retain a single nongeneric imported class or
interface bound using the ordinary GenericParamConstraint TypeDefOrRef coded index:
local bounds use TypeDef and external bounds use assembly-scoped TypeRef. No new
signature code or extension flag is introduced. Existing native constraints and Raven
language rules are unchanged; constructed/multiple/structural bounds and imported
bounds on authored declaring-type parameters remain separate migration work.

The C# reader preserves the scoped reference in MethodDefinition.TypeConstraints and
requires reference-category resolution. Its explicit resolver rejects a value type
supplied for an external bound. The Rust reader retains the scoped TypeBound and,
when loading the dependency set, validates the provider's category, arity and class/
interface status. Class bounds still conflict with value-category constraints;
interface bounds can constrain value types. Missing dependencies reject. Descriptive
standalone snapshots do not establish a provider's complete semantics without resolution.

Authored class/interface bounds pass .NET execution, exact snapshots, scoped facade
resolution and interpreter/native execution. Both dependency orders pass. A provider
that changes the expected interface into a value type rejects. A two-assembly Raven
consumer with imported class and interface bounds executes against full extended core
in interpreter and JIT. Compiler source, Runtime Contracts and target defaults are
unchanged. This qualifies method-bound persistence; complete implementation-library
builds and default-format/handoff gates remain open.

## Validation and reproduction

- Before the fix, the fixture wrote native metadata and failed extended export with
  `extended method constraint requires local nongeneric class/interface`.
- After the fix: .NET executes the authored consumer and returns 42; exact extended
  snapshots and explicit TypeReference resolution preserve provider identity.
- Ten constraint-focused nominal tests pass, including both dependency orders,
  invalid value providers, missing providers and existing category/function/local bounds.
- One native backend test executes the authored class/interface-bound consumer on
  macOS ARM64, returning 42. Existing local C# constraint controls pass unchanged.
- Raven provider and consumer compile with full extended System.Runtime and execute
  in interpreter and JIT. No performance or 32-bit backend claim.
- API source/reference fingerprints checked; no website build required.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-constraints target/cli-imported-constraints-20261127/authored
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended constraint
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking imported_nominal_method_constraints
python3 docs/validation/cli-imported-constraints-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Build runtime/codegen binaries and sync matching metadata DLL/PDB into Raven's driver
before the runner. Its SDK/core/seed/JIT paths and artifact hashes are recorded.
Regeneration copies the authored provider/consumer and invalid-provider images into
fixtures. BoundConsumer.neox records native authoring support; execution tests here
use the extended DLL pair, not that native envelope.

The .NET control invokes the global Main by reflection; the extended image's runtime
entry binding is not assumed to be a CLR executable entry point. Facade assertions
use loaded ReferencedType plus an explicit resolver, not authoring-only ImportedType.
The invalid provider is rejected during reference category validation before later
constraint resolution. These were harness corrections, not semantic changes.

Standard GenericParamConstraint/TypeRef mechanics follow .NET; the provider remains
nominal and retains its assembly identity. Native/extended method constraints express
the same requirement. This does not establish full class-library readiness.
