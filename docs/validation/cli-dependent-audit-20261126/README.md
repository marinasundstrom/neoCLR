# Dependent-library checkpoint — 2026-11-26

After imported reference/value field qualification, compile the full System.Data and
System.Networking source projects against the previously qualified production extended
System.Runtime. Isolated projects preserve source globs and Runtime Contracts, explicitly
select ExtendedCli, and avoid rebuilding or changing the source projects. Both remain
incomplete; full-library and default-format completion is not established.

- System.Data still fails at JsonValue.rvn's ArrayList.Count access, with the retained
  BoundMemberAccessExpression diagnostic. See the earlier
  [property projection diagnosis](../cli-property-import-20261126/README.md).
- System.Networking fails in SslStream.Close with a symbol-only callable contract error
  for CancellationTokenSource.Dispose. The small Dispose.rvn consumer reproduces this
  without networking code. Cancel.rvn, calling a nonvirtual method on the same owner,
  compiles. Neither parameterized probe is claimed as executable qualification.
- Allocation.rvn passes compiler lowering but reaches a distinct metadata writer gate:
  importing the nongeneric CancellationTokenSource constructor. This is the next
  bounded metadata task, independent of Dispose symbol admission.

## Compiler discrepancy versus persistence work

The inspected full core retains Cancel flags 0x86 and Dispose flags 0x1E6. Dispose
is public/final/virtual/newslot/hidebysig, the ordinary CLI encoding used for its
Disposable interface implementation. The class-library source does not declare it
source-overridable. Do not remove valid CLI flags to work around the compiler.

Raven NativeAssemblySymbol.cs currently implements NativeMethodSymbol.IsFinal as
constant false. Int32Emitter.cs's symbol-only callable eligibility also rejects this
virtual class method shape at the observed call. This is the same category of
projection/admission discrepancy as Count, but it is not evidence that changing
IsFinal alone fixes every gate. The integration owner should address semantic symbol
projection and callable eligibility together, and validate .NET/neoCLR target behavior.
Compiler changes remain assigned to the agreed bootstrapping integration chat;
none are made here and no handoff has occurred.

The Allocation probe identifies a separate writer rejection. Existing imported
constructed-owner constructors are qualified, but the ordinary nongeneric imported
constructor path still rejects this case. Port that path through writer, readers and
both engines with positive and negative provider validation, preserving source behavior.

## Reproduction and evidence limits

Copy the retained Raven probes/projects into target/cli-dependent-audit-20261126.
Run the matching driver with `dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll
neoclr --project <project>`. The full-library projects use absolute repository source
paths; adjust them if relocating the checkout. Compile Inspect.cs as a net10.0 console
with implicit usings and a project reference to the metadata library, passing the
full-core path from the projects. Retained logs contain actual library diagnostics;
probes.json records observed probe exit codes and exact tool/core hashes. The full
library shell probes retained diagnostics rather than individual compiler exit codes.

This audit changes no API or executable behavior and requires no website build.
