# JSON tokens and converters (development)

`System.Data.Json` provides a complete-input token cursor, buffered writer and
closed-type converters. These are a foundation, not full System.Text.Json parity.
See the [compiled sample](../samples/json-converters/README.md) and
[JSON guide](json.md) for the existing mapping and document contracts.

## Registering and selecting converters

The [shipping-label sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/shipping-labels) registers a converter for a value-type DTO property. It reads a mass in grams, kilograms or pounds and writes its exact decimal kilogram value with `WriteNumberText`.

Derive `JsonConverter<T>` and implement:

- `Read(reader: Utf8JsonReader, type: TypeInfo, options: JsonSerializerOptions)
  -> Result<T, JsonReadMappingError>`: enter on the first token of a value, leave on its last
  token. Scalars do not advance. For an object/array, read through the matching end.
- `Write(writer: Utf8JsonWriter, value: T, options: JsonSerializerOptions)
  -> Result<unit, JsonWriteMappingError>`: emit exactly one complete JSON value.
- `CanConvert(type: TypeInfo) -> bool` defaults to exact `typeof(T)` equality.
  The nongeneric `JsonConverter` base exposes selection; derive the typed class to
  supply conversion. The library owns its internal boxed dispatch adapter.

`options.Converters.Add(converter)` returns `Result<unit, JsonOptionsReadOnlyError>`.
After the owning options freeze, `Add` leaves the collection unchanged and
returns the read-only error with a diagnostic `Message`. Registrations
are ordered, and the first matching converter wins. `Converters.Count` reports their
number. Selection applies to roots, writable/readable properties, array elements,
sequence elements and string-keyed map values. It precedes built-in type admission,
so custom values do not need a default constructor or reflective object mapping.

`JsonConverterAttribute` is the nongeneric discovery base. Apply
`[JsonConverter(typeof(MyConverter))]` to a class, struct, enum or mapped property. `MyConverter`
must be a closed `JsonConverter<T>` implementation with a retained public
parameterless constructor. `ConverterType` exposes its optional type descriptor.
Alternatively, derive a public parameterless attribute through the protected base
constructor and override `CreateConverter(type: TypeInfo)
-> Result<JsonConverter, JsonConverterFactoryError>`.

The factory's result must support the declared type. Precedence is property attribute,
options registration, type attribute, then built-ins. Attribute instances/converters
are created when resolving a value; this slice adds no metadata cache. Custom factory
attributes must have no constructor arguments or named assignments. Retain model
custom attributes and converter/factory constructors in the application's retention
manifest. `typeof` constants preserve type identity in both native and interpreter
execution without executing the attribute constructor during metadata inspection.
The [attribute parity checks](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/json-attribute-parity-20261114/README.md)
cover converter precedence, closed generic converters and hierarchy policies. Generic attribute syntax is a
separate follow-up; a future generic attribute can derive from this same base.

| Factory failure | Meaning |
| --- | --- |
| `InvalidOptions(message)` | An attribute setting or selected converter type is invalid. The resolver also reports incompatible registrations here. |
| `Reflection(reason)` | Converter construction failed. A missing public parameterless constructor reports `ReflectionError.MissingConstructor`. |
| `ConverterFailure(cause)` | A custom factory explicitly rejected creation and supplied its own `JsonError`. |

On read or write, the mapper reports the corresponding case in its directional
mapping error. The constructor failure or custom cause retains its original payload.

Inherited attribute lookup, interface/field attributes,
open generic factories and automatic hierarchy discovery are not implemented.
Explicit class polymorphism is described below.

## Options and serializer entry points

`JsonSerializerOptions()` starts mutable. `JsonSerializerOptions(other)` creates a
mutable copy with independent registration storage and shared converter instances.
`IsReadOnly` becomes true on first use. `WriteIndented` retains two-space/LF formatting;
changing it after freezing faults. To register another converter after first use, add it to a mutable copy of the options.
Do not mutate settings concurrently, or store per-call state in reusable converters.
No cross-thread safety or shared metadata cache is claimed.

The existing `Serialize(value: Object, options)` and UTF-8/stream output overloads now
use converters. Added entry points:

| Method | Contract |
| --- | --- |
| `Serialize<T>(value, options)` | Declared T contract; returns JSON text |
| `Serialize<T>(writer, value, options)` | Maps a nested declared value. The writer can also report its current state |
| `Deserialize<T>(text or utf8 or input, options)` | Typed mapping with converter selection; stream overload returns Task |
| `Deserialize(text or utf8 or input, type, options)` | Runtime TypeInfo mapping with the same selection; stream overload returns Task |
| `Deserialize<T>(reader, options)` | Maps current token value and leaves cursor on its last token |

The complete JSON syntax is validated before converter/model code runs. Converters
execute once per mapped value. Mapping no longer promises whole-model semantic
prevalidation before earlier nested constructors or converters execute; a later
conversion may fail after those side effects. Declared property/element types drive
selection. Object-root serialization uses the runtime type, while explicit generic
serialization uses T. Nested calls share settings and account for enclosing depth.
Calling the serializer for the same type with the same converter recurses; no implicit
converter bypass is provided.

