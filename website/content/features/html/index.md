---
title: Stream, build and query HTML
---
# Stream, build and query HTML

A Shipping quote form can stream its list of price units, accept a selected option from a child component, and let an integration test inspect the rendered result. Choose the representation for the part of the page you are working on.

| When you need to… | Use |
| --- | --- |
| Emit a response once, in order, as values become available | `HtmlWriter` over the output stream |
| Return a component that a caller can inspect, reuse or insert | `html!` or `HtmlElement.Create` |
| Walk tag names, attributes and text in source order | `HtmlParser.Parse` and child or sibling traversal |
| Check which form options are selected | `HtmlDocument.Parse` and a scoped query |
| Include a component in a page that is already being streamed | `WriteNode` on the parent’s writer |

The `System.Web` assembly exposes `System.Web.Html` for parsing and writing and `System.Web.Dom` for inspecting the resulting tree.

## Stream directly to the response

When each option can be written as soon as its value is known, pass the response’s writer to the rendering function. For example, `WriteOption(writer, "kg", "Kilograms")` emits `<option value="kg">Kilograms</option>`.

```raven
import System.*
import System.IO.*
import System.Optional.*
import System.Result.*
import System.Web.Html.*

func WriteOption(writer: HtmlWriter, value: string, label: string) -> Result<unit, StreamError> {
    writer.StartElement("option")?
    writer.WriteAttribute("value", value)?
    writer.WriteText(label)?
    return writer.EndElement()
}
```

Create one `HtmlWriter(output, indent: false)` for the page. It borrows the stream and tracks open elements. Write attributes immediately after the start tag, then text or children. Pass decoded values to the writer. A label of `A & B` is written as `A &amp; B`. The caller owns flushing and closing the stream.

## Build a component as a tree

Return an `HtmlElement` when the parent needs to inspect or reuse a component before choosing where to render it. Reference the neoCLR macro project and import `Raven.Macros.*` to use `html!`. The following component returns one selected option. Its caller can read `option.AttributeValue("value")` or test `option.HasAttribute("selected")` before writing anything. [HTML macro project and runnable sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/html-macro)

```raven
import Raven.Macros.*
import System.Web.Dom.*

func SelectedUnit(value: string, label: string) -> HtmlElement {
    return html! { <option value=$value selected>$label</option> }
}
```

For programmatic construction, `HtmlElement.Create(name, attributes, children)` takes decoded attributes and ordered child nodes. It returns a construction error for invalid names, duplicate attributes or children on a void element such as `input`.

## Insert the subtree and keep streaming

Here the parent opens the select, streams the kilogram option, inserts the child component, then closes the select. The selected option is the only part built as a tree. The same writer can continue with the next control. If a caller needs the fragment as a string, `element.ToHtmlString()` applies the same escaping and returns a result with a 65,536-byte output limit.

For display, `element.ToHtmlString()` indents structural children by two spaces per level. Use `element.ToHtmlString(indentSize: 4)` for four spaces or `element.ToHtmlString(indent: false)` for compact HTML. Formatting uses LF without a trailing newline and preserves text, inline boundaries, and the contents of `pre` and `textarea`.

`HtmlWriter(output)` uses the same display formatting. It buffers each root until its closing tag because text written after a child can change where whitespace is safe. Use `HtmlWriter(output, indent: false)` to send bytes as each part of the page is written.


```raven
func WriteUnitMenu(writer: HtmlWriter) -> Result<unit, StreamError | HtmlWriteError> {
    writer.StartElement("select")?
    writer.WriteAttribute("name", "priceUnit")?
    WriteOption(writer, "kg", "Kilograms")?
    writer.WriteNode(SelectedUnit("lb", "Pounds"))?
    writer.EndElement()?
    return Ok(())
}
```

The rendered menu contains both options.

```html
<select name="priceUnit"><option value="kg">Kilograms</option><option value="lb" selected="">Pounds</option></select>
```

`WriteNode` checks the subtree before emitting any of it. If it returns `HtmlWriteError.InvalidNode`, the parent can write a fallback at the same position. A stream failure can leave partial output, so propagate the failure to the response owner and discard the writer.

## Read the structure of the markup

Use `HtmlParser.Parse` when you need tag names, ordered attributes and mixed text. The syntax tree normalizes tag names, decodes entities and skips comments. Child and sibling traversal creates structural views on demand.

```raven
import System.Web.Html.*

let syntax = HtmlParser.Parse("<P>A<br>B</P>")!
let paragraph = syntax.Root.Name!                       // "p"
let firstText = syntax.Root.FirstChild()!               // text node
let lineBreak = firstText.NextSibling()!.Name!          // "br"
```

To use selectors or typed elements later, pass the syntax tree to `System.Web.Dom.HtmlDocument.FromSyntax(syntax)`. Both views share the same storage. [HTML format API](/docs/api/System/Web/Html/index.html)

## Query a rendered response

In an integration test, parse the response body once and query the resulting document. For the menu above, this check succeeds only when exactly one option is selected and its value is `lb`.

```raven
import System.Web.Dom.*
import System.Web.Html.*

func OnlyPoundsSelected(body: string) -> Result<bool, HtmlParseError | HtmlSelectorError> {
    let document = HtmlDocument.Parse(body)?
    let selected = document.QuerySelectorAll("select option[selected]")?
    var count = 0
    for option in selected {
        if option.AttributeValue("value") is not Some("lb") { return Ok(false) }
        count += 1
    }
    return Ok(count == 1)
}
```

Use `QuerySelector` when the first match is enough and `QuerySelectorAll` when the number of matches matters. Parsing retains the full tree and expects one explicitly nested root. Shipping’s integration test finds the price-unit control by ID, matches it as an `HtmlSelectElement`, and iterates its typed `Options`. Each option’s `IsDefaultSelected` reports the presence of the `selected` attribute. [Shipping form test](/features/neo-web/#test-the-rendered-shipping-quote-form) · [DOM API reference](/docs/api/System/Web/Dom/index.html)

A parsed document owns one node tree. Its root, child elements and selector results have their tag-specific types when you access them. For example, an option returned as `HtmlElement` can be matched directly with `is HtmlOptionElement` after importing `System.Web.Dom.Elements.*`. Use `form.Element<HtmlSelectElement>()` for the first direct select or `form.Descendants<HtmlSelectElement>()` to enumerate nested selects on demand. Keeping an element view keeps its document storage alive. When a component or cache only needs the option, keep `option.Detach()`. The copy has its own tree, including the option’s attributes and text.

From a selected option, `option.ParentElement` returns the containing element, such as a `select` or `optgroup`. Text nodes support the same navigation. The document root’s `ParentNode` is the owning `HtmlDocument`. A standalone or detached root has no parent.
