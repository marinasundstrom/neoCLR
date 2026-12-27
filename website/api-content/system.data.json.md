---
uid: N:System.Data.Json
---

> **Preview availability** — This API reference describes the development libraries.

## JSON values and serialization

JsonValue and its object, array and scalar forms represent JSON data. JsonSerializer
provides parsing, writing and supported value mapping. Each operation exposes
the failures its caller can recover from.

See [JSON](/docs/json.html) for supported shapes and limits, and
[error payloads](/docs/json-error-payloads.html) for inspecting failures.
System.Web.Http.Json adds HTTP integration on top of these contracts.

Build nested objects from maps of field names to JSON nodes with `JsonObject.Create`, and
arrays with `JsonArray.Create`. The object factory reports the duplicate property name. The array
factory reports the zero-based index of the first unsupported item. See the [contacts example](/docs/json.html#nested-json-construction-development). The same sample shows how to
[match required phones and capture the rest](/docs/json.html#extracting-phone-numbers-with-patterns).

`JsonObject` implements `Map<string, JsonValue>`. Use `value["name"]`
for an existing field; a missing field causes a terminal Fault. Prefer `Find`
(`Some`/`None`) or `GetProperty` (`JsonMissingPropertyError` with the requested name) when absence is expected. A present
`JsonNull` remains a node, distinct from absence. Keys and pair iteration are shallow,
insertion-ordered snapshots retaining original node references. Mutation still uses
`Add`, which reports the repeated name through `JsonDuplicatePropertyError`.
`JsonObject.Create` returns the same record when its input enumerates a name twice.
`JsonObject` does not implement `MutableMap` yet.

`JsonArray` implements `Sequence<JsonValue>`. Use `array[index]` for
known valid indices, or `GetElement(index)` for a recoverable `JsonIndexError` carrying the supplied index. `JsonObject.GetPropertyAt(index)` returns the property name and value together and uses the same index error.
Negative and past-end indexer accesses cause a terminal Fault. `for` iteration
captures a shallow ordered snapshot: later additions are excluded, while child
nodes remain shared. Count and indexing read the current array. Mutation continues
through `Add(node)`, which appends the original node and returns unit.

Use `node.ToJsonString()` for compact JSON text. For readable output, pass a
`JsonSerializerOptions` with `WriteIndented = true`. The same option is available
on `JsonSerializer.SerializeNode` and `Serialize`, including stream overloads.
[Formatting and limits](/docs/json.html#json-text-and-indentation).

DOM output uses `SerializeNodeToUtf8Bytes` for owned UTF-8 bytes.
Text and byte writes report `JsonWriteLimitError`; stream writes can also return
the original `StreamError`. Object mapping uses `SerializeToUtf8Bytes`. HTTP content and stream serialization use the same bounded UTF-8 writer,
avoiding intermediate document strings. Stream input still parses through text.
See [byte output and ownership](/docs/json.html#utf-8-byte-output-development).


Parsing borrows the source string's UTF-8 bytes and creates owned text
only for string values, names and number lexemes. Escaped tokens still need scratch
storage. DeserializeNode and typed Deserialize also accept `ReadOnlySpan<byte>`;
buffered HTTP content uses these byte overloads without a document string.
Stream deserialization still decodes full text; incremental readers remain future work.
DOM text parsing reports `JsonParseError`. Byte input can also report malformed
UTF-8, and stream input can report the text reader’s failure. Overloads taking
document options identify invalid settings before reading any input.
[DOM parsing errors](/docs/json.html#dom-parsing-errors).

<a id="token-and-converter-foundation-development"></a>

## Token and converter foundation

`JsonNumber.Parse` preserves rejected number text in `JsonInvalidNumberError`.
`AsInt32` distinguishes integer format from overflow. Adding a converter to
frozen options returns `JsonOptionsReadOnlyError`. [Number conversion](/docs/json.html#json-number-conversion)
and [converter registration](/docs/json-converters.html#registering-and-selecting-converters).

Object mapping reports `JsonReadMappingError` or `JsonWriteMappingError`. A
custom converter failure retains its original case and payload in `ConverterFailure`.
[Mapping and I/O errors](/docs/json.html#object-mapping-errors).

Token accessors report the expected and actual token on a mismatch. Integer
conversion also reports format or overflow. Token writes distinguish invalid
writer state and output limits. Only raw number text can fail numeric syntax
validation. [Token API contracts](/docs/json-converters.html#utf8jsonreader).

`Utf8JsonReader` owns a validated complete token sequence; `Utf8JsonWriter` buffers
one validated value. Derive `JsonConverter<T>` and register it through
`JsonSerializerOptions.Converters` for root and nested values. `[JsonConverter(typeof(MyConverter))]`
selects a converter on a type or property. Parameterless custom subclasses of the
nongeneric `JsonConverterAttribute` base can override `CreateConverter`.

See the [complete token/converter contract](/docs/json-converters.html) for precedence,
options freezing, errors, current limits and null-mapping gaps. Automatic structural/nominal union conversion remains future work.

`JsonStringEnumConverter<TEnum>` provides opt-in enum names, flags and
optional integer fallback through serializer options or converter attributes.
See the [converter contract](/docs/json-converters.html) for Int32-backed enum scope
and current naming-policy and union-mapping gaps.

Class polymorphism uses explicit `JsonDerivedType` attributes and a
string `$type` discriminator. Derived payloads retain inherited properties; unknown
types are rejected. Open and closed class hierarchies use the same explicit policy.
Automatic union/family discovery remains separate work.

Enums use numeric JSON by default at roots, properties and typed arrays.
String conversion remains opt-in; numeric input is checked against Int32 bounds.

Converter and hierarchy attributes also execute in the interpreter.
Type-valued attribute metadata preserves its scoped descriptor identity without
executing the attribute constructor during inspection.

`JsonConverter<T>.Read` returns `JsonReadMappingError` on failure and `Write`
returns `JsonWriteMappingError`. Use `FromReader` and `FromWriter` for token
operations or nested mapping, and `ConverterFailure(cause)` for a custom cause.

`JsonConverterAttribute.CreateConverter` returns `JsonConverterFactoryError` on
failure. The read and write mappers preserve its `InvalidOptions`, `Reflection`
and `ConverterFailure` cases and their payloads.
