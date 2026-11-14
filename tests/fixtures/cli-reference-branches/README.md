# Raven reference comparisons

`Branches.dll` and `native/Branches.dll` are extended/native output from
`samples/metadata-forwarding/ReferenceBranches.rvn` using the matching Raven and
metadata changes. The prior backend rejected array equality (see validation).

`flow.dll` is the C# authoring test's mutation template; `bodies.json` records its
method code offset and capacity. Direct CIL tests set code size and maxstack=2,
then replace only body bytes. `--reference-branches OUTPUT` regenerates both.

Reproduction and results: `docs/validation/cli-reference-branches-20261114/`.
