# Nominal method constraint persistence — 2026-11-21

The source-core gate was ErrorExtensions.WithContext's method-level E: Error bound.
The writer now emits standard GenericParamConstraint rows for one local nongeneric
class/interface bound per method parameter. C# and Rust readers attach those rows to
existing method/function constraint views, preserving generic argument enforcement.
No new required feature or instruction is introduced.

Validation:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-bounds fresh/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal-constraints fresh/regression
dotnet matching/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenMethodBounds.dll samples/metadata-forwarding/method-bounds/Consumer.rvn
cargo test --test cli_nominal_extended method_nominal_bound
cargo test --test cli_nominal_extended nominal_type_constraints
cargo test -p neoclr-codegen --test linking cli_method_nominal_bounds
python3 scripts/build-api-docs.py --check
```

Authored metadata checks retain the class/interface TypeConstraints facade, exact
snapshots and invalid-row rejection. Both ordinary and extended images execute on CLR;
MakeGenericMethod rejects unrelated arguments. Runtime tests retain TypeBound constraints,
reject invalid Int32 substitutions and malformed/nil/out-of-range owners or targets.
Two authored entry points and Raven's three class/value-implementer entry points return
42 in both interpreter and native macOS arm64 execution. Existing nominal type-bound
checks remain covered separately. Compiler source and Runtime Contract settings are
unchanged; the driver uses the rebuilt adjacent metadata library.

The initial build also caught an unescaped XML generic name in the prior projection
writer documentation; this slice corrects that comment and rebuilds the metadata project.
Guest API signatures and rendered snapshots remain unchanged; the host manual documents
the existing nominal-bound API's expanded persistence support.

Full-core retry:
`rvnc neoclr --project target/cli-method-bounds-20261121/full-core/full-core.rvnproj`
passes ErrorExtensions.WithContext and reaches
`extended reference.test requires a local class/interface or core Object: System.Object[]`.
Full-core execution and default-format qualification remain open. Multiple, imported,
constructed and structural method bounds remain explicit persistence gaps; they are not
new Raven language restrictions.
