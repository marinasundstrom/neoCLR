# Union converter prerequisites

This development sample exercises structural `int | bool` values through generic
Object erasure/reconstruction, then discovers a nominal union's case names,
declaration order, case types and public payload constructor/property metadata.
It does not implement JSON conversion or select a nominal JSON wire format.

Build with a matching development bundle and native compiler:

```sh
python3 scripts/build-native-project.py --project samples/union-introspection/UnionIntrospection.rvnproj \
  --bundle /absolute/path/to/bundle --aot /absolute/path/to/neoclr-codegen \
  --profile http --output target/union-introspection
./target/union-introspection/app
```

The adjacent retention manifest explicitly retains the declaration and case metadata.
Discovery does not execute constructors. Structural Object views expose the active
value's concrete type; retain the declared union type for checked reconstruction.
Nominal union carriers retain their separate identity. `GetUnionCases()` describes
case declarations; generic case definitions remain open. It does not yet bind case
parameters to a constructed generic carrier or deconstruct/reconstruct its active case.
