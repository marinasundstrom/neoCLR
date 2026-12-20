# Editable XML elements — 2026-12-20

Like the JSON node API, System.Data.Xml exposes an in-memory representation
and serializer entry points. Element lookup, descendant text, setting a child
value, and setting or removing an attribute follow LINQ to XML conventions.
The neoCLR tree requires explicit detachment before moving a node. This
preserves the identity of the edited node and avoids implicit subtree copies,
at the cost of an extra call when moving an existing child. Direct-child
enumeration returns an ordered snapshot, so edits do not invalidate iteration.
[LINQ to XML tree modification](https://learn.microsoft.com/en-us/dotnet/standard/linq/modify-elements-attributes-nodes-xml-tree).

On macOS ARM64, stable Raven main compiled the library and consumer. All six
XML serializer cases passed on the interpreter and JIT, including mixed-content
round trips, ownership and mutation, invalid input and the escaped byte limit. The attribute case verified snapshot isolation, insertion
order, decoded entities, empty values and an element without attributes.
The standalone sample printed id=42 followed by the same edited catalog on both engines.

XmlElement.Attributes follows LINQ to XML’s parameterless enumeration shape
and insertion order. neoCLR materializes read-only name/value snapshots at
enumeration request time. This costs storage proportional to the attribute
count and lets callers inspect the original values while updating the tree.
[.NET XElement.Attributes](https://learn.microsoft.com/en-us/dotnet/api/system.xml.linq.xelement.attributes).

[Tests](../../../runtime/System.Data/test/XmlSerializerTests/Tests.rvn).
[Consumer](../../../samples/xml-elements/Main.rvn).
[Supported XML syntax and bounds](../../../api-docs/xml.md#editable-element-trees-development).

### Document and mixed-node contract

Like LINQ to XML, the document exposes its declaration separately from the
child-node sequence. neoCLR requires one root at construction and supports
XML 1.0 with optional UTF-8 encoding and optional standalone. Preserving the
validated declaration spelling allows a round trip without manufacturing a
declaration for bare input. Element serialization remains available separately.
[.NET XDocument.Declaration](https://learn.microsoft.com/en-us/dotnet/api/system.xml.linq.xdocument.declaration).
[XML declaration grammar](https://www.w3.org/TR/xml/#NT-XMLDecl).

Stable Raven main compiled the document API and updated sample on macOS ARM64.
All eight XML tests passed on the interpreter and JIT, including node order and
identity, snapshot membership, declaration presence, exact spelling, strict UTF-8
byte round trips, malformed declarations, document ownership and the combined
byte limit. The sample printed the same mixed content and declared document
on both engines. RavenDoc verified the native snapshot and source fingerprints.

### Nested construction

The contacts example uses the nested shape of LINQ to XML functional
construction. Raven propagates invalid input through Result. Each factory call
adopts detached element references only after validating every input, so a failed
construction leaves ownership unchanged. Elements keep identity and immutable
attributes can be reused. Duplicate attributes and repeated children reject.
[.NET functional construction](https://learn.microsoft.com/en-us/dotnet/standard/linq/functional-construction).

On macOS ARM64, all nine XML tests passed on the interpreter and JIT.
The atomicity case reuses a detached child after duplicate attributes,
repeated or attached children, invalid text, and unsupported content. Both
engines serialized the full contacts sample with the exact phone names,
attribute values, address fields and order supplied by the author.

The sample uses Raven main 45a30f5dc for propagation inside nested array
literals. A separate native probe evaluated numbered arguments and elements.
Both engines produced the sequence 1, 2, 3 followed by the enclosing call on
success. A failure at 2 skipped 3 and the call. Propagation preserved error 2
and unwrap-or-fail reported a carrier fault. The generated API reference and
source fingerprints passed the snapshot check.
