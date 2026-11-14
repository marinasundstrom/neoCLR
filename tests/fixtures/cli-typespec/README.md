# Structural TypeSpec persistence fixture

Development, 2026-11-14. Generate with:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-typespecs tests/fixtures/cli-typespec
```

The C# executable consumer authors nested named tuples, Int32/Boolean unions and
empty-interface intersections using the existing API. Each library function loads
its parameter type token twice, discards the handles, then forwards the argument.
The writer emits ordinary TypeSpec rows pointing to structural #Blob expressions;
identical operands share a row. The reader's TypeSpecification views preserve the
same identity and tuple names as inline signatures. No structural carrier TypeDefs.

Rust tests compare the decoded tokens with inline types, execute all payload cases,
and reject malformed rows, signatures and IL operands. An observer executes the
decoded ldtoken and compares its RuntimeTypeHandle to the existing introspection
descriptor. Native tests execute the same library functions on arm64.

`RavenConsumer.rvn` is an intentional **integration-gap probe**, not a currently
supported executable sample. With Raven main built against the current metadata API:

```sh
NeoClrBundleRoot=/absolute/path/to/bundle dotnet /absolute/path/to/main/rvnc.dll neoclr \
  --project tests/fixtures/cli-typespec/RavenConsumer.rvnproj
```

Binding succeeds, but legacy native emission reports NEOMETA003 requiring extended
output. The compiler's default writer is not migrated in this slice. The existing
[structural-values sample](../../../samples/structural-values/README.md) separately
passes interpreter and native execution with Raven main. See the
[coverage receipt](../../../docs/validation/extended-cli-typespec-20261114/README.md).
