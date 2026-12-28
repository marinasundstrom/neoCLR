# Namespace scope in XML literals

Build `XmlMacroNames.rvnproj` and run the resulting assembly on the
interpreter and JIT. Exit code zero confirms that the serialized tree retains
expanded element and attribute names after parsing. The fixture covers a
declaration following its first use, default namespace inheritance and reset,
prefix shadowing and restoration, an entity reference in a namespace URI, and
the predefined `xml` prefix.

The handwritten lookup reuses an `XmlNamespace` for two names. It also checks
ordinal namespace equality and hashing, the empty namespace, invalid local
names, invalid XML characters, and the reserved namespace-declaration URI.

The [splice diagnostic fixture](../data-macro-splices/) checks the source locations of unbound identifiers in XML attributes and element content.
