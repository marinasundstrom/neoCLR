# Bound methods (development)

`Consumer.rvn` binds a static method, an inferred closed generic function, an instance
method, an explicit interface implementation and a virtual method through a base-typed
receiver. Each entry point returns 42; the override differs from its base result (7).

Build the matching Raven compiler with `NeoClrMetadataProject` pointing to the metadata
project, then compile:

```sh
dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/System.Runtime.dll \
  -o /fresh/RavenBoundMethods.dll Consumer.rvn
```

Checked-in fixtures run with `cargo test --test cli_nominal_extended cli_bound_methods`
and `cargo test -p neoclr-codegen --test linking cli_bound_methods`.
See [validation](../../../docs/validation/cli-bound-methods-20261121/README.md).
