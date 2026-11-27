# Imported init-only setter audit — 2026-11-27

This checkpoint isolates the next persistence gap after complete Signals execution.
It makes no implementation or qualification claim for imported init-only signatures.

## Findings

The public metadata API authors Box<T>.Value with an init-only setter, imports its
constructor/setter/getter into a consumer, and emits an ordinary constructed-owner
MemberRef call. C# reading preserves an exact snapshot. The same provider/consumer
assemblies execute on stock .NET and return 42. This extends the existing local
init-setter comparison; no new metadata feature or initialization semantics is needed.

Both neoCLR engines reject that authored consumer at the shared Rust declaration
reader: `imported constructed init setter is not yet supported`.

A separate unchanged Raven source consumer compiles against its Raven provider and
returns 42 in both engines. However, metadata inspection shows an emission discrepancy:

| Location | Signature bytes | Meaning |
| --- | --- | --- |
| Authored consumer setter MemberRef | 20 01 1F 09 01 13 00 | instance, one argument, required marker, void result, VAR 0 |
| Raven provider setter MethodDef | 20 01 1F 09 01 13 00 | same required marker |
| Raven consumer setter MemberRef | 20 01 01 13 00 | required marker omitted |

Therefore the Raven success does not qualify faithful init-only import persistence.
The current runtime also accepts the missing modifier across assemblies, unlike its
existing local constructed-member mismatch validation. Preserve the existing language
construction restriction and ordinary runtime call behavior; do not add a runtime
initialization state machine. Native Property.init_only explicitly describes this
source-language contract.

NativeMethodSymbol.MethodKind already recognizes NativePropertySymbol.IsInitOnly.
The exact downstream emission cause has not been isolated. Track this as a compiler
emission discrepancy for the agreed integration work; do not claim all compiler import
metadata is absent or weaken the correctly authored provider/writer as a workaround.

## Next bounded implementation

Admit standard imported IsExternalInit return modifiers in the Rust reader, preserving
exact provider/member matching. Validate the corresponding modifier on both sides,
including missing/extra/wrong markers, rather than simply discarding it. Cover generic
and nongeneric owners, malformed modifier controls, and authored execution in both
engines. The C# writer/reader already supports the positive constructed case; assess
its dependency-validation boundary too. Recheck Raven signature preservation separately
from execution. These are intended next actions, not implemented behavior.

## Reproduction

Copy the saved files to target/cli-imported-init-audit-20261127, with Program.cs and
Probe.csproj under probe/. The saved projects retain exact source/core/dependency paths.
Compile Library.rvnproj then Consumer.rvnproj with Raven main's rvnc.dll:
`dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project PROJECT`.
Run `dotnet run --project target/cli-imported-init-audit-20261127/probe --
target/cli-imported-init-audit-20261127` for authored writing, C# snapshot, stock CLR
execution and signature inspection. The inspection requires the Raven outputs first.

Run InitConsumer.dll with InitProvider.dll, or bin/neoclr/ImportedInitConsumer.dll
with bin/neoclr/ImportedInitLibrary.dll, using --module for that provider and full
System.Runtime, --object-root for full System.Runtime, and
--system target/cli-full-core-qualification-20261126/Seed.neoil.
Interpreter uses --execution interpreter --show-result. Native uses --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
Exact inputs/revisions and observations are retained alongside this record.

No compiler source, Runtime Contract, format default or executable API changes.
Full-library compilation, other migration combinations and final handoff remain open.
