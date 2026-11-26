# Imported constructed value isinst — 2026-11-27

The prior audit reproduced a writer-only rejection of isinst for imported constructed
ordinary structs. The writer now uses a standard GENERICINST VALUETYPE TypeSpec for
that operand, retaining TypeRef provider identity. Nongeneric imports retain their
TypeRef operand. No runtime implementation, new opcode or metadata extension is needed.

This follows the existing CLI isinst contract: a matching boxed value is returned as
the same Object reference; null and mismatched constructions return null. UnboxAny is
a separate value-copy operation. Existing CLR comparison evidence for these mechanics
is in ../cli-constructed-isinst-20261121/README.md and
../cli-imported-boxes-20261121/README.md; this slice adds their cross-assembly constructed
combination without changing semantics.

## Validation

- Public authoring emits isinst0x75 with a TypeSpec token and round-trips the snapshot.
- Authored Main boxes Payload<Int32>, calls the imported isinst probe and compares the
  returned reference with the original box. Null and Payload<Boolean> mismatch controls
  also return42. Missing-TypeSpec decoding rejects.
- Raven patterns match/unbox Payload<int> and read its Number field; generic mismatch
  and null checks return42. Compilation uses the saved full production core/Runtime
  Contract project; executable fixtures use the selected minimal System.Runtime1 core.
- Both imported and existing local constructed-value interpreter test groups pass.
- Both imported and existing local native test groups pass. All three authored and
  three Raven entries return42 in both engines. API snapshot validation passes.
  Existing dead-code warnings remain.

The provider field is Int32 for both constructed identities, so mismatch tests depend
on generic identity rather than payload layout differences. No compiler source,
Runtime Contract settings, Object/ValueType ancestry or format defaults changed.
Existing enum/primitive/structural admission limits remain. Full-library execution
is not established by this bounded fixture.

## Reproduction

Use the repository SDK environment, matching metadata DLL/PDB in Raven's driver and
CARGO_INCREMENTAL=0. Refresh generated authored/Raven fixture outputs before Rust tests.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-constructed-isinst target/cli-imported-constructed-isinst-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-imported-constructed-isinst-20261127/RavenImportedIsinst.rvnproj
cargo test --test cli_nominal_extended constructed_value_isinst
cargo test -p neoclr-codegen --test linking constructed_value_isinst
python3 scripts/build-api-docs.py --check
```

Full-library compiler discrepancies, remaining metadata combinations, default-format
simplification and the final integration handoff remain open.
