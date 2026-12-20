---
title: XML serialization
---
# XML serialization

**Evolving development API.** The supported mappings, wire format and size limit
may change. Check compatibility before storing documents or publishing a schema.

[XmlSerializer](/docs/api/System/Data/Xml/XmlSerializer/) in
`System.Data.dll` writes and reads a small XML vocabulary for scalar values
and flat objects, as well as editable element trees. It uses [XmlError](/docs/api/System/Data/Xml/XmlError/) for recoverable
failures. The document limit is 1,024 UTF-8 bytes including markup and escaping.

## Operations

| Member | Behavior |
| --- | --- |
| `CanSerialize(type: TypeInfo) -> bool` | Check the retained type mapping without reading an instance. For native objects, pass an explicit typeof token and retain public properties. Missing metadata can cause a runtime fault. A true result cannot guarantee valid characters, non-null values or document size. |
| `Serialize(value: Object) -> Result<string, XmlError>` | Write one root, including the declaration when supplied by an XmlDocument, without a BOM. |
| `SerializeToUtf8Bytes(value: Object) -> Result<byte[], XmlError>` | Copy the serialized text into a new owned array. |
| `Deserialize<T>(text: string) -> Result<T, XmlError>` | Require the root for T and consume the complete document. |
| `Deserialize<T>(bytes: ReadOnlySpan<byte>) -> Result<T, XmlError>` | Decode strict UTF-8, then apply the same mapping. |
| `Deserialize(text: string, type: TypeInfo) -> Result<Object, XmlError>` | Use a runtime type and return the mapped instance or boxed scalar. |

```raven
let source = "Å雪 &amp; <a>\r\n"
let Ok(bytes) = XmlSerializer.SerializeToUtf8Bytes(source) else { return Assert.True(false, "UTF-8") }
let Ok(restored) = XmlSerializer.Deserialize<string>(bytes[..]) else { return Assert.True(false, "Decode") }
```

## Current mapping and limits

Root names are `string`, `int` and
`boolean` for String, Int32 and Boolean. Booleans write lowercase words and also
accept 0 and 1. Integers use Int32.Parse. Text preserves whitespace, normalizes
literal CR and CRLF to LF and escapes carriage returns as `&#13;`. Input accepts
the five predefined entities and that decimal reference. Empty strings can use
`<string/>`. No general numeric entity expansion is provided.

For a nongeneric class derived directly from Object, use its simple type name
as the root and a child element per public read/write scalar property. Retain
properties and supply a type token for native execution. Deserialization also
requires a retained public parameterless constructor.
All properties must occur once, in any order. Unknown or repeated elements reject.
The reader checks all values and trailing input before constructing the object.
Names start with an ASCII letter or underscore, followed by ASCII letters,
digits, underscores, dots or hyphens. Names are case-sensitive. Static properties
are skipped. Serialization order follows reflected property order.

## Errors

| XmlError case | Meaning |
| --- | --- |
| `InvalidXml(message)` | Invalid encoding, unsupported syntax, malformed markup, forbidden characters, or missing, duplicate or unknown elements. |
| `TypeMismatch(message)` | A scalar could not be parsed for its element. |
| `UnsupportedMapping(message)` | Unsupported type or member, null member, missing metadata or failed reflection operation. |
| `LimitExceeded` | Input or escaped output exceeds the document bound. |

