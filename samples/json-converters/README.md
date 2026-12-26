# JSON converter foundation

This sample registers `ProductCodeConverter` through `JsonSerializerOptions` and
round-trips a `Catalog` containing a property, an array and a string-keyed map,
including awaited serialization/deserialization through MemoryStream.
The converter uses `JsonReadMappingError.FromReader` for its string accessor
and `JsonWriteMappingError.FromWriter` for output. An empty product code returns
an explicit `ConverterFailure` carrying the converter's diagnostic.
`Main.rvn` also registers `JsonStringEnumConverter<Availability>` and verifies that
`"available"` reads without case sensitivity and writes as `"Available"`.
`ProductCode` has no parameterless constructor: the converter supplies its mapping.

`Attributes.rvn` also demonstrates a type converter attribute and a property converter
attribute without options registration using `[JsonConverter(typeof(MyConverter))]`.
The retention manifest preserves model custom attributes, model properties and
constructors, and converter constructors. Custom parameterless attributes may also
derive from `JsonConverterAttribute` and override `CreateConverter`. The override returns
`Result<JsonConverter, JsonConverterFactoryError>`. Use `ConverterFailure(cause)`
for a custom rejection whose payload the caller should receive.

Build using a matching development bundle containing the JSON slice and the native
generic-base compiler fix and native type-valued attribute metadata:

```sh
python3 scripts/build-native-project.py \
  --project samples/json-converters/JsonConverters.rvnproj \
  --bundle /absolute/path/to/bundle \
  --aot target/debug/neoclr-codegen --profile http \
  --output target/json-converter-sample
target/json-converter-sample/app
```

The host profile supplies the current library's IO dependencies; the sample opens no
listener. Expected output:

```json
{"Featured":"A-1","Codes":["B-2"],"Aliases":{"new":"C-3"}}
```

`Hierarchy.rvn` registers Circle and Label on Shape using JsonDerivedType attributes.
Main reads a tagged circle and writes through the declared Shape contract, preserving
the inherited Name property. Keep the base and derived models in the retention manifest.

Options freeze on first use; copy them to make a different configuration. See the
[API contract](../../api-docs/json-converters.md) for token boundaries, precedence,
owned input, error behavior, provisional output limits and unsupported nullable mapping.

Run the focused suite and sample together with matching compiler/runtime artifacts:

```sh
python3 scripts/validate-json-converters.py --bundle /absolute/path/to/bundle \
  --aot /absolute/path/to/neoclr-codegen --interpreter --output target/json-converter-validation
```

The sample first round-trips `Availability` as a numeric JSON value with default
options, then registers `JsonStringEnumConverter<Availability>` to use names.

`--interpreter` runs the same suite and async sample in native and interpreter modes.
The sample enum deliberately remains internal; numeric reconstruction uses the
checked runtime enum operation rather than ordinary foreign constructor access.