## Utf8JsonReader

Creation validates the complete document and owns decoded strings and number
spellings. The cursor starts before its first token. Duplicate properties are
rejected. Options support comment skipping, trailing commas and a maximum depth
(zero selects 64).

| Factory | Possible failures |
| --- | --- |
| `Create(text)` | `JsonParseError` |
| `Create(utf8)` | `JsonParseError` or `InvalidUtf8Error` |
| `Create(utf8, options)` | `JsonParseError`, `InvalidUtf8Error` or `JsonDocumentOptionsError` |

Explicit options are checked first, followed by the entire UTF-8 input and then
JSON syntax. The reader retains no borrowed bytes.

| Member | Result |
| --- | --- |
| `TokenType` | Current kind, or `None` before the first read and after EOF |
| `CurrentDepth`, `TokenStartIndex` | Zero-based depth and UTF-8 offset, both zero outside the token sequence |
| `Read()` | Advances one token and returns false at EOF |
| `Skip()` | Leaves the cursor on the final token of the value. A property name skips its following value. Reports `JsonTokenMismatchError` outside a value |
| `GetString()`, `GetNumberText()`, `GetBoolean()` | Return the decoded string or property name, exact number spelling, or Boolean respectively. A wrong kind yields `JsonTokenMismatchError` |
| `GetInt32()` | Reports `JsonTokenMismatchError` for a wrong kind. For a number token, `NumberParseError.InvalidFormat` identifies fractional or exponent notation and `NumberParseError.Overflow` identifies an out-of-range integer |

`JsonTokenMismatchError.Expected` describes the expected token and `Actual`
holds its observed `JsonTokenType`.

A cursor is owned and mutable; it is not a borrowed ref struct or incremental stream
reader. The first mapper implementation adapts DOM values to converter token cursors.
Offsets inside such callbacks refer to the locally encoded subtree, not original
input positions. It can impose existing writer limits while constructing that cursor.
A cursor created directly from input reports offsets in that input. Original absolute
paths/positions through mapping remain a gap.

## Utf8JsonWriter

`Utf8JsonWriter()` writes compact JSON. The options constructor freezes the
settings and uses their indentation policy. `CurrentDepth` reports open containers.

| Operation | Possible failures |
| --- | --- |
| `WriteStartObject`, `WriteEndObject`, `WriteStartArray`, `WriteEndArray` | `JsonWriterStateError` or `JsonWriteLimitError` |
| `WritePropertyName`, `WriteStringValue`, `WriteBooleanValue`, `WriteNullValue`, `WriteNumberValue(int)` | `JsonWriterStateError` or `JsonWriteLimitError` |
| `WriteNumberText(text)` | The same two errors, plus `JsonInvalidNumberError` with the rejected `Text` |
| `Finish()`, `FinishBytes()` | `JsonWriterStateError` for an empty, incomplete or failed writer. Success yields text or a fresh owned byte array |

A state error's `Message` describes the invalid operation or writer state. A limit
error's `Message` identifies the exceeded output bound. In a converter, use
`writer.WriteStringValue(text).MapError(error => JsonWriteMappingError.FromWriter(error))`.
`WriterState` carries the state diagnostic, `InvalidNumberText` carries the
rejected text, and `LimitExceeded` carries the limit message. On read,
`JsonReadMappingError.FromReader` preserves both fields of a token mismatch
and distinguishes invalid integer format from overflow. The same adapters pass
through directional failures from nested serializer calls.

Only one root value is allowed. An invalid write poisons the writer, so ignored
errors cannot expose partial output through Finish. Empty/unclosed output fails.
A completed writer may be inspected repeatedly; it cannot start another root.
No stream, flush, reset or raw unvalidated fragment API is exposed.

## Errors, limits and deliberately incomplete behavior

