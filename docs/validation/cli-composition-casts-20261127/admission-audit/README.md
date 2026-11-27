# Remaining source admission cases

Before choosing structural casts, these same-source probes were compiled with
Native and ExtendedCli output against the respective existing full cores. Both
formats rejected `NominalConstructed` and `OpenStructural` with NEOMETA001 at the
generic callable declaration. Both rejected `StructuralCast` with RAV1503 for
union-to-intersection `as`. Logs retain exact diagnostics; project files record
inputs as they existed under target at probe time. These are shared compiler
admission gaps, not evidence that runtime metadata must forbid these contracts.
`NominalConstructed` also compiled for .NET and its executable returned 42.

The succeeding native `StructuralWiden` probe exposed the writer-specific
NEOMETA003 regression fixed in the parent slice. Broader compiler source changes
remain owned by the integration work. Open/nominal constructed bound persistence
still needs independent metadata API qualification; this audit does not mark it done.
