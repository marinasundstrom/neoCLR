---
title: JSON serialization
---
# JSON serialization

Use a JSON node to inspect individual values or the serializer to map a document to a model.
Serializer options freeze on first use. Copy them to change settings for another operation.
Mapping invokes each conversion once. A nested converter can run before a later member fails
validation. See [converter registration and attributes](json-converters.md) for the callback contract.

[JsonSerializer](xref:System.Data.Json.JsonSerializer) reads and writes JSON values
and maps supported objects and arrays. Use JsonValue for a document tree, or the
typed overloads for nongeneric reference objects, typed arrays and root String,
Int32 or Boolean values.

## Query a JSON literal

Reference the `Raven.Macros.NeoClr` project and import `Raven.Macros.*`.
`json!` constructs a `JsonObject` that you can query with the usual node APIs. Numeric literals are checked during macro expansion. For example, `-0.20e+3` retains that exact spelling in `JsonNumber.Text`. Use `JsonNumber.Parse` for text read at runtime.

```raven
let name = "Ada \"A\""
let count = 2
let contact = json! {
    "name": "$name",
    "visits": [$count, ${count + 1}]
}
let visits = contact.JsonPathSelect("$.visits[1]")!
if contact["name"] is JsonString label && visits[0] is JsonNumber number {
    Console.WriteLine(label.Value)
    Console.WriteLine(number.Text)
}
```

An interpolated string becomes a JSON string, including the quotes in the name. A splice in value position keeps its JSON kind. The indexer reads the name and JSONPath selects the second visit as a number. The sample prints `Ada "A"` and `3`. [Runnable JSON sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/json-macro)

## Object-mapping errors

`JsonReadMappingError` describes conversion from a validated JSON value to a
declared type. Missing properties carry their names. Integer failures carry
`NumberParseError`, and reflection failures retain their original causes.
`JsonWriteMappingError` describes conversion in the other direction, including
duplicate output properties, getter failures and document limits.

| Serializer operation | Recoverable errors |
| --- | --- |
| Read an existing node | `JsonReadMappingError` |
| Read text | Mapping or `JsonParseError` |
| Read UTF-8 bytes | Mapping, `JsonParseError` or `InvalidUtf8Error` |
| Read a stream | Mapping, `JsonParseError` or `TextReadError` |
| Read the current token | Mapping or `JsonTokenMismatchError` |
| Write text or owned bytes | `JsonWriteMappingError` |
| Write a stream | Mapping or the destination's `StreamError` |
| Write into a token writer | Mapping or `JsonWriterStateError` |

Converter callbacks use the same directional errors as object mapping. A converter
can explicitly return `ConverterFailure(cause)` to retain its custom `JsonError`
case and payload. Custom attribute factories can report the same cause during converter selection.
Invalid factory configuration and constructor failures use `InvalidOptions` and
`Reflection`, respectively.
Nested conversions preserve the original failure. `ConverterContract(message)`
reports a callback that returned success with an incompatible value, incorrect
cursor position or incomplete output. [Converter API](json-converters.md).

## JSON number conversion

`JsonNumber.Parse(text) -> Result<JsonNumber, JsonInvalidNumberError>` validates
one complete JSON number and preserves its spelling in `JsonNumber.Text`. For
example, `1e0` is valid, while `01` returns the rejected spelling in
`JsonInvalidNumberError.Text`.

`JsonNumber.AsInt32() -> Result<int, NumberParseError>` converts integer
spellings in the inclusive range −2147483648 through 2147483647. Fractional
and exponent spellings, including `1.0` and `1e0`, return
`NumberParseError.InvalidFormat`. An integer such as `2147483648` returns
`NumberParseError.Overflow`. Object mapping preserves the reason in `JsonReadMappingError.InvalidInteger`.

## JSONPath selection (development)

`JsonValue.JsonPathSelect(path: string) -> Result<Sequence<JsonValue>, JsonPathError>`
queries any node, including a scalar. The receiver is the root (`$`). The
[contacts sample](../samples/json-contacts/Main.rvn) selects the home phone number.

```raven
let homeNumbers = contacts.JsonPathSelect("$[*].Phones[?@.Type == 'Home'].Number")!
```

