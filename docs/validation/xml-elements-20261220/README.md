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
