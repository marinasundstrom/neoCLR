# Imported generic interface calls — 2026-11-27

The public importer previously rejected generic instance methods even for abstract
interface contracts. It now admits generic methods on nongeneric interfaces. The
extended writer uses ordinary TypeRef-owned MemberRefs with HASTHIS/GENERIC (0x30)
signatures and MVAR parameter/result types, referenced by MethodSpec at callvirt.
No new extension bit or instruction is needed. Existing local generic interface
qualification supplies the CLR comparison; this slice extends dependency ownership.

Both readers preserve signatures and instantiations. Runtime decoding requires an
explicit provider whose resolved declaration is an interface. Generic arity remains
bounded to32. Resolution preserves identity, revision, parameters, constraints and
substituted return contracts. The existing virtual dispatcher selects implementations.
Generic methods on constructed owners and imported classes remain separate work.

## Validation

- Public authoring fixture writes a provider interface, implementation and factory;
  consumer exercises forwarded open MVAR, direct Double invocation and null receiver.
- Raw assertions check TypeRef-owned MemberRef signature 30 01 01 1e 00 1e 00,
  MemberRef-owned MethodSpecs and open MVAR argument blob; snapshot round-trips exactly.
- C# reader rejects incorrect MethodSpec arity. Runtime rejects incorrect arity and
  bare generic MemberRef calls; a mutated imported return contract fails verification.
- Authored Main and Direct, and Raven ImportedGenericInterface.Main, return42 in both
  interpreter and native engines. Null fails with NullReference in both engines.
- Existing imported generic global interpreter regression passes.
- API documentation snapshot check passes. Existing dead-code warnings remain.

Raven was compiled with the saved project, full production extended core and explicit
Runtime Contract. Executable fixture tests use the selected minimal System.Runtime1
core shared with the authored provider. This qualifies cross-assembly generic interface
calls, not full implementation libraries or production-core execution. No Raven source,
Runtime Contract configuration or default format changed. Compiler admission issues
from the implementation-library audit remain assigned to later integration.

## Reproduction

Use the repository SDK environment and CARGO_INCREMENTAL=0. Copy the matching built
metadata DLL/PDB into Raven's compiler driver directory before compiling the sample.
Refresh fixtures from generated output before running the Rust tests.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-generic-interface target/cli-imported-generic-interface-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-imported-generic-interface-20261127/RavenGenericInterface.rvnproj
cargo test --test cli_nominal_extended imported_generic_interface_calls
cargo test -p neoclr-codegen --test linking imported_generic_interface_calls
cargo test --test cli_nominal_extended imported_generic_global_calls
python3 scripts/build-api-docs.py --check
```

The initial driver invocation omitted `neoclr --project` and correctly lacked the
matching host adapter; the corrected command above compiled successfully. Full-library
execution, remaining metadata combinations, default-format simplification and the final
integration handoff remain open.
