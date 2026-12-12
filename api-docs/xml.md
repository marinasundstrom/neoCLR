---
title: XML serialization
---
# XML serialization

The development [XmlSerializer](xref:System.Data.Xml.XmlSerializer) in
`System.Data.dll` writes and reads a small XML vocabulary for scalar values
and flat objects. It uses [XmlError](xref:System.Data.Xml.XmlError) for recoverable
failures. The document limit is 1,024 UTF-8 bytes including markup and escaping.

| Member | Behavior |
| --- | --- |
| `Serialize(value: Object) -> Result<string, XmlError>` | Write one element, without a declaration or BOM. |
| `SerializeToUtf8Bytes(value: Object) -> Result<byte[], XmlError>` | Copy the serialized text into a new owned array. |
| `Deserialize<T>(text: string) -> Result<T, XmlError>` | Require the root for T and consume the complete document. |
| `Deserialize<T>(bytes: ReadOnlySlice<byte>) -> Result<T, XmlError>` | Decode strict UTF-8, then apply the same mapping. |
| `Deserialize(text: string, type: TypeInfo) -> Result<Object, XmlError>` | Use a runtime type and return the mapped instance or boxed scalar. |

```raven
let source = "Å雪 &amp; <a>\r\n"
let Ok(bytes) = XmlSerializer.SerializeToUtf8Bytes(source) else { return Assert.True(false, "UTF-8") }
let Ok(restored) = XmlSerializer.Deserialize<string>(bytes[..]) else { return Assert.True(false, "Decode") }
```

The example is from the XML contract tests. Root names are `string`, `int` and
`boolean` for String, Int32 and Boolean. Booleans write lowercase words and also
accept 0 and 1. Integers use Int32.Parse. Text preserves whitespace, normalizes
literal CR and CRLF to LF and escapes carriage returns as `&#13;`. Input accepts
the five predefined entities and that decimal reference. Empty strings can use
`<string/>`. No general numeric entity expansion is provided.

For a nongeneric class derived directly from Object, use its simple type name
as the root and a child element per public read/write scalar property. Retain
properties and the public parameterless constructor for native execution.
All properties must occur once, in any order. Unknown or repeated elements reject.
The reader checks all values and trailing input before constructing the object.
Names start with an ASCII letter or underscore, followed by ASCII letters,
digits, underscores, dots or hyphens. Names are case-sensitive. Static properties
are skipped. Serialization order follows reflected property order.

| XmlError case | Meaning |
| --- | --- |
| `InvalidXml(message)` | Invalid encoding, unsupported syntax, malformed markup, forbidden characters, or missing, duplicate or unknown elements. |
| `TypeMismatch(message)` | A scalar could not be parsed for its element. |
| `UnsupportedMapping(message)` | Unsupported type or member, null member, missing metadata or failed reflection operation. |
| `LimitExceeded` | Input or escaped output exceeds the document bound. |

This first subset excludes declarations, attributes, namespaces, DTDs, external
references, comments, CDATA, nested objects, arrays, mixed content and nulls.
It does not resolve external resources. No XML formatter is enabled by default
in Neo.Web.
