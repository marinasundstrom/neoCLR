# Structural reference casts (2026-11-27)

This slice persists existing `reference.cast` / `reference.test` composition operands
as ordinary `castclass` (0x74) / `isinst` (0x75) instructions whose tokens reference
union/intersection TypeSpecs. It adds neither nominal carriers nor new instructions.
The runtime keeps its existing structural conformance and exception-free terminal
cast-failure behavior.

## Baseline and comparison

Raven `StructuralWiden.rvn` compiled as Native and returned 42 in interpreter and
native execution before this change. ExtendedCli rejected the same program with
NEOMETA003: `extended reference.cast requires a local class/interface or core Object`.
The sample explicitly annotates the union binding because that conversion is the
behavior under test. The nominal object implements both interfaces.

[ECMA-335](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf),
Partition III, castclass/isinst, admits TypeSpec tokens. The extension is the existing
structural signature, not the opcode. Like .NET, [castclass preserves null](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.castclass?view=net-10.0)
and [isinst returns null on mismatch](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.isinst?view=net-10.0).
Unlike .NET, an invalid cast remains a terminal neoCLR failure, not a catchable exception.

The authored checks exposed another persistence gap: `reference.isnull` becomes
`ldnull; ceq`, but the reader rejected a union on the left. That canonical comparison
(and `cgt.un` against literal null) now lowers to the existing ReferenceIsNull
instruction. General union reference equality remains excluded. Literal-null casts
to composition types preserve null through the existing runtime cast operation.

## Validation

- C# authoring checks require structural TypeSpec operands and exact read/write snapshots.
- Rust `composition_casts_preserve_native_success_null_and_failure_behavior` compares
  six API-authored scenarios in Native and ExtendedCli formats: union widening with
  intersection narrowing/interface dispatch, successful type test, mismatch returning
  null, null cast, null test and terminal cast failure.
- `run.py` recreates these fixtures against the full core and runs both formats in
  both execution engines, plus the Raven union-widening sample in both engines.
- Rust literal-null `cgt.un` mutation controls cover successful, mismatching and null union values.
- API documentation fingerprint check; existing native structural tests remain the
  semantic reference (`tests/structural_compositions.rs`).

Run from the repository root after building the metadata test tool, syncing its
metadata DLL/PDB into Raven's driver directory, and building both Rust executables:

```
python3 docs/validation/cli-composition-casts-20261127/run.py
```

The project retains explicit ExtendedCli selection, full-core reference and the existing
ownership Runtime Contract. No compiler source, target defaults, runtime representation,
core hierarchy or Runtime Contract changes. Results/hashes describe actual tested builds;
compiler discrepancies and full-platform/default-format/handoff gates remain open.
