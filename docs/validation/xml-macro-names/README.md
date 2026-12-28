# Namespace scope in XML literals

Build `XmlMacroNames.rvnproj` and run the resulting assembly on the
interpreter and JIT. Exit code zero confirms that the serialized tree retains
expanded element and attribute names after parsing. The fixture covers a
declaration following its first use, default namespace inheritance and reset,
prefix shadowing and restoration, an entity reference in a namespace URI, and
the predefined `xml` prefix.
