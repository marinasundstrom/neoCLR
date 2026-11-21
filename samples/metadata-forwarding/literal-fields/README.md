# Imported scalar literal fields

The C# metadata test's `--extended-literal-fields <output>` option authors equivalent
providers for the host CLR and neoCLR CLI bootstrap identities. It checks raw .NET
reflection and metadata bit preservation. Copy the bootstrap fixture
`NativeLiteralFields.dll` to the fixture directory when intentionally refreshing it.

`Consumer.rvn` imports Int32, Single NaN and Double infinities through Raven's existing
constant API. `Check` compares its runtime parameter with the imported negative infinity;
`Main` supplies that value and returns 42. Both neoCLR engines execute the emitted image.
NaN payload and negative-zero preservation are checked directly in metadata tests.

```sh
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-literal-fields/NativeLiteralFields.dll -o fresh/RavenLiteralConsumer.dll samples/metadata-forwarding/literal-fields/Consumer.rvn
```

This is literal metadata/constant-import qualification, not mutable static storage or
full-core support. See the [validation record](../../../docs/validation/cli-literal-fields-20261121/README.md).
