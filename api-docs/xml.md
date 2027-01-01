---
title: XML serialization
---
# XML serialization

**Evolving development API.** The supported mappings, wire format and size limit
may change. Check compatibility before storing documents or publishing a schema.

[XmlSerializer](/docs/api/System/Data/Xml/XmlSerializer/) in
`System.Data.dll` writes and reads a small XML vocabulary for scalar values
and DTOs, ordered collections, string-keyed maps and editable element trees. Each operation exposes its recoverable failures. The document limit is 1,024 UTF-8 bytes including markup and escaping.

## Query an XML literal

Reference the `Raven.Macros.NeoClr` project and import `Raven.Macros.*`.
`xml!` constructs an `XmlElement`. Declare a prefix or a default namespace
with a literal URI. Raven resolves element and attribute names at compile time.

```raven
let name = "Ada & Co."
let kind = "Work"
let contact = xml! {
    <c:contact id="42" xmlns:c="urn:contacts">
        <c:phone type="$kind">$name</c:phone>
    </c:contact>
}
let bindings = HashMap<string, string>(StringComparer.Ordinal)
bindings.TryAdd("p", "urn:contacts")
let phones = contact.XPathSelectElements("p:phone[@type='Work']", bindings)!
Console.WriteLine(phones[0].Value)
```

The literal uses `c` and the XPath query uses `p`. Both refer to `urn:contacts`,
so the query finds the phone and prints `Ada & Co.`. Its unprefixed `type`
attribute has an empty namespace URI. The serializer chooses prefixes for the
expanded names when writing the tree. [Runnable XML sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/xml-macro)

## Operations

| Member | Behavior |
| --- | --- |
| `CanSerialize(type: TypeInfo) -> bool` | Check the retained type mapping without reading an instance. For native objects, pass an explicit typeof token and retain properties and custom attributes. Missing metadata can cause a runtime fault. A true result cannot guarantee valid characters, non-null values or document size. |
| `Serialize(value: Object) -> Result<string, XmlSerializeError>` | Write one root, including the declaration when supplied by an XmlDocument, without a BOM. |
| `SerializeToUtf8Bytes(value: Object) -> Result<byte[], XmlSerializeError>` | Copy the serialized text into a new owned array. |
| `Deserialize<T>(text: string) -> Result<T, XmlDeserializeError>` | Require the root for T and consume the complete document. |
| `Deserialize<T>(bytes: ReadOnlySpan<byte>) -> Result<T, XmlDeserializeError>` | Decode strict UTF-8, then apply the same mapping. |
| `Deserialize(text: string, type: TypeInfo) -> Result<Object, XmlDeserializeError>` | Use a runtime type and return the mapped instance or boxed scalar. |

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

