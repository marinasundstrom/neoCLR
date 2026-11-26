# Imported generic value receivers — 2026-11-27

The importer, writer and runtime resolver previously limited generic nominal method
imports to reference owners. Generic concrete value methods now use the same standard
MemberRef/MethodSpec encoding while preserving managed-address receiver semantics.
The runtime retains exact dependency/revision, owner, arity, substituted signature and
constraint checks; it no longer applies an artificial reference-only generic gate.

The authored fixture initializes Counter(40), invokes Add<Double>(2,42.5) through a
local address, discards the method result and reads Counter.Value. This tests mutation
of original storage rather than just a returned value. A constructed Cell<A>.Pick<B>
forwarder independently binds owner and method parameters. Initializing its imported
constructed local exposed a writer gap: the initialization-token helper now emits a
TypeSpec for constructed imports. Runtime decoding already supports that operand.
The separate RuntimeTypeToken/ldtoken imported-construction restriction remains open.

## Validation

- Public snapshot round-trips exactly; the authored operand reports RequiresManagedReceiver.
- Raw ldloca is present. A binary control replaces it with same-width ldloc; runtime
  decoding rejects passing a value copy to the address-requiring generic instance call.
- Six imported-generic interpreter tests pass, including global, interface, class,
  signature and new value-receiver coverage. Authored Main/Generic and Raven
  GenericValueReceivers.Main return42.
- Five imported-generic native tests pass. Both authored entries and Raven Main
  return42 natively as well. The API snapshot check passes.

Raven compilation uses the saved full-core project and explicit Runtime Contract.
Executable tests use the selected minimal System.Runtime1 core shared with the provider.
No Raven source, Runtime Contract configuration, opcode or default output change.
This does not establish full implementation-library execution. Existing dead-code
warnings remain; no unrelated website build is required.

## Reproduction

Use the repository SDK environment, matching metadata DLL/PDB in Raven's driver, and
CARGO_INCREMENTAL=0. Refresh fixture outputs before running the Rust tests.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-value-receivers target/cli-generic-value-receivers-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-generic-value-receivers-20261127/RavenGenericValues.rvnproj
cargo test --test cli_nominal_extended imported_generic_
cargo test -p neoclr-codegen --test linking imported_generic_
python3 scripts/build-api-docs.py --check
```

Remaining metadata combinations, full-library execution, default-format simplification
and final integration handoff remain open.
