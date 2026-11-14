# Literal-null fixtures

`Branches.dll` and `native/Branches.dll` compile the same Raven NullFlows.rvn
sample using extended CLI and native persistence respectively. `flow.dll` is a
C# authored extended image with array locals, calls and default-null returns.
`bodies.json` locates bodies for exact CIL replacement; `cases.json` records the
18 CIL programs and outcomes executed on the CLR before both neoCLR engines.

Regeneration, tested compiler revision, limits and hashes:
`docs/validation/cli-null-flows-20261114/README.md`.