| Selector | Example | Result |
| --- | --- | --- |
| Member name | `$.Address.City`, `$['a.b']` | Selects exact ordinal names. Bracket names allow either quote and Unicode escapes. |
| Array index | `$[0]`, `$[-1]` | Selects the first or last item. A missing index yields no nodes. |
| Wildcard | `$.*`, `$[*]` | Selects all immediate values, in array order or object insertion order. |
| Slice | `$[1:5:2]`, `$[::-1]` | Selects a range, excluding the stop index. Omitted bounds, negative steps and reversed ranges are supported. A zero step selects nothing. |
| Selector list | `$[2,0,2]` | Applies selectors in written order to each input node and retains repeated locations. |
| Descendant | `$..Number`, `$..['Name','City']` | Applies the selectors at each container, visiting parents before their descendants. |
| Filter | `$[?@.active]`, `$[?@.price < 10]` | Selects children of an array or object. `@` refers to each candidate child. |

Existence tests succeed for present `null` and `false`. A comparison can use
`@` or a singular path of names and indexes on the left and a scalar literal on
the right. The operators are `==`, `!=`, `<`, `<=`, `>` and `>=`. Strings compare
ordinally. Numbers compare as finite binary64 values, with the corresponding
rounding limits. A numeric comparison outside the supported range returns
`JsonPathError.NumberOutOfRange`. Boolean and null values support equality. For a missing
left operand, only `!=` succeeds against a scalar literal.

Results are shallow snapshots containing the original node references. A valid
query that finds nothing succeeds with an empty sequence. A malformed or
unsupported expression returns `JsonPathError.InvalidExpression(message)`, even when an early segment has no
matches. Descendant traversal reports `JsonPathError.CyclicInput` for cyclic graphs and
visits shared nodes once per location. Indexes and slice bounds use the RFC’s
exact integer range of −9007199254740991 through 9007199254740991.