The mapper reports invalid cursor consumption, incompatible converter results
and incomplete output as `ConverterContract(message)` in its directional error
type. A callback can report a directional mapping error directly, or explicitly
return `ConverterFailure(cause)` for a custom `JsonError`. The mapper forwards
that error through nested calls with its original payload. Custom factories use `JsonConverterFactoryError.ConverterFailure(cause)` to
pass an application rejection through selection. [Object-mapping errors](json.md#object-mapping-errors).

The writer and mapper retain the provisional 1024-byte, 32-value and four-container
output limits; collections are bounded by existing mapper rules. Token input defaults
to depth 64, but converter adaptation can encounter the smaller mapper/output bounds.
Whole output is validated and buffered before stream writes; subsequent IO can still
partially write. Streams remain open and are not flushed. Work over owned tokens is
immediate; actual stream operations retain async-first ordinary names.

JSON null is an explicit token/node. A converter may consume it and produce a supported
non-null value. General nullable model mapping and .NET HandleNull behavior are not
implemented; null object values still fail. Do not infer nullable or union mapping
from converter availability. Future work includes, following a .NET 11 comparison, union, closed-hierarchy
and inheritance-hierarchy converters. The existing JsonValue node hierarchy is unchanged in this slice.

## `JsonStringEnumConverter<TEnum>`

Development enum-name conversion is explicit: add
`JsonStringEnumConverter<MyEnum>()` to `options.Converters` before first use.
The parameterless constructor permits integers; the `init(allowIntegerValues: bool)`
overload can prohibit them. `CanConvert` inherits exact declared-type matching.
The native bridge currently exposes a `struct` constraint; constructing this type
with a non-enum argument faults. Empty, numeric-leading, comma-containing or padded
enum metadata names also fault at construction because they cannot round-trip through
the current enum parser/formatter unambiguously. This is a temporary compiler constraint gap.

`Read(reader, type, options)` accepts case-insensitive names, surrounding whitespace,
aliases and comma-separated name combinations. With integers enabled it also accepts
Int32 JSON integer tokens and quoted signed integers. Fractions, exponents, overflow,
unknown names, booleans, null, objects and arrays fail. `Write(writer, value, options)`
emits the runtime's enum name/flags formatting; unnamed values become JSON integers
when permitted and fail otherwise. Alias spelling follows runtime formatting, not
necessarily the input spelling. Both operations return the inherited typed Result.

The current runtime supports Int32-backed enums. Naming policies, renamed members,
a nongeneric converter factory and enum dictionary property names remain gaps.
The generic converter is opt-in. Without an explicit converter, enums serialize as
Int32 JSON numbers, including aliases, flags combinations and unnamed values.
Deserialization accepts checked integer tokens throughout the Int32 domain. Strings
(including quoted numbers), fractions, exponents, overflow and other token kinds fail.
The same defaults apply to generic and runtime-type roots, properties and typed arrays.
An internal enum can be converted through these public APIs; numeric reconstruction
uses the runtime enum operation rather than a user-defined constructor.
Property/options/type converters take precedence over these defaults.

Nested enum-valued model properties are supported, including property converter
attributes with a closed generic converter type and retained construction.
Typed enum arrays support both numeric defaults and registered string converters.
Native builds require custom-attribute metadata for enum types consulted by converter
resolution, plus the existing model property/constructor retention. Other underlying
integer widths remain unsupported by the runtime.

## Explicit class hierarchies

`JsonDerivedTypeAttribute(derivedType: TypeInfo, typeDiscriminator: string)` registers
one concrete nongeneric class on the annotated base class. `DerivedType` and
`TypeDiscriminator` are read-only properties. Repeat the attribute for each allowed
class. Registrations are not inherited. A concrete base may be registered too. Raven sealed-family roots are abstract, so
they require a discriminator selecting a concrete member.

```raven
[JsonDerivedType(typeof(Circle), "circle")]
public open class Shape {
    init() { }
    var Name: string = ""
}
public class Circle : Shape {
    init(): base() { }
    var Radius: int = 0
}
```

Serialize through the declared base contract, for example
`JsonSerializer.Serialize<Shape>(shape, options)`. Derived payloads begin with a
string `$type` property, followed by their own and inherited mapped properties.
The sample's circle becomes `{"$type":"circle","Radius":3,"Name":"round"}`.
Root values, declared properties and supported collection elements use the same
policy. A runtime-type serialization call uses that runtime type's own policy.

Reading selects only an explicitly registered type. Unknown/nonstring discriminators,
repeated metadata and metadata after payload properties fail. Without `$type`, the
base's normal mapping applies; abstract bases cannot be constructed. An unregistered
runtime subtype fails on write. Duplicate type/identifier registrations, unrelated,
abstract or generic targets return `InvalidOptions`. A mapped `$type` property is
unsupported. Names are case-sensitive; no assembly/type name is loaded from input.
Custom property/options/type converters still take precedence over this policy.
A selected derived converter must produce an object payload on write.

Both open and closed Raven class hierarchies use this explicit registration. There
is no inferred closed-family discovery, interface polymorphism, integer identifiers,
custom discriminator property, unknown-type fallback or out-of-order metadata option.
Union declarations are separate and remain unsupported by default mapping.

**Mapping change:** ordinary object mapping now walks nongeneric base declarations
and includes inherited properties, preferring the most-derived declaration for a
repeated name. Retain properties and custom attributes for mapped classes and their
base models, plus constructors for deserialization. Generic base properties remain
unsupported. Existing required-field, nullable-value, depth and output quotas apply;
this is not full System.Text.Json object-contract parity.

Extensible (`open`) classes and converter implementations are admissible. Generic
openness is checked through ContainsGenericParameters; IsOpen describes inheritance
extensibility in neoCLR and is not a test for unbound generic arguments.

See [JSON union contracts](json.md#json-union-contracts-development) for
closed-type adapters, Result and Optional, and custom case classifiers.