By default a nongeneric class derived directly from Object uses its simple type
name as the root and a child element per public read/write scalar property.
[DTO mapping attributes](#dto-mapping-attributes) can override both conventions.
Retain properties and custom attributes and supply a type token for native execution. Deserialization also
requires a retained public parameterless constructor.
All properties must occur once, in any order. Unknown or repeated elements and attributes reject.
The reader checks all values and trailing input before constructing the object.
Names start with an ASCII letter or underscore, followed by ASCII letters,
digits, underscores, dots or hyphens. Names are case-sensitive. Static properties
are skipped. Serialization order follows reflected property order.

## Errors

Object serialization returns [XmlSerializeError](/docs/api/System/Data/Xml/XmlSerializeError/).
Match `Getter(property, reason)` to inspect the property and its original
`PropertyReadError`. Object deserialization returns [XmlDeserializeError](/docs/api/System/Data/Xml/XmlDeserializeError/).
Match `Constructor(type, reason)` or `Setter(property, reason)` to identify
the failing DTO type or property. These cases also reach the caller when a DTO
is an item in a collection. For example, a DTO without a public parameterless
constructor can produce `Failure(XmlDeserializeError.Constructor(_, DefaultConstructionError.MissingConstructor))`.

For object serialization, match `XmlSerializeError.InvalidXml(message)`,
`LimitExceeded` or `UnsupportedMapping(message)` for XML output failures.
Typed deserialization can also fail while converting a scalar. Its
`XmlDeserializeError.Xml(reason)` retains the full [XmlError](/docs/api/System/Data/Xml/XmlError/) union.

Node and document readers and declaration parsing return `XmlValidationError | XmlLimitError`.
Node and document writers accept validated trees and report only `XmlLimitError`
for excessive depth or escaped output size.

| Typed deserialization case | Meaning |
| --- | --- |
| `InvalidXml(message)` | Invalid encoding, unsupported syntax, malformed markup, forbidden characters, or missing, duplicate or unknown elements. |
| `TypeMismatch(message)` | A scalar could not be parsed for its element. |
| `UnsupportedMapping(message)` | Unsupported type or member, null member or unavailable mapping metadata. |
| `LimitExceeded` | Input exceeds the supported document size or depth. |

The scalar mapping uses bare, unqualified elements. DTOs support mapped attributes
and namespaces. Both mappings exclude declarations, DTDs, external references,
comments, CDATA, mixed content and nulls. Collection roots and DTO collection
properties follow the collection mapping below.
It does not resolve external resources. [Neo.Web XML output](neo-web.md#negotiated-output-formatting-development)
requires explicit registration.

## Editable element trees (development)

Use [XmlElement](/docs/api/System/Data/Xml/XmlElement/) for an in-memory tree of elements, attributes and text.
The [executable sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/xml-elements)
constructs a contacts tree. Each `?` propagates a nested construction failure
to the caller.
XML names are case-sensitive, so the two phone elements
keep the spellings `Phone` and `phone`.

```raven
func Contacts() -> Result<XmlElement, XmlConstructionError> {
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

Both element factories that accept content return the sealed
[`XmlConstructionError`](/docs/api/System/Data/Xml/XmlConstructionError/)
family. Attribute construction and validation of a string name alone return
`XmlValidationError`. A consumer can exhaustively match the family:

```raven
{{XML_CONSTRUCTION_ERROR_MATCH}}
```

Calling `WithContext("Building contacts")` on the element result preserves
success and wraps a failure in `ContextError<XmlConstructionError>`. Its
`Cause` is the same error object, including its validation message or item index.

Each `Create` call validates its entire content before attaching any child.
A repeated child, an already attached child, a duplicate attribute name or
invalid XML text causes failure. A successful call adopts detached child
elements by identity. Attributes are immutable values and may be reused.
Unsupported item types return `XmlUnsupportedContentError` with the zero-based
`Index` of the item. Structural and text validation failures carry an
`XmlValidationError` with a `Message` diagnostic. Atomicity applies per
factory call, including when several successful calls are nested in an
expression.

| Member | Behavior |
| --- | --- |
| `XmlElement.Create(name)` | With an XmlName, returns a detached XmlElement directly. With a string, returns a Result with XmlValidationError for an invalid spelling. Name is read-only. |
| `XmlElement.Create(name: string, content: Object[])` | Returns a detached element built from strings, XmlText values, detached XmlElement children and XmlAttribute values. |
| `XmlAttribute.Create(name: string, value: string)` | Returns a validated attribute or XmlValidationError. Supply decoded text. Both factories also accept XmlName. The unqualified attribute name xmlns is reserved. |
| `Add(child)` and `AddElement(name)` | Append a detached child or create and return a new one. Add reports XmlValidationError for cycles and attached children. AddElement with an XmlName returns the new child directly. |
| `Remove()` | Detach this element with its subtree. The operation also works on a detached root. |
| `Element(name)` and `Elements(name = null)` | Look up the first direct child as Optional or get an ordered snapshot of matching child references. Omitting the filter returns all children. |
| `AddText(value)`, `SetValue(value)`, `Value` | Append character data, replace content, or read the concatenated descendant text. SetValue detaches the old children and preserves attributes. |
| `SetElementValue(name, value)` | Set the first matching child's text or append a new child. Passing null removes the first match. |
| `Attributes() -> Sequence<XmlAttribute>` | Enumerate this element’s attributes in insertion order. Each [XmlAttribute](/docs/api/System/Data/Xml/XmlAttribute/) exposes read-only `Name: XmlName` and decoded `Value: string`. |
| `SetAttributeValue(name, value)` and `AttributeValue(name)` | Insert, update, remove with null, or read the logical value as Optional. Empty strings are present. |
| `element.ToXmlString()` or `XmlSerializer.SerializeNode(element)` | Write one element tree with two spaces per level, LF line endings and no trailing newline. Use `indentSize: 4` for four spaces or `indent: false` for compact XML. Formatting preserves mixed content and honors inherited `xml:space`. Serialize and SerializeToUtf8Bytes also accept elements. |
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
Local names and prefixes use the ASCII name grammar above. Attributes keep insertion
order, and mixed text and child elements keep document order. The reader
supports single and double quotes, the five predefined entities and the
carriage-return reference `&#13;`. Attribute values additionally support
`&#9;` and `&#10;` for escaped tabs and newlines. It normalizes literal line
breaks in text and literal whitespace in attributes. The writer emits compact
empty tags. Quote style and source formatting are not preserved.

This evolving subset excludes processing
instructions, comments, CDATA, DTDs and general character references.
DTO mapping also supports collection properties.

## Expanded names and namespaces

`XmlElement.Name` and `XmlAttribute.Name` are immutable
[XmlName](/docs/api/System/Data/Xml/XmlName/) values. The local name and
namespace URI together determine ordinal equality and hashing. An empty URI
denotes an unqualified name. A string converts implicitly to an unqualified
name. Use [XmlNamespace](/docs/api/System/Data/Xml/XmlNamespace/) when building
several names with one URI. The contacts sample creates names for both elements
and reuses the phone name to read the child after serialization.

```raven
let vocabulary = XmlNamespace.Create("urn:contacts")!
let contactName = vocabulary.GetName("Contact")!
let phoneName = vocabulary.GetName("Phone")!
let entry = XmlElement.Create(contactName, [
    XmlAttribute.Create("id", "42")!,
    XmlElement.Create(phoneName, ["206-555-0144"])!
])!
let xml = XmlSerializer.SerializeNode(entry)!
let copy = XmlSerializer.DeserializeNode(xml)!
let number = copy.Element(phoneName)!.Value
```

Here `number` is `"206-555-0144"`. The two elements belong to `urn:contacts`,
and the unprefixed `id` attribute has the empty namespace URI.
`XmlNamespace.Create(uri)` checks for invalid XML characters and the reserved
`xmlns` namespace URI. An empty URI is valid. `GetName(localName)` checks
the ASCII local name. Both operations return `XmlValidationError` on failure.
Namespaces compare and hash by their exact URI text. For a single name,
`XmlName.Create(localName, namespaceUri)` applies the same checks.
`XmlName.LocalName` gives the local spelling, and `ToString()` displays a
qualified name as `{namespaceUri}localName`.

Declarations apply to the entire start tag and its descendants. A default
namespace applies to element names, while unprefixed attributes remain
unqualified. The reader rejects unbound prefixes, illegal reserved bindings
and duplicate attributes with the same expanded name. Declarations are scoped
separately from ordinary attributes. The writer can reuse bindings, emit an
empty default declaration or generate prefixes when serializing a subtree.
Consumers should compare expanded names across round trips. Namespace URI text
is compared literally and is never fetched. [Namespaces in XML](https://www.w3.org/TR/xml-names/).

## DTO mapping attributes

Import `System.Data.Xml.Serialization.*`. Apply `XmlRootAttribute` to a class
and either `XmlElementAttribute` or `XmlAttributeAttribute` to a public
read/write scalar property. The explicit suffix distinguishes the latter two
from the XML node types when both modules are imported.

```raven
[XmlRoot("contact", Namespace: "urn:contacts")]
public class ContactCard {
    [XmlAttributeAttribute("id")]
    var Id: int = 0

    [XmlElementAttribute("name", Namespace: "urn:people")]
    var DisplayName: string = ""
}
```

A card with ID 42 and display name Patrick Hines has this wire representation.
Other prefixes bound to the same URIs are accepted on input.

```xml
<c:contact xmlns:c="urn:contacts" xmlns:p="urn:people" id="42"><p:name>Patrick Hines</p:name></c:contact>
```

| Annotation | Default name | Default namespace |
| --- | --- | --- |
| [XmlRootAttribute](/docs/api/System/Data/Xml/Serialization/XmlRootAttribute/) | Simple DTO type name | Empty |
| [XmlElementAttribute](/docs/api/System/Data/Xml/Serialization/XmlElementAttribute/) | Property name | Root namespace, including unannotated child elements |
| [XmlAttributeAttribute](/docs/api/System/Data/Xml/Serialization/XmlAttributeAttribute/) | Property name | Empty |

Supply a local name in the constructor or set `ElementName` or `AttributeName`
as a named argument. Set `Namespace` to a URI, or to `""` for an explicitly
unqualified member. An element and an attribute may share an expanded name.
Within either kind, duplicate expanded names, conflicting annotations and invalid
names produce `XmlSerializeError.UnsupportedMapping` on write and `XmlError.UnsupportedMapping`
on typed read. `CanSerialize` returns false for these contracts.
On input every member must occur exactly once with its declared kind and
expanded name. The reader validates all scalar values before constructing
the DTO or invoking setters. Empty string elements may serialize as empty tags.

Native projects must retain `properties` and `customAttributes` on each DTO,
including convention-only DTOs. Deserialization also needs `constructors` and
a public parameterless constructor. Add `customAttributes` to older XML
retention manifests. The [contacts sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/xml-elements)
includes a working manifest. These annotations follow the .NET XML serializer's
root, element and attribute roles for the supported DTO members.
[.NET XML serialization attributes](https://learn.microsoft.com/en-us/dotnet/standard/serialization/controlling-xml-serialization-using-attributes).

## Collection roots and properties

The same XML format works for a standalone collection and a DTO property.
A property uses its name for the wrapper by default. An empty wrapper denotes
an empty collection. A missing required wrapper or a repeated wrapper is an
input error.

| Declared shape | Default standalone XML | Result on read |
| --- | --- | --- |
| Vector array, e.g. `int[]` | `<ArrayOfInt><int>7</int></ArrayOfInt>` | Array of the declared item type |
| `Sequence<T>`, `List<T>`, `MutableList<T>`, `ArrayList<T>` | Same as an array of T | `ArrayList<T>`, preserving order and duplicates |
| `Map<string,T>`, `MutableMap<string,T>`, `HashMap<string,T>` | `<MapOfStringToInt><entry><key>floor</key><value>7</value></entry></MapOfStringToInt>` for T = int | `HashMap<string,T>` with ordinal key equality |

Use [XmlArrayAttribute](/docs/api/System/Data/Xml/Serialization/XmlArrayAttribute/)
to name the wrapper and [XmlArrayItemAttribute](/docs/api/System/Data/Xml/Serialization/XmlArrayItemAttribute/)
to name each item (or map entry). Both accept an optional local name and
`Namespace`. The wrapper inherits the DTO root namespace. Items inherit the
wrapper namespace. The key and value elements inherit the entry namespace.

```raven
[XmlArray("phones")]
[XmlArrayItem("phone")]
var Phones: string[] = []
var Labels: Map<string, string> = HashMap<string, string>(StringComparer.Ordinal)
```

By default, item names come from the scalar wire name, DTO root local name or
nested collection name. Standalone wrapper names prepend `ArrayOf` or
`MapOfStringTo` to that name with the first letter capitalized. Maps write
one entry per observed key, with the key first and the value second. Keys
are escaped XML text, including the empty string. Duplicate ordinal keys,
malformed entries and unexpected children reject. An input map's comparer
is determined by the XML mapping.

Supported values include string, int, bool, mapped DTOs, and nested supported
collections. The parser reads the complete XML tree before mapping it. Each DTO
item is constructed after its own members validate, so an earlier item can have
been constructed when a later item fails. Retain the DTO metadata for every participating model. The same
1,024-byte and 32-level document limits apply. Nulls, recursive contracts,
polymorphic items, sets, frozen collections, custom collection implementations
and non-string map keys are outside this mapping. Collection attributes select
a wrapper and items; mapping a collection as a single XML attribute or as an
unwrapped sequence of sibling elements is unsupported. The wrapper/item
distinction follows [.NET XML array annotations](https://learn.microsoft.com/en-us/dotnet/standard/serialization/controlling-xml-serialization-using-attributes).
The map entry format is a neoCLR contract.

### XPath child paths and attributes

Both `XmlDocument` and `XmlElement` expose `XPathSelectElements` and
`XPathSelectAttributes`. The contacts sample queries a document whose root
belongs to the namespace `urn:contacts`.

```raven
let document = XmlSerializer.DeserializeDocument(encoded)!
let prefixes = HashMap<string, string>(StringComparer.Ordinal)
_ = prefixes.TryAdd("c", "urn:contacts")
for phone in document.XPathSelectElements("/c:contact/c:phones/c:phone", prefixes)! {
    Console.WriteLine(phone.Value)
}
let ids = document.Root.XPathSelectAttributes("@id")!
```

A relative child path starts at the receiver. From a document, its first
step matches the root element. From an element, it matches that element’s
children. A leading `/` starts at the document containing the element, or
at the top of a detached tree. `./` explicitly starts a relative path.
The element selector accepts `.` for the current element. Selecting elements
with `/` yields an empty sequence because the document itself is a distinct node.

Use `*` for any child element and end an attribute query with `@name`,
`@prefix:name` or `@*`. A prefix in the query binds to the supplied URI
regardless of the prefixes used in the document. An unprefixed name matches
only the empty namespace. The `xml` prefix is predefined. Namespace
declarations are excluded from attribute results. These name tests follow
the [XPath 1.0 namespace rules](https://www.w3.org/TR/1999/REC-xpath-19991116/#node-tests).

Use `//` to search anywhere in the tree and `.//` to search beneath the
current element. The contacts sample extracts the home phone this way:

```raven
let home = contacts.XPathSelectElements("//Phone[@Type='Home']")!
Console.WriteLine(home[0].Value)   // 206-555-0144
```

An element step accepts `[@name]` for attribute presence and
`[@name='value']` for ordinal, case-sensitive equality with the decoded
attribute value. Either quote style works. Consecutive predicates must all
match. A missing attribute fails both tests, including a comparison with an
empty string. Prefix bindings also apply to attribute names inside predicates.
For example, `group//c:phone[@p:type="Work"]/@id` returns the unqualified IDs
of matching phones below each group. `.//@id` includes the current element’s
own ID and IDs on descendants. Overlapping matches return each node once.

To select contacts by a child element’s value, put its name and a quoted
string inside the predicate. The contacts sample selects Patrick and prints
his two phone numbers.

```raven
let patrick = contacts.XPathSelectElements("//Contact[Name='Patrick Hines']")!
let phones = patrick[0].XPathSelectElements("*[@Type]")!
for phone in phones { Console.WriteLine(phone.Value) }
```

Any direct child with the specified expanded name can satisfy the predicate.
Its value includes decoded text from its entire subtree in document order.
Comparison is ordinal and preserves whitespace. An empty child matches
`[Name='']`; a missing child does not. Bind prefixes in child names exactly
as in path steps. For example, `[c:Name='Patrick Hines']` selects by a name
in the namespace bound to `c`. Child-value, attribute and positional
predicates run from left to right. See the [XPath 1.0 equality rules](https://www.w3.org/TR/1999/REC-xpath-19991116/#booleans).

A value predicate can follow a relative path of named child elements. The
contacts sample finds Patrick by following `Address/City` from each contact.

```raven
let islandContacts = contacts.XPathSelectElements("//Contact[Address/City='Mercer Island']")!
```

A contact matches if any of its addresses has a direct `City` child with the
requested value. Multiple matching cities still select the contact once. A missing
step yields no match, even for an empty comparison string. Each step can use its
own namespace prefix, as in `[a:Address/g:City='Mercer Island']`. The operand
supports named child steps joined by `/` and an optional final named attribute.

```raven
let homeContacts = contacts.XPathSelectElements("//Contact[Phone/@Type='Home']")!
```

This selects each contact once if any direct `Phone` child has a `Type`
attribute equal to `Home`. Use `[Phone/@Type]` to test for presence, including
an empty value. Use `[Phone/@Type='']` to require a present, empty attribute.
Attribute values are decoded before ordinal comparison. For a qualified
attribute, bind its prefix in the query namespace map, as in
`[Phones/Phone/@t:Type='Home']`. An unprefixed attribute matches the empty
namespace.

A child step can itself carry predicates. The contacts sample selects Patrick
because one of his phone elements satisfies the inner attribute test.

```raven
let homeContacts = contacts.XPathSelectElements("//Contact[Phone[@Type='Home']]")!
```

A path used without a comparison tests for existence. `[Phone]` matches a
contact with any direct phone element, even an empty one.
`[Phone[@Type='Home'][@active]]` requires both attributes on the same phone.
Inner positions count matching siblings of their own parent. For example,
`[Phone[1][@Type='Home']]` requires the first phone to be a home phone.
Named child steps can be nested up to 32 predicate levels. Deeper queries
return an `XPathError` with a nesting-limit message. Descendant searches inside a predicate operand and
steps after a terminal attribute remain unsupported.

On an element step, `[1]` selects the first matching child of each parent,
`[2]` the second, and `[last()]` the last. Positions are one-based unsigned
decimal integers. Zero and out-of-range positions select nothing. Text nodes
and children excluded by the name test do not count. The same per-parent
rule applies after `//`. See the [XPath 1.0 location path examples](https://www.w3.org/TR/1999/REC-xpath-19991116/#location-paths).

```raven
let firstPhones = contacts.XPathSelectElements("//Contact/*[@Type][1]")!
let lastPhones = contacts.XPathSelectElements("//Contact/*[@Type][last()]")!
```

In the sample, Patrick’s first and last numbers differ. Robin has one phone,
so both queries return that same phone for Robin. Predicate order matters:
`Phone[@Type='Work'][1]` selects the first work phone, whereas
`Phone[1][@Type='Work']` selects the first phone only if it is a work phone.

Both XPath selectors return a `Result` whose failure carries an
[XPathError record](/docs/api/System/Data/Xml/XPathError/). Match the failure
and read its `Message` property directly.

```raven
if root.XPathSelectElements(path) is Failure(let error) {
    Console.WriteLine(error.Message)
}
```

To migrate from the earlier union, replace `Failure(XPathError.InvalidExpression(let message))`
with `Failure(let error)` and use `error.Message`.

A valid path returns a snapshot, possibly empty. Elements appear in document
order and remain editable. Attribute values are captured in owner order and
then insertion order. Invalid syntax, an unbound prefix or a selector with
the wrong final step returns an `XPathError` describing the failure, even when an earlier
step has no matches. This subset uses the XML model’s ASCII name grammar.
General predicate expressions such as `last()-1`, functions other than
`last()`, predicates on attribute steps, explicit axes and XQuery remain unsupported.

### Remaining XPath gaps

The selectors return element or attribute snapshots. The following XPath 1.0
features remain outside the implemented subset.

| Area | Unsupported examples |
| --- | --- |
| Navigation | Parent (`..`), ancestor, sibling, following, preceding and namespace axes. Explicit axis names such as `child::Phone` are unsupported even when the abbreviated step works. |
| Node tests | `node()`, `text()`, comments, processing instructions and namespace wildcards such as `c:*`. The tree’s name grammar also limits which XML names a query can use. |
| Predicate operands | Descendant steps, wildcard child steps, and predicates attached to attributes inside an operand. Nested named child predicates have a 32-level limit. |
| Expressions | Parenthesized selections such as `(//Phone)[1]`, union (`|`), variables, boolean operators, arithmetic, relational operators and general comparisons between paths or scalar expressions. |
| Functions and results | Function calls other than the supported positional `[last()]`, including `position()`, `count()`, `contains()` and `normalize-space()`. There is no general scalar or mixed-node evaluation API. |

These gaps are recorded for future work. XPath 2.0 and later language features
and the separate XQuery language are also outside this implementation.
[XPath 1.0 specification](https://www.w3.org/TR/1999/REC-xpath-19991116/).

## Extracting phone numbers with patterns

The [contacts sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/xml-elements)
also reads the tree by matching its child nodes. The property pattern binds the
element name and text. The guard selects the two exact phone spellings in this
document, and `Some(let kind)` extracts the decoded `Type` attribute when present.

```raven
func PrintPhones(contact: XmlElement) {
    let homeName: XmlName = "Phone"
    let workName: XmlName = "phone"
    for node in contact.Nodes() {
        match node {
            XmlElement { Name: let name, Value: let number } phone when name == homeName || name == workName => {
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
`XmlValidationError`. The root remains attached for the lifetime of the document.
Use `Root` to edit it or serialize it separately.

[XmlDeclaration.Parse](/docs/api/System/Data/Xml/XmlDeclaration/) validates
a complete declaration. Its `Text` preserves the original spelling, quotes
and whitespace inside the delimiters. The version must be 1.0. Optional
`encoding` must specify UTF-8 (case-insensitive), followed by optional
`standalone='yes'` or `'no'`. Either optional field may be omitted.

`DeserializeDocument(text)` accepts one root and an optional declaration
at the start of the input. `SerializeDocument(document)` writes the declaration
only when present and adds a line break before the root by default. Pass
`indent: false` for compact output. Parsing discards whitespace between the
declaration and root.
The 1,024-byte limit includes the declaration and formatting. The general
`XmlSerializer.Serialize` and `SerializeToUtf8Bytes` data APIs use compact output. The element-only entry points
continue to read and write a bare root.

## Register an element converter

Use `XmlSerializerOptions.Converters.Add<T>(rootName, converter)` to map an
application value to one XML element. The first registration for the exact type
wins. Checking a mapping, reading or writing with these options freezes the
registrations. A later addition returns `XmlOptionsReadOnlyError`.

When you own the model, annotate a property with
`[XmlConverterAttribute(typeof(MassXmlConverter))]` to select its converter
even with default options. The converter needs a retained public parameterless
constructor. A property annotation takes precedence over an options
registration. Use options for external models or integration-specific formats.

The serializer supplies the element. A root value uses the registered name,
and a DTO property uses its mapped name and namespace. The converter reads or
writes the contents, including attributes. Reads can return
`XmlConverterReadError.InvalidValue(cause)` to preserve an application error
inside `XmlDeserializeError.Converter`.
The [shipping sample](../samples/shipping-labels/README.md#send-a-shipment-as-xml)
uses one converter for both positions.
