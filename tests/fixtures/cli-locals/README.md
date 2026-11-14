# Extended CLI typed-local fixtures

`local-library.dll` and the mutation report are generated with:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-locals tests/fixtures/cli-locals
```

`TupleConsumer.dll` is actual Raven driver output from
[ForwardLocals.rvn](../../../samples/metadata-forwarding/ForwardLocals.rvn), using
`--extended-cli --library`, the matching native core, and
`tests/fixtures/cli-authoritative/tuple-library.dll`. Tests inspect preserved scalar,
tuple and vector local types, reject malformed signatures/indexes and unassigned
loads, and execute Raven scalar/tuple consumers in both engines.

[Validation and exact hashes](../../../docs/validation/extended-cli-locals-20261114/README.md).
