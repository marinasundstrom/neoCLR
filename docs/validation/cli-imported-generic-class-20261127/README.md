# Imported generic class methods — 2026-11-27

Generic methods on imported nongeneric reference classes extend the existing imported
interface/global MethodSpec mapping. Public nonvirtual/final instance contracts and
static methods retain ordinary CLI MemberRef ownership and GENERIC signatures. Both
readers accept MVAR parameter/results and MemberRef-owned MethodSpec. Explicit provider
resolution still establishes nominal reference classification; no name inference or new
metadata extension is introduced. Constructed generic owners, value receivers and the
existing unsupported nonfinal virtual class import cases remain separate gaps.

The typed imported generic operand accepts Call for static/direct nonvirtual invocation
and Callvirt for a reference receiver with a null check. Existing virtual import dispatch
requirements remain. The authoring checks reject static Callvirt and a direct Call of a
reference marked as requiring virtual dispatch. This bounded authoring policy is not a
claim that CLI forbids all direct virtual calls.

## Validation

The authored fixture covers open forwarding, Int32/Double instance calls, static calls,
direct nonvirtual calls, final virtual implementation calls and a null receiver. Raw
checks assert TypeRef-owned MemberRef signatures 0x10/0x30 and open MVAR instantiation;
snapshots round-trip exactly. The malformed fixtures remove MethodSpec or corrupt arity,
and the runtime test mutates an imported return contract. Raven's sample forwards a
generic class instance call.

The focused interpreter group passes all five cases, including the existing global,
interface and signature controls. An initial run exposed that interfaces do not use
the class is_reference_type flag; resolution now explicitly retains both categories.
The native group passes all four tests. Authored Main, Direct, Static, DirectCall and
Final, plus Raven ImportedGenericClass.Main, return42 in both engines; Null fails with
NullReference. The API snapshot check also passes. Existing dead-code warnings remain.
Compilation uses the full
production core and explicit Runtime Contract; executable tests use the selected minimal
System.Runtime1 core with the authored provider. These checks do not qualify full
implementation-library builds. The previously recorded Raven finality/call-admission
issues remain integration work, not changes to provider metadata flags.

## Reproduction

Use the repository SDK environment and CARGO_INCREMENTAL=0. Copy the matching metadata
DLL/PDB to Raven's driver directory; refresh executable fixtures from generated outputs.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-generic-class target/cli-imported-generic-class-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-imported-generic-class-20261127/RavenGenericClass.rvnproj
cargo test --test cli_nominal_extended imported_generic_
cargo test -p neoclr-codegen --test linking imported_generic_
python3 scripts/build-api-docs.py --check
```

No Raven source, Runtime Contract configuration, opcode or default output change.
Remaining import combinations, full-library execution, default-format simplification
and final integration handoff remain open.