This slice follows [RFC 9535](https://www.rfc-editor.org/rfc/rfc9535.html).
Logical combinations, negation, function extensions and comparisons with a
second query operand remain unsupported.

## DOM writing errors

The same error contract applies to compact and indented output.

| Destination | API | Recoverable failures |
| --- | --- | --- |
| Text | `JsonValue.ToJsonString`, `JsonSerializer.SerializeNode` | `JsonWriteLimitError` |
| Owned UTF-8 bytes | `JsonSerializer.SerializeNodeToUtf8Bytes` | `JsonWriteLimitError` |
| Borrowed output stream | `JsonSerializer.SerializeNode(output, value)` | `JsonWriteLimitError` or the original `StreamError` |

[JsonWriteLimitError](/docs/api/System/Data/Json/JsonWriteLimitError/) carries a
`Message` describing the limit. The writer accepts up to 1,024 encoded bytes,
32 value occurrences, and four nested containers. Escaping and indentation
count toward the byte limit. A cycle reaches the nesting limit. Stream output
is fully encoded before the first write, so a limit failure leaves the
destination untouched. A stream failure can follow a partial write.

Use `SerializeNodeToUtf8Bytes(node, options)` to write the DOM directly.
Use `SerializeToUtf8Bytes(value, options)` for object mapping and configured
converters. At a boundary that already returns `JsonError`, `JsonError.FromWrite`
adapts a DOM write failure to `LimitExceeded` or `Write`.

## UTF-8 byte output (development)

`JsonSerializer.SerializeToUtf8Bytes(value)` and
`SerializeToUtf8Bytes(value, options)` return `Result<byte[], JsonWriteMappingError>` containing
newly owned UTF-8 storage. They accept the same supported objects and JsonValue
nodes as Serialize, with the same mapping errors, 1024-byte output limit, 32-value
limit and maximum container depth of four. Formatting counts toward the byte limit.
Changing a returned array does not change the source node or another result.

HTTP JsonContent creation and OutputStream serialization use this byte writer.
They do not construct a whole-document string or quoted-token strings. Text-returning
Serialize/SerializeNode still produce owned strings because their caller requests text.
Development input parsing borrows the source string’s UTF-8 bytes. Unescaped JSON
strings decode directly into their final owned text; escaped strings use scratch
storage. Numbers retain their original spelling, and boolean/null tokens need no
temporary strings. HTTP byte input uses the borrowed overloads below; stream input still materializes
whole-document text before invoking the parser. Incremental stream parsing remains future work.

Stream APIs validate the complete document before the first write and leave the
stream open without flushing it. An output I/O failure can follow partial output;
both overloads return the original StreamError. A pending write retains
its owned byte array until completion. Shared OutputStream currently accepts an
array and range; the wider Memory signature migration remains separate.

## DOM parsing errors

`JsonSerializer.DeserializeNode` reports the causes reachable for its input.
Stream overloads deliver the result in a task. Each overload that takes
`JsonDocumentOptions` also reports [JsonDocumentOptionsError](/docs/api/System/Data/Json/JsonDocumentOptionsError/),
whose `Message` explains the invalid setting.

| Input | Default options | Caller-supplied options |
| --- | --- | --- |
| Decoded string | `JsonParseError` | `JsonParseError \| JsonDocumentOptionsError` |
| Borrowed UTF-8 | `JsonParseError \| InvalidUtf8Error` | `JsonParseError \| InvalidUtf8Error \| JsonDocumentOptionsError` |
| Input stream | `JsonParseError \| TextReadError` | `JsonParseError \| TextReadError \| JsonDocumentOptionsError` |

[JsonParseError](/docs/api/System/Data/Json/JsonParseError/) distinguishes
`Syntax(message)`, `InvalidNumber`, `DuplicateProperty(name)` and
`DepthExceeded(maxDepth)`. The duplicate name is decoded and the depth is the
effective limit. For streams, malformed UTF-8 is `TextReadError.InvalidUtf8`;
other read failures preserve the text reader's cause. Parsing leaves the
caller's stream open. Typed object reads preserve parsing failures as `JsonParseError`. Converter
boundaries can adapt them with `JsonError.FromParse`.

For byte input, `result is Failure(InvalidUtf8Error)` matches the encoding
error directly. The pattern evaluates to false for malformed JSON in valid
UTF-8 and for successful reads.

## UTF-8 byte input (development)

The native reference includes these synchronous overloads:

```text
DeserializeNode(utf8: ReadOnlySpan<byte>) -> Result<JsonValue, JsonParseError | InvalidUtf8Error>
Deserialize<T>(utf8: ReadOnlySpan<byte>) -> Result<T, JsonReadMappingError | JsonParseError | InvalidUtf8Error>
Deserialize(utf8: ReadOnlySpan<byte>, type: TypeInfo) -> Result<Object, JsonReadMappingError | JsonParseError | InvalidUtf8Error>
```

Only the selected window is read. Input is borrowed for the call and never stored;
returned nodes, property names, strings and number lexemes own their text.
Subsequent changes to the input array do not change a completed result. Mapping
uses the same supported types and errors as the text overloads.

Complete strict UTF-8
validation runs without creating a document string. Malformed UTF-8 returns
`System.Text.InvalidUtf8Error` from the DOM byte reader, even if a JSON syntax error appears
earlier in the bytes. JSON parsing and mapping follow validation. Overlong sequences,
surrogate encodings, truncated sequences and values above U+10FFFF are rejected.
A BOM remains a JSON syntax/number error; it is not stripped. Empty input fails
with `Syntax("Missing value")`; raw NUL is valid UTF-8 but invalid inside a JSON string.

String-backed readonly slices and nonzero array windows are supported. Explicit
byte input does not change String's grapheme indexing or add an incremental JSON
reader. The legacy CLI documentation scaffold omits these three borrowed signatures;
its opaque view types cannot safely project them. This section and the native
JsonSerializer member pages provide their reference.

## JSON text and indentation

`JsonValue.ToJsonString()` returns compact JSON, including quotes and escaping for
string values. Pass [JsonSerializerOptions](xref:System.Data.Json.JsonSerializerOptions)
with `WriteIndented = true` for two-space indentation and LF newlines on every platform.
Empty containers remain `{}` and `[]`; no trailing newline is added.

```raven
func FormatJson(value: JsonValue) -> Result<string, JsonWriteLimitError> {
    let options = JsonSerializerOptions()
    options.WriteIndented = true
    return value.ToJsonString(options)
}
```

`JsonSerializer.SerializeNode(value, options)` and `Serialize(value, options)` use
the same formatting. Their output-stream overloads also accept options and return
Tasks. Options are read when serialization begins. Complete validation precedes
stream writes; the stream remains open. Formatting counts toward the existing
1,024 UTF-8 byte output limit. DOM output reports exceeded limits through `JsonWriteLimitError`.

Use the explicit Node methods for the DOM boundary:

```text
DeserializeNode(text: string) -> Result<JsonValue, JsonParseError>
DeserializeNode(input: InputStream) -> Task<Result<JsonValue, JsonParseError | TextReadError>>
SerializeNode(value: JsonValue) -> Result<string, JsonWriteLimitError>
SerializeNodeToUtf8Bytes(value: JsonValue) -> Result<byte[], JsonWriteLimitError>
SerializeNode(output: OutputStream, value: JsonValue) -> Task<Result<unit, JsonWriteLimitError | StreamError>>
```

Object mapping uses these methods:

```text
Deserialize<T>(text: string) -> Result<T, JsonReadMappingError | JsonParseError>
Deserialize<T>(input: InputStream) -> Task<Result<T, JsonReadMappingError | JsonParseError | TextReadError>>
Deserialize(text: string, type: TypeInfo) -> Result<Object, JsonReadMappingError | JsonParseError>
Deserialize(input: InputStream, type: TypeInfo) -> Task<Result<Object, JsonReadMappingError | JsonParseError | TextReadError>>
Serialize(value: Object) -> Result<string, JsonWriteMappingError>
Serialize(output: OutputStream, value: Object) -> Task<Result<unit, JsonWriteMappingError | StreamError>>
```

Use `JsonSerializer.Deserialize<YourClass>(text)?` for a typed result, or pass
`typeof(YourClass)` to the non-generic read overload. Both use the same mapper and
return the same structured errors, including UnsupportedMapping for unsupported
targets such as unsupported value types and non-string map keys. Object construction requires a
runtime-backed public nongeneric reference class with a public parameterless
constructor. The serializer invokes real constructors/getters/setters through
[runtime reflection](reflection.md); it never writes backing fields directly.
JsonValue inputs to the Object overload still use the DOM codec, including when
held as Object. Prefer SerializeNode when explicitly working with nodes.

<a id="dynamic-json-content-inside-typed-models-development"></a>

## Dynamic JSON content inside typed models

Declare a property or array element as `JsonValue` to retain any JSON kind inside
an otherwise typed model. `JsonObject`, `JsonArray`, `JsonString`, `JsonNumber`,
`JsonBoolean` and `JsonNull` require the matching kind; a mismatch returns
`JsonReadMappingError.TypeMismatch` before constructing the containing model; earlier nested
values may already have been converted. The same rule
applies to root `Deserialize<T>` calls and the TypeInfo overload.

Serialization embeds node content directly. It does not reflect over node members
or quote an object/array as text. Number tokens keep their spelling. JSON null is an
explicit `JsonNull` node; CLR null references remain unsupported. `Object`-typed
properties do not infer JSON node mapping. The complete mixed document shares the
existing depth, occurrence and byte limits, including cycles inside embedded nodes.

The [tested NodeEnvelope sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/native-json/Main.rvn) combines
`JsonValue`, `JsonObject` and `JsonValue[]` properties. Supported lists and maps
can also contain explicitly declared JSON nodes.

## Value-record serialization (development)

`Serialize` also accepts public nongeneric record structs, including read-only
properties and nested class/record properties. For example, a public
`record struct Person(val Name: string, val Age: int)` holding `"Bob"` and `42`
serializes to `{"Name":"Bob","Age":42}`. See the
[tested consumer](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/json-records/Main.rvn).
Native builds must retain property metadata and getters for each model type through
`--reflection-roots`; the test driver demonstrates that configuration.

Getters execute against the boxed value. Mutating getters can change that box;
the original unboxed value remains unchanged. Nested record results are copied into
new boxes and traced normally. The same JSON, errors and quotas apply in interpreter,
JIT and AOT. Empty records serialize as `{}`; fields alone are not JSON properties.

This adds serialization, not constructor mapping for record deserialization.
Deserializing a non-scalar value record returns `UnsupportedMapping` before executing
model constructors. Generic records, automatic union mapping, custom value-record array
or collection elements, nonpublic model types and unsupported scalar properties
remain outside the supported mapper subset. Existing bounds still apply.

## Provisional property rules

- Map String, Int32, Boolean and Int32-backed enum public instance properties, plus nested nongeneric
  reference objects, record structs for serialization, and typed arrays in development, with exact, case-sensitive
  names. No naming policy or attribute support; property order is not promised.
- Declare reflection-mapped response records `public`. A public getter on an internal record returns `AccessDenied` through `JsonWriteMappingError.Reflection`. The [inbox sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization) retains its record properties and custom attributes for JIT execution.
- Serialize public getters, including read-only properties. Deserialize public
  setters; read-only/private setters and static properties are ignored. Fields are ignored.
- Every writable mapped property must be present on input. Unknown JSON fields are
  ignored; duplicate decoded names remain invalid. This strict presence rule differs
  from .NET's default treatment of non-required missing properties.
- Reject CLR null references, unsupported collection families, Optional, unsupported scalars
  and indexers in participating properties. Int32 requires a checked integer token;
  fraction/exponent tokens are not coerced.

Development nested writes require each property value to have its declared runtime
type unless an explicit JsonDerivedType policy, JsonValue declaration or supported
collection interface admits the value. Reads use each declared class and its
public parameterless constructor. Shared children serialize as repeated JSON objects;
deserialization constructs independent instances rather than preserving identity.

Complete JSON syntax is validated first. Mapped values are converted once, then
the containing model is constructed and assigned. Earlier nested conversions can
execute before a later mapping failure. Side effects are not rolled back.
The Reflection error case retains ReflectionError. UnsupportedMapping identifies
unsupported shapes through diagnostic text. Syntax failures retain `JsonParseError`.
Missing properties, type mismatches and integer conversion failures use mapping
errors. Stream failures retain their I/O cause.
Terminal Faults from user accessors/constructors are not wrapped.

<a id="typed-arrays--development"></a>

## Typed arrays

Use `Deserialize<int[]>("[21,22]")` or `Deserialize<ReportPayload[]>(text)` for
root arrays. Array-valued model properties use the same mapper; strings, Int32,
Boolean, Int32-backed enums, supported models and jagged arrays can be elements.
String/Int32/Boolean and enums also work as root values. The non-generic TypeInfo, borrowed stream, JsonContent
and generic HTTP helper paths share this behavior.

Order and empty arrays are preserved. When writing, each array admits at most 31
elements; every object or array consumes a container level and contributes to the
32-value output document bound. Element types retain their declared contract, with
no coercion; explicit hierarchy policies permit polymorphic substitution. Null arrays/elements are rejected; missing writable array properties
remain errors. Rectangular arrays and unsupported scalar elements remain outside
this slice; supported collection elements use the rules below. Shared model elements
serialize repeatedly and deserialize independently. Later element mapping failures may follow construction or conversion of earlier
elements; syntax validation still precedes all model code.

<a id="lists-sequences-and-string-keyed-maps--development"></a>

## Lists, sequences and string-keyed maps

| Declared type | JSON shape | Deserialized implementation |
| --- | --- | --- |
| `Sequence<T>`, `List<T>`, `MutableList<T>`, `ArrayList<T>` | Array | `ArrayList<T>` |
| `Map<string, T>`, `MutableMap<string, T>`, `HashMap<string, T>` | Object | `HashMap<string, T>(StringComparer.Ordinal)` |

These exact built-in families work at roots, properties and recursively as elements.
Supported element types include nested models, arrays, collections and explicit
JSON nodes. Empty collections and sequence order are preserved. Map keys are
case-sensitive UTF-8 strings; writing uses the map's observed key order. Reading
uses ordinal comparison, so a custom comparer is not preserved by a round trip.

Object mapping retains its four-container-level bound even though DOM parsing
supports deeper documents. Serialization retains its 32-value and 1024-byte
output bounds. Invalid later elements can fail after earlier elements have been
constructed. Each occurrence is
constructed independently; shared references are not preserved.

Arbitrary collection implementations, custom construction factories and non-string
keys are unsupported. `Object` element declarations still do not infer JSON nodes.
Custom converters can override these defaults. Inherited properties and explicit
JsonDerivedType class policies are supported; automatic hierarchy discovery, naming
policies remain follow-up work. Closed union contracts are available through converter registration. This is bounded development support, not general .NET serializer
compatibility.

## Streams and limits

Streams are borrowed, left open and not flushed. Reads consume through EOF and may
consume input before failure. Writes validate mapping and the entire encoded document
before touching output; a stream failure can still leave a written prefix. This is
buffered synchronous conversion, not async stream parsing.

DOM reads no longer impose a fixed byte, value-count or per-container entry quota.
Runtime allocation budgets still apply. Stream input is decoded in chunks and
buffered in full; the text reader's existing per-grapheme 64 KiB bound remains.
DOM writes still allow 1024 UTF-8 bytes (including formatting), 32 value occurrences
and four container levels. Object mapping also retains its four-level/32-value
bounds; reference identity and cycles are unsupported. These remaining limits are
development gaps, not intended permanent JSON contracts.

## Document parsing options

[JsonDocumentOptions](xref:System.Data.Json.JsonDocumentOptions) is a value type,
matching the core design of
[System.Text.Json.JsonDocumentOptions](https://learn.microsoft.com/en-us/dotnet/api/system.text.json.jsondocumentoptions?view=net-10.0).
The text, borrowed UTF-8 and asynchronous InputStream DeserializeNode overloads
accept it. Omitting options uses the same defaults:

| Property | Default | Behavior |
| --- | --- | --- |
| AllowTrailingCommas | false | Accept one comma before an array/object closing delimiter when true. |
| CommentHandling | JsonCommentHandling.Disallow | Skip accepts and discards line and block comments. Allow is reserved for future token readers and is rejected by document parsing, as in .NET. |
| MaxDepth | 0 | Zero means 64 nested containers. A positive value overrides this; scalar roots consume no container depth. |

Options are copied for the call. Negative depth, Allow and undefined comment
policies produce `JsonDocumentOptionsError` before input validation or stream
consumption. Exceeding the effective depth produces `DepthExceeded(maxDepth)`.
Repeated decoded names produce `DuplicateProperty(name)`. Generic object
mapping uses strict defaults.

```raven
var options = JsonDocumentOptions()
options.CommentHandling = JsonCommentHandling.Skip
options.AllowTrailingCommas = true
let result = JsonSerializer.DeserializeNode("/* settings */{\"enabled\":true,}", options)
```

Comments are only recognized between tokens, never within strings or token text.
Malformed/truncated comments, double commas, missing values and trailing non-comment
content still fail. [Neo.Configuration.Json](configuration.html) opts into these
settings, adds a 1 MiB input budget, and strips an initial UTF-8 BOM. Direct JSON
parsing continues to reject a BOM. Large strings are decoded on UTF-8 scalar
boundaries, including escaped strings and surrogate pairs.

## HTTP content conversion

[JsonContent](xref:System.Web.Http.Json.JsonContent) in `System.Web.Http.Json`
provides synchronous conversion of buffered request and response bodies.
`Create` and `CreateNode` produce `application/json; charset=utf-8`.

| Operation | Recoverable failures |
| --- | --- |
| `Create(model)`, `context.RespondJson(model)` | `JsonWriteMappingError` |
| `CreateNode(node)` | `JsonWriteLimitError` |
| `ReadNode(content)` | `JsonParseError`, `InvalidUtf8Error`, `JsonContentBufferError` |
| `Read<T>(content)`, `Read(content, type)` | The buffered node failures plus `JsonReadMappingError` |
| `await content.ReadJsonNode()` | `JsonParseError`, `TextReadError`, `JsonContentBufferError` |
| `await content.ReadFromJson<T>()`, `await content.ReadFromJson(type)` | The asynchronous node failures plus `JsonReadMappingError` |

`JsonContentBufferError.Unavailable` means a synchronous read needs buffered
content, or an asynchronous read cannot acquire a one-shot body. Synchronous
reads leave the stream untouched. Memory-backed content lends its selected
window directly. Other buffered byte sequences are copied once per read and
report `SnapshotTooLarge(1024)` if they exceed the copy limit.

Asynchronous reads report malformed UTF-8 consistently as `TextReadError.InvalidUtf8`
for both buffered and streamed input. Cancellation is a task outcome. Explicit converter
and factory rejections keep their original payload inside the directional mapping
error's `ConverterFailure(cause)` case.

## Error payload reference

See [JSON error payloads](json-error-payloads.md) for the case properties and their
value types. Case signatures also appear on the generated JsonError union page.


<a id="generic-http-client-helpers-development"></a>

## Generic HTTP client helpers

Import `System.Web.Http.Json.*` to use
[HttpClientJsonExtensions](xref:System.Web.Http.Json.HttpClientJsonExtensions).
`GetFromJson<T>` sends GET, requires a 2xx response, and reads the model with the
same buffered mapping rules as `JsonContent.Read<T>`. `PostAsJson<T>` serializes a
model before sending and returns `HttpClientResponse`, preserving non-success statuses
and content for the application to inspect. Both accept string or Uri addresses,
with a final `cancellationToken: CancellationToken = default`, and honor BaseUri and DefaultRequestHeaders.

`GetFromJson<T>` composes `HttpError` with the buffered model-read errors in the
table above. An unsuccessful status returns `HttpError.UnsuccessfulStatus` before
decoding the body. `PostAsJson<T>` returns `HttpError | JsonWriteMappingError`.
Serialization completes before the HTTP handler runs. A successful POST returns
the response for the caller to inspect, including non-success statuses.
Cancellation is a task outcome for both verbs.

The managed report sample gets a typed report, posts it back, then reads the
acknowledgement from the response. The application explicitly adapts the two client error alternatives into its
AppError union; single-cause operations retain application-owned converters. The response's Request
property identifies the effective POST, including client default headers.

<a id="dom-collection-views-development"></a>

## Nested JSON construction (development)

`JsonObject.Create(fields: Map<string, JsonValue>)` copies fields in the
map's iteration order. Any implementation of the read-only map interface is
accepted, including a `HashMap` or another `JsonObject`. Changing a source
mapping afterward leaves the new object's fields intact. The values themselves
are shared JSON nodes. If a map enumerates a name twice under ordinal comparison,
the factory returns [JsonDuplicatePropertyError](/docs/api/System/Data/Json/JsonDuplicatePropertyError/).
Its `Name` property retains the repeated name. `JsonObject.Add(name, value)`
returns `Result<unit, JsonDuplicatePropertyError>` and preserves the existing
value on failure. DOM document parsing reports `JsonParseError.DuplicateProperty`
for duplicate names in the input text.

`JsonArray.Create(items: Object?[])` accepts JSON nodes, strings, booleans,
Int32 values and null in input order. For other JSON numbers pass a `JsonNumber`
to preserve the original spelling. To append an existing node, call
`array.Add(node)` directly. It appends the original reference and returns unit.
The factory returns `Result<JsonArray, JsonUnsupportedArrayItemError>`. On failure,
`Index` identifies the first unsupported item, counting from zero. Use `?` to
propagate a nested failure. Neither factory modifies its inputs or exposes a
partial container. Serialization checks the writer's four-container depth limit.

The .NET node constructors also build objects from named nodes and arrays from
items. neoCLR uses its read-only map interface for object input and returns
recoverable construction errors through `Result`.
[.NET JsonObject constructors](https://learn.microsoft.com/dotnet/api/system.text.json.nodes.jsonobject.-ctor)
and [JsonArray constructors](https://learn.microsoft.com/dotnet/api/system.text.json.nodes.jsonarray.-ctor).

The contacts sample uses a top-level array, with each contact's phone numbers
in an ordered array and its address in an object.

A dictionary literal targeting `Map<string, JsonValue>` uses ordinal string keys.
Pass an explicit map to choose its comparer. A duplicate literal key faults
while Raven constructs the map, before `JsonObject.Create` receives it.

```raven
func Phone(kind: string, number: string) -> Result<JsonObject, JsonDuplicatePropertyError> {
    return JsonObject.Create(["Type": JsonString(kind), "Number": JsonString(number)])
}

func Contacts() -> Result<JsonArray, JsonDuplicatePropertyError | JsonUnsupportedArrayItemError> {
    let phones = JsonArray.Create([
        Phone("Home", "206-555-0144")?,
        Phone("Work", "425-555-0145")?
    ])?
    phones.Add(Phone("Mobile", "206-555-0199")?)
    let contacts = JsonArray.Create([
        JsonObject.Create([
            "Name": JsonString("Patrick Hines"),
            "Phones": phones,
            "Address": JsonObject.Create([
                "Street1": JsonString("123 Main St"),
                "City": JsonString("Mercer Island"),
                "State": JsonString("WA"),
                "Postal": JsonString("68042")
            ])?
        ])?
    ])?
    return Ok(contacts)
}
```

## Extracting phone numbers with patterns

The [contacts sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/json-contacts)
requires two phone records and captures any additional entries with
`...let additionalPhones`. Raven infers `JsonValue[]` for this capture.
If either required record lacks a string label or number, the match falls
through. The loop checks each additional record independently.

```raven
func PrintPhones(contact: JsonValue) {
    match contact {
        JsonObject and ["Phones": JsonArray and [
            JsonObject and ["Type": JsonString { Value: let firstKind }, "Number": JsonString { Value: let firstNumber }],
            JsonObject and ["Type": JsonString { Value: let secondKind }, "Number": JsonString { Value: let secondNumber }],
            ...let additionalPhones
        ]] => {
            Console.WriteLine("${firstKind}: ${firstNumber}")
            Console.WriteLine("${secondKind}: ${secondNumber}")
            for phone in additionalPhones {
                if phone is JsonObject and ["Type": JsonString { Value: let kind }, "Number": JsonString { Value: let number }] {
                    Console.WriteLine("${kind}: ${number}")
                }
            }
        }
        _ => ()
    }
}
```

With two entries the captured array is empty. The sample includes a third
entry, so its output includes all three numbers in document order.

```text
Home: 206-555-0144
Work: 425-555-0145
Mobile: 206-555-0199
```

## DOM collection views

JsonObject implements `Map<string, JsonValue>`; JsonArray implements
`Sequence<JsonValue>`. Object indexing uses exact field names and array indexing
uses zero-based integers. Indexers return the original node, including JsonNull;
a missing field or invalid index causes a terminal Fault. Use object `Find`/`GetProperty`
or array `GetElement` when absence or invalid bounds should be recoverable.

| Lookup | Result |
| --- | --- |
| `JsonObject.GetProperty(name)` | [JsonMissingPropertyError](/docs/api/System/Data/Json/JsonMissingPropertyError/) carries the missing property name. Success returns the original value, including a present `JsonNull`. |
| `JsonObject.GetPropertyAt(index)` | Returns the insertion-ordered property as a `KeyValuePair<string, JsonValue>`. An invalid position produces `JsonIndexError`. |
| `JsonArray.GetElement(index)` | [JsonIndexError](/docs/api/System/Data/Json/JsonIndexError/) carries the requested `Index`, including negative values. |

Match `Failure(let missing)` and read `missing.Name` when a required field is
absent. For an optional field, `Find(name)` returns `None` on absence. DTO readers
that require a property still report `JsonReadMappingError.MissingField` as a mapping failure.

The contacts sample reads the name from an existing object.

```raven
match entry.GetProperty("Name") {
    Ok(JsonString name) => Console.WriteLine(name.Value)
    Failure(let missing) => Console.WriteLine("Missing contact field: ${missing.Name}")
    _ => return 3
}
```

Both support ordinary `for` iteration. Object keys/pairs and array elements are
shallow ordered snapshots: later additions do not extend an existing iterator,
while child contents remain shared. Count and indexers read the current container.
Mutation continues through Add; mutable collection interfaces are not
implemented. Typed Serialize still recognizes nodes through these interface views.

Converter registration, serializer options and configurable property naming remain
future work. Their developer experience should follow familiar .NET JSON workflows,
with justified neoCLR differences rather than exact API duplication.

## Asynchronous HTTP content reads

For incoming request content, use `await content.ReadFromJson<T>()`,
`await content.ReadFromJson(type)` or `await content.ReadJsonNode()`. These handle
both buffered and streaming bodies. Streaming reads consume the body once, keep
content ownership with the exchange and pass the optional CancellationToken to
transport reads. Strict UTF-8 and default JSON syntax/depth rules still apply;
object mapping and writing retain the separate limits described above. The legacy
buffered byte-sequence adapter still has a 1024-byte copy cap (a separate gap).
Buffered conversion remains synchronous within the returned task.

The current stream serializer uses a bounded UTF-8 text reader before parsing, so
it still materializes document text. This is not yet an incremental JSON parser
or an allocation-free path. Synchronous `JsonContent.Read` remains a buffered-only
operation and must not be used for incoming streamed requests.

Development enum mapping uses numeric JSON by default, with checked Int32 input and
exact nominal enum reconstruction. It includes unnamed values, flags, model properties
and typed enum arrays. `JsonStringEnumConverter<TEnum>` remains opt-in through options
or attributes; see the [enum contract](json-converters.md#jsonstringenumconvertertenum).

## JSON union contracts (development)

Register each closed union type in the serializer options used for the operation.

```raven
let settings = JsonSerializerOptions()
_ = settings.Converters.Add(JsonUnionContracts.ForResult<int, string>())!
_ = settings.Converters.Add(JsonUnionContracts.ForOptional<string>())!
```

| API | Contract |
| --- | --- |
| `JsonUnionContracts.ForResult<T, E>()` | Creates a converter for Result. Ok writes T, Failure writes E. |
| `JsonUnionContracts.ForOptional<T>()` | Creates a converter for Optional. Some writes T and None writes JSON null. |
| `JsonUnionContract<T>(caseTypes, deconstruct, construct, classify = null)` | Creates a typed converter. Give it a nonempty array of payload types, a callback from T to JsonUnionValue and a callback from case index and boxed payload to T. An optional callback from JsonValue to index selects a case on read. |
| `JsonUnionValue(index, payload)` | Its Index and Payload identify the active alternative for writing. Case indices follow the supplied array order. |
| `JsonUnionShape.CaseCount` and `GetCaseType(index)` | Inspect payload types. JsonNull represents the literal null. Use indices from zero through CaseCount minus one. |
| `JsonSerializerOptions.GetUnionShape(type)` | Returns the shape when the first matching registered converter declares one. Otherwise returns null. |
| `JsonSerializer.Deserialize(node, type, options)` | Maps an already parsed JsonValue through the declared type and configured converters. |

The default classifier matches JSON tokens before parsing the payload.
For Result&lt;int, string&gt;, `42` reads as Ok(42) and `"42"` reads as
Failure("42"). For Result&lt;string, string&gt;, either case can write a string,
but the union converter can report a type mismatch through ConverterFailure. Supply a custom contract
with a classifier when an existing format distinguishes the cases. A classifier
must return an in-range index. A JsonNull case passes the null node to the
construction callback. Mapped null object payloads are unsupported.
Omitting a property follows the containing object's ordinary binding rules.

Use explicit contracts for application unions. Raven's reflection metadata
describes the cases, while the application's typed callbacks construct and
inspect their values. Property and element types still need ordinary serializer
support and reflection retention. For nested unions or case converters that
change token shapes, supply an appropriate classifier. Closed hierarchies
retain their separately configured discriminator behavior.
