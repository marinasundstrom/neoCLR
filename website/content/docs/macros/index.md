# Macros

Raven loads macros into the compiler on .NET. A macro validates or transforms its input at build time and emits Raven code for the neoCLR application.

## Collection queries

`query! { from item in items where item.Active select item.Name }` expands to the [System.Linq](xref:System.Linq) collection operators. Import `Raven.Macros.*` and `System.Linq.*`. Omitting `where` projects every element. [Collection queries](/features/collections/#filter-and-transform)

## JSON and XML

Use `json!` to construct a JSON object or `xml!` to construct an XML element. The compiler validates the literal structure and emits node construction calls. A JSON value splice can supply an existing node. [JSON macro example](/docs/json.html#query-a-json-literal) · [XML macro example](/docs/xml.html#query-an-xml-literal)

## HTML elements

Reference the neoCLR macro project and import `Raven.Macros.*` to use `html!`.
The expression returns an [HtmlElement](/docs/api/System/Web/Dom/HtmlElement/) that you can query directly.
Write one root element. Use `$name` or `${expression}` in text and attribute values.
The compiler emits `HtmlElement.Create` calls. Interpolated labels become text nodes, so angle brackets in a label stay part of its text.
Import `System.Web.Dom.Elements.*` to match a concrete type such as `HtmlOptionElement`.
Pass the resulting node to `HtmlWriter.WriteNode` to write it into a larger page. [Stream, build and query HTML](/features/html/)

```raven
let label = "Tea & <coffee>"
let option = html! { <option selected>$label</option> }
let selected = option.HasAttribute("selected")
```

## Timing a block

`stopwatch!` measures a block of Raven code and reports the elapsed time when control reaches the end of the block. Use [Stopwatch](/docs/stopwatch.html) directly when the application needs the duration as a value.

## Application and provider macros

The Field Notes application defines `template!` to emit writer calls for its post list. [HTML template example](/raven/#macros-in-raven)

The PostgreSQL `sql!` prototype accepts a SELECT projection and emits a [SqlStatement](/docs/api/System/Data/Sql/SqlStatement/) with positional values. Each braced value expression supplies a parameter. The SQL grammar and scope belong to the provider.