The scalar and DTO mapping excludes declarations, attributes, namespaces, DTDs, external
references, comments, CDATA, nested objects, arrays, mixed content and nulls.
It does not resolve external resources. [Neo.Web XML output](neo-web.md#negotiated-output-formatting-development)
requires explicit registration.

## Editable element trees (development)

Use [XmlElement](/docs/api/System/Data/Xml/XmlElement/) for an in-memory tree of elements, attributes and text.
The [executable sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/xml-elements)
constructs a contacts tree. Each `?` propagates a nested construction failure
to the caller. Compiling this expression on neoCLR requires Raven main
45a30f5dc or a compiler with the equivalent array-initializer fix.
XML names are case-sensitive, so the two phone elements
keep the spellings `Phone` and `phone`.

```raven
func Contacts() -> Result<XmlElement, XmlError> {
    return XmlElement.Create("Contacts", [
        XmlElement.Create("Contact", [
            XmlElement.Create("Name", ["Patrick Hines"])?,
            XmlElement.Create("Phone", [
                "206-555-0144",
                XmlAttribute.Create("Type", "Home")?
            ])?,
            XmlElement.Create("phone", [
                "425-555-0145",
                XmlAttribute.Create("Type", "Work")?
            ])?,
            XmlElement.Create("Address", [
                XmlElement.Create("Street1", ["123 Main St"])?,
                XmlElement.Create("City", ["Mercer Island"])?,
                XmlElement.Create("State", ["WA"])?,
                XmlElement.Create("Postal", ["68042"])?
            ])?
        ])?
    ])
}
```

The first phone serializes as `<Phone Type="Home">206-555-0144</Phone>`
even though the attribute follows the number in the construction expression.
String and text-node content retains its position relative to child elements.
Attribute order follows the order of the supplied attributes.

Each `Create` call validates its entire content before attaching any child.
A repeated child, an already attached child, a duplicate attribute name or
invalid XML text causes failure. A successful call adopts detached child
elements by identity. Attributes are immutable values and may be reused.
Unsupported item types return `UnsupportedMapping`. Atomicity applies per
factory call, including when several successful calls are nested in an
expression.

| Member | Behavior |
| --- | --- |
| `XmlElement.Create(name)` | Returns a detached empty element or InvalidXml for an invalid name. Name is read-only. |
| `XmlElement.Create(name: string, content: Object[])` | Returns a detached element built from strings, XmlText values, detached XmlElement children and XmlAttribute values. |
| `XmlAttribute.Create(name: string, value: string)` | Returns a validated attribute or InvalidXml. Supply decoded text and an unqualified name. The name xmlns is reserved. |
| `Add(child)` and `AddElement(name)` | Append a detached child or create and return a new one. Add rejects cycles and an already attached child. |
| `Remove()` | Detach this element with its subtree. The operation also works on a detached root. |
| `Element(name)` and `Elements(name = null)` | Look up the first direct child as Optional or get an ordered snapshot of matching child references. Omitting the filter returns all children. |
| `AddText(value)`, `SetValue(value)`, `Value` | Append character data, replace content, or read the concatenated descendant text. SetValue detaches the old children and preserves attributes. |
| `SetElementValue(name, value)` | Set the first matching child's text or append a new child. Passing null removes the first match. |
| `Attributes() -> Sequence<XmlAttribute>` | Enumerate this element’s attributes in insertion order. Each [XmlAttribute](/docs/api/System/Data/Xml/XmlAttribute/) exposes read-only `Name: string` and decoded `Value: string`. |
| `SetAttributeValue(name, value)` and `AttributeValue(name)` | Insert, update, remove with null, or read the logical value as Optional. Empty strings are present. |
| `XmlSerializer.SerializeNode(element)` | Write one compact element tree using UTF-8 byte accounting and escaping. Serialize and SerializeToUtf8Bytes also accept elements. |
| `XmlSerializer.DeserializeNode(text)` | Return one editable element tree. Deserialize&lt;XmlElement&gt; also accepts the existing strict UTF-8 byte entry point. |

To inspect an element with unknown attribute names, iterate the snapshot.
An element with no attributes returns an empty sequence.

```raven
for attribute in selected.Attributes() {
    Console.WriteLine(attribute.Name + "=" + attribute.Value)
}
```

Later edits through `SetAttributeValue` leave the snapshot intact. Updating
an attribute keeps its position. Removing and adding it again places it last.

Tree parsing and writing support up to 1,024 UTF-8 bytes and 32 element levels.
Names use the existing ASCII unqualified name grammar. Attributes keep insertion
order, and mixed text and child elements keep document order. The reader
supports single and double quotes, the five predefined entities and the
carriage-return reference `&#13;`. Attribute values additionally support
`&#9;` and `&#10;` for escaped tabs and newlines. It normalizes literal line
breaks in text and literal whitespace in attributes. The writer emits compact
empty tags. Quote style and source formatting are not preserved.

This evolving subset excludes namespaces, processing
instructions, comments, CDATA, DTDs and general character references.
Mapping a DTO still uses the scalar and flat-object rules above.

## Extracting phone numbers with patterns

The [contacts sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/xml-elements)
also reads the tree by matching its child nodes. The property pattern binds the
element name and text. The guard selects the two exact phone spellings in this
document, and `Some(let kind)` extracts the decoded `Type` attribute when present.

```raven
func PrintPhones(contact: XmlElement) {
    for node in contact.Nodes() {
        match node {
            XmlElement { Name: let name, Value: let number } phone when name == "Phone" || name == "phone" => {
                if phone.AttributeValue("Type") is Some(let kind) {
                    Console.WriteLine("${kind}: ${number}")
                }
            }
            _ => ()
        }
    }
}
```

The sample prints both phone numbers in document order.

```text
Home: 206-555-0144
Work: 425-555-0145
```

## Documents, nodes and declarations (development)

[XmlNode](/docs/api/System/Data/Xml/XmlNode/) is the base of
[XmlDocument](/docs/api/System/Data/Xml/XmlDocument/),
[XmlElement](/docs/api/System/Data/Xml/XmlElement/) and
[XmlText](/docs/api/System/Data/Xml/XmlText/).
`Nodes() -> Sequence<XmlNode>` returns a shallow snapshot of direct children.
A document contains its single root element. An element contains elements
and decoded text in order. A text node has a read-only string `Value` and
zero children. Attributes and the declaration have separate accessors.

For `<p>Hello <b>Raven</b>!</p>`, the paragraph’s `Nodes()` contains the text
`Hello `, the `b` element, and the text `!`. Its `Elements()` contains only
`b`. Editing the paragraph after calling `Nodes()` preserves the snapshot’s
membership. Edits to a referenced element remain visible through that reference.

```raven
let declaration = XmlDeclaration.Parse("<?xml version='1.0' encoding='utf-8'?>")!
let document = XmlDocument.Create(root, declaration)!
let parsed = XmlSerializer.DeserializeDocument(XmlSerializer.SerializeDocument(document)!)!
```

`XmlDocument.Create(root, declaration = null)` takes ownership of a detached
element. Passing an attached child or an existing document root returns
`InvalidXml`. The root remains attached for the lifetime of the document.
Use `Root` to edit it or serialize it separately.

[XmlDeclaration.Parse](/docs/api/System/Data/Xml/XmlDeclaration/) validates
a complete declaration. Its `Text` preserves the original spelling, quotes
and whitespace inside the delimiters. The version must be 1.0. Optional
`encoding` must specify UTF-8 (case-insensitive), followed by optional
`standalone='yes'` or `'no'`. Either optional field may be omitted.

`DeserializeDocument(text)` accepts one root and an optional declaration
at the start of the input. `SerializeDocument(document)` writes the declaration
only when present. Whitespace between the declaration and root is discarded.
The 1,024-byte limit includes both. Typed `Deserialize<XmlDocument>` and
`SerializeToUtf8Bytes` use the same contract. The element-only entry points
continue to read and write a bare root.
