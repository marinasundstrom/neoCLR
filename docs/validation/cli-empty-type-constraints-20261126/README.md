# Empty type-constraint views — 2026-11-26

Extended TypeRow creation left NativeTypeConstraints null unless a GenericParamConstraint
row existed. GenericParameterTypeInfo.GetTypeConstraints interprets null as an unavailable
view, so unconstrained and special-only type parameters threw during System.Data import.
The reader now initializes the collection to empty; declared bounds are appended as
before. No persistence encoding, generic semantics, compiler source or Runtime Contract
change. This aligns with .NET reflection's distinction between special constraint flags
and an empty nominal-bound collection.

Focused C# contracts cover unconstrained class/struct and multi-arity declarations,
special-only requirements with retained flags, and declared class/interface bounds with
retained identities. Existing immutable snapshots and CLR controls pass. Eight relevant
interpreter/decoder tests and six native tests (including Raven consumers) pass, using
the unchanged encoded constraints fixtures. The changed behavior is host introspection.

System.Data now passes the original import gate and reaches JsonConverterCollection.Count,
which reports unsupported BoundMemberAccessExpression. The isolated Property.rvn probe
uses ArrayList<int>.Count. With the extended core, both ExtendedCli and Native output
report that emitter diagnostic. With the previously qualified native core, it advances
to the distinct writer limit on imported generic field storage. Thus the next investigation
is an extended-snapshot import/projection difference; no compiler fix is claimed here.
Dependent-library and default-format qualification remain open.

Commands (repository SDK environment):
```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-declarations /tmp/constraint-view-20261126/generic
dotnet tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll --extended-category-constraints /tmp/constraint-view-20261126/category
dotnet tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll --extended-nominal-constraints /tmp/constraint-view-20261126/nominal
cargo test --test cli_nominal_extended constraints_
cargo test -p neoclr-codegen --test linking constraints_
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-full-core-load-20261126/System.Data.rvnproj
```

Copy matching metadata DLL/PDB into the Raven driver before the compiler checks.
The dependent project is recorded in the preceding full-core-load evidence. To reproduce
the three isolated probes, copy Property.rvn and the three projects to
target/constraint-view-20261126, then invoke neoclr --project on each. Their relative
core paths intentionally refer to the recorded target bundles. No website build:
the manual host API reference records the supported empty-bound behavior.
