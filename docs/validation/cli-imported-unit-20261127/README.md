# Imported unit binding — 2026-11-27

## Contract

An explicitly supplied provider's validated System.Void binding (kind 0x82) now
establishes imported unit storage. VALUETYPE TypeRefs resolve to inhabited runtime
Void; initobj creates its default value. No name-only binding, new feature bit,
compiler source change or Runtime Contract change is introduced. CLI VOID still
means no result. This carries the existing neoCLR unit distinction across assembly
boundaries; it does not add this semantics to ordinary CLR System.Void.

## Validation

- C# `--extended-unit-binding target/cli-imported-unit-20261127`: existing local/CLR
  controls plus imported unit signatures, initobj and exact snapshot round-trip.
- `cargo test --test cli_nominal_extended imported_unit_binding`: imported default
  and local echo return 42; missing provider, wrong assembly and CLASS instead of
  VALUETYPE reject. Echo retains a value result distinct from no-result.
- `cargo test -p neoclr-codegen --test linking imported_unit_binding`: same authored
  consumer returns 42 natively.
- Raven main compiles the saved project against full System.Runtime. Its unit values
  and typeof(unit) check return 42 in both interpreter and native engines. Native
  emits the existing DAM2004 warning. Use the runner arguments from the adjacent
  dependent-signature validation, substituting this RavenImportedUnit.dll.

## Corrected diagnosis and remaining gaps

The previous Signals checkpoint identified the first reported consumer TypeRef as
an admission gap. Further isolation showed that provider loading was actually
stalled by imported System.Void storage. Generic TypeSpec owners still require the
resolved dependency catalog; the attempted preliminary admission change was removed.
Existing imported constructed-method interpreter/native controls pass unchanged.

With unit binding fixed, complete SignalsDemo reaches `empty or duplicate type name`
during program validation in both engines. It is not qualified for execution yet.

A separate authored cross-assembly call to the existing UnitBinding.Unit function
also exposed a linker gap: FunctionImport carries returns=Void but no independent
no-result discriminator, and vm.rs requires candidate.no_result whenever returns is
Void. A value-returning unit import therefore reports `unknown function overload
Unit([])`. This slice qualifies imported types, initialization and local value flows,
not that imported-call contract. Preserve the discriminator in a subsequent slice;
do not collapse inhabited unit into CLI no-result or weaken signature matching.
Full library/default-format/handoff gates remain open.
