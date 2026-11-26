# Boxing a function result projection

`ReturnType<T>` stays open while T is a function-constrained parameter. The sample
casts from object to the projected result, stores it in a local, then returns it as
object. Specialization decides whether this extracts/copies a value or preserves a
reference. `Projector<T>` additionally exercises an owner-scoped parameter.

Main and Owner return 42. Reference verifies aliasing by mutating the restored object.
Null verifies reference null preservation. Mismatch deliberately terminates with
InvalidCast by attempting to extract Boolean from a boxed Int32.

Compile with a matching native-core reference and compiler/metadata build:

```sh
mkdir -p fresh
dotnet path/to/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenProjectedBoxing.dll samples/metadata-forwarding/projected-boxing/Consumer.rvn
```

See [validation](../../../docs/validation/cli-projected-boxing-20261126/README.md).
This is development coverage; it does not qualify full source-core execution.
