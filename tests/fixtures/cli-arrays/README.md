# Extended CLI array fixtures

`array-library.dll` is generated with:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-arrays tests/fixtures/cli-arrays
```

It forwards Int32 vectors, jagged vectors and arrays of named tuples. TypeSpec tokens
reuse standard SZARRAY signatures. `array-report.json` supplies a blob offset for
malformed-input tests. `ArrayConsumer.dll` is actual Raven main output from
[ForwardArray.rvn](../../../samples/metadata-forwarding/ForwardArray.rvn), built with
explicit `--extended-cli` selection against that supplier and the matching metadata
API. See the [sample commands](../../../samples/metadata-forwarding/README.md#vector-arrays)
and [validation/provenance](../../../docs/validation/extended-cli-arrays-20261114/README.md).
Runtime hosts verify the original reference observes mutation after forwarding;
the updated Raven fixture also forwards jagged arrays. Outer-slot mutation is
qualified in [the follow-up receipt](../../../docs/validation/raven-jagged-imports-20261114/README.md).
