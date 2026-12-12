# Basic System.Data.Xml serialization — 2026-12-12

The author requested an XML serializer following System.Data.Json conventions
where suitable. A standalone managed implementation lets applications round-trip
data before choosing a web formatter. No compiler, metadata encoding or runtime
service change is required.

Sources reviewed 2026-12-12 include [.NET XML serialization](https://learn.microsoft.com/en-us/dotnet/standard/serialization/introducing-xml-serialization),
[XML 1.0 Fifth Edition](https://www.w3.org/TR/xml/),
[Go encoding/xml](https://pkg.go.dev/encoding/xml) and
[ExtendedXmlSerializer](https://github.com/ExtendedXmlSerializer/home).
.NET's instance serializer supports public members, attributes and richer schemas.
Go illustrates type-driven element mapping with explicit customization.
ExtendedXmlSerializer demonstrates further policy choices in a .NET library.
These broader contracts remain open. No specific .NET issue resolution is assumed.

Use static Serialize, SerializeToUtf8Bytes and Deserialize operations returning
Result, like the existing JSON APIs. Reuse TypeInfo, retained property access and
constructor invocation. Element names and predefined references have XML-specific
rules. Mapping via JSON text would obscure those rules and create a second
serialized document. The current byte overload copies a bounded string. This is
simple but allocates intermediate strings, including during escape replacement.
No throughput claim is made.

The [API subset](../../api-docs/xml.md) deliberately limits names, syntax,
references and object graphs. An exact element reader rejects DTDs and mixed
content without entity lookup. Parsing first avoids running constructors and
setters on malformed input. The limit follows the current JSON document budget.
A general XML reader, namespaces, numeric character references, streaming,
collection mapping and options require further work. The
[Neo.Web output formatter](neo-web.md#opt-in-xml-output-2026-12-12) uses the
bounded serializer and its retained type mapping.
