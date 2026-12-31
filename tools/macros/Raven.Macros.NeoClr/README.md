# Raven macros for neoCLR

This project collects experimental macros that emit code for neoCLR. Reference
the project from the consuming Raven project and import `Raven.Macros.*`. The
current C# Raven compiler builds and loads the macro on .NET. Only the expanded
Raven code and its neoCLR dependencies run in the application.

`stopwatch!` times an ordinary block and prints a duration when execution
reaches the end of the block. An optional message can use Raven interpolation
and the `{time}` placeholder. A return, break or terminal fault that leaves the
timed block skips the report. The .NET macro uses `finally` for its report.
See the [stopwatch demo](../../../samples/stopwatch/Main.rvn).

[JsonMacroDemo](../../../samples/json-macro/) uses `json!` to construct a
`System.Data.Json.JsonObject`. Use `$name` or `${expression}` in a value
position to map a supported value to a node, or inside a quoted value to interpolate
text. JSON property names are literal. The expansion constructs objects and arrays directly. Numeric literals are validated by the compiler and keep their original spelling in `JsonNumber.Text`. Splicing an existing JSON node preserves its identity.

[XmlMacroDemo](../../../samples/xml-macro/) uses `xml!` to construct a
`System.Data.Xml.XmlElement` from a single root. Attributes
interpolate text, and element content can include strings and detached elements.
The XML writer escapes text when serializing the resulting tree. Literal `xmlns` and `xmlns:prefix` declarations scope names to a subtree.
Namespace URIs must be known at compile time. Serialization preserves expanded
names and may choose fresh prefixes. Comments, XML declarations and CDATA are
outside the macro grammar.

Both macros diagnose malformed literal syntax during compilation. An unknown
identifier in an XML attribute or element-content splice points to its use in
the literal. The expansions
use checked extraction for runtime operations. For input that can exceed document
limits, fail object mapping or violate XML content rules, use the underlying
serializer or node factories directly to handle their typed failures.

[HtmlMacroDemo](../../../samples/html-macro/) uses `html!` to construct a
`System.Web.Dom.HtmlElement`. Write a single root with explicitly nested tags.
HTML void elements such as `input` need no closing tag. Attributes can be
boolean, quoted or unquoted. Use `$name` or `${expression}` in element text or
as an attribute value. Quote an attribute when mixing literal text and splices.
The macro validates literal markup during compilation and emits `HtmlElement.Create` calls. Splices supply decoded text or attribute values. The writer escapes those values when it emits HTML.

[QueryMacroDemo](../../../samples/query-macro/) uses `query!` to filter and project
an in-memory iterable. It shares the `from … in … [where …] select …` grammar
with Raven’s .NET macro and expands to neoCLR’s deferred `Filter` and `Map` operators.
