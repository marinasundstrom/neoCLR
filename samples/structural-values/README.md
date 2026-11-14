# Structural Value transport

Development sample for `Value.From<T>`, exact type inspection, `TryGet<T>` and
Raven's explicit extraction cast. It round-trips tuples, structural unions,
intersections and nested carriers while preserving object identity. It also checks
that the default carrier represents unit. Intersection packing uses type inference;
explicit intersection generic arguments are not yet qualified.

Build against the matching compiler/runtime/library bundle:

```sh
python3 scripts/build-native-project.py --project samples/structural-values/StructuralValues.rvnproj \
  --bundle /absolute/path/to/bundle --aot /absolute/path/to/neoclr-codegen \
  --profile http --output target/structural-values-sample
```

Running without arguments prints `Structural Value round-trips passed`. Passing an
argument exercises an exact-type failure: a packed `int | bool` cannot be extracted
as `int`, even when its active alternative is int. Extract the union first.

Value is owned transport. It adds neither Object inheritance nor dynamic member
binding. See [the API contract](../../api-docs/value.md).
