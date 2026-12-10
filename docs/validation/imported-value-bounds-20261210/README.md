# Imported generic value-owner bounds — 2026-12-10

This metadata-only prerequisite is qualified independently of Neo.Web and task
completion. A local generic value owner could carry a nominal bound, but its
native reference projection refused to import that same constrained owner.
Import admission now permits top-level generic value owners as well as reference
classes. AddBaseTypeConstraint retains the declared nominal class/interface bound;
constructed arguments still must satisfy it.

The .NET/CLR baseline is constrained generic structs. The focused fixture creates
Carrier<T> with an interface constraint, accepts both reference and value types
implementing it, and rejects int in CLR reflection and native metadata import.
It checks preservation of the value-type identity and bound, then emits a consumer
using the constructed imported carrier. Existing constructor-fact and symbolic
constraint controls also pass. No compiler source, encoding or Runtime Contract
option changes; nested owners, generic bounds and interface-owner expansion remain
outside this correction.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --interface-type-constraints
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0 -- --imported-special-constraints
```

[Interface-bound checks](interface-bounds.log), [regression checks](regression.log)
and [source/dependency hashes](hashes.json) identify the tested slice. The host
library is used with unchanged stable Raven-main source 544e0ed8a; Web consumer
and async behavior are qualified in later slices, not claimed by this report.
