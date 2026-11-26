# Extended property import diagnosis — 2026-11-26

The metadata property/getter associations are present in both full-core formats.
The inspection program uses only the public metadata model/introspection API.
For ArrayList<T>.get_Count, the extended image exposes flags 0x9e6:
public, final, virtual, hidebysig, newslot, specialname. The historical native core
exposes 0x806 (public, specialname). Capacity is nonvirtual in both images
(extended 0x886, native 0x806).

This is intentional CLI encoding: AuthoredMethods.cs adds Virtual | Final | NewSlot
to nonvirtual interface implementations. See Microsoft's
[MethodBase.IsFinal documentation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.methodbase.isfinal):
interface implementations can be virtual and final without being source-overridable.
Do not remove these flags to work around a compiler import gap.

Raven NativeMethodSymbol imports IsVirtual but implements IsFinal as constant false.
LinearMethodBody.SupportedInstanceCall accepts external final methods, but cannot
use that path with the imported symbol. IsClassVirtualSlot excludes property accessors.
Consequently Count reaches the unsupported BoundMemberAccessExpression diagnostic.
This source-level diagnosis is supported by two isolated Raven controls against the
same extended core: Count fails in lowering (NEOMETA001); nonvirtual Capacity passes
lowering and fails later at the distinct writer gap, unsupported extended nominal
signature import (NEOMETA003). Neither probe is qualified as executable.

No compiler source change is made. Preserve this discrepancy for the requested Raven
integration handoff. The metadata work can proceed on imported nominal signatures
and storage without changing CLI flags or Raven source semantics.

## Reproduction

Copy the four Raven files into target/constraint-view-20261126 and run the matching
Raven driver with `neoclr --project` for each project. They use the same full-core
artifact and Runtime Contract as the preceding empty-type-constraints evidence.
Run Program.cs in a net10.0 console project referencing the repository metadata
project, with these arguments, in order:

- target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll
- target/cli-typespec-20261114/bundle/lib/System.Runtime.dll

The older native core is a historical control, not an identical-source encoding
comparison. The diagnosis relies additionally on current writer and compiler source,
and on Count/Capacity controls against the same extended image.
