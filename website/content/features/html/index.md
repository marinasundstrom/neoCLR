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

XML and HTML share the same structural principles. Elements have names and attributes, and their children can include both text and other elements in a defined order. That makes XML-style child and descendant traversal useful in HTML too. Each format has its own rules. In Shipping’s HTML, for example, `<input>` is a void element and the presence of `selected` gives an option its default selection.

Shipping renders two menus, one for the destination country and one for the price unit. After a rejected quote, the test needs to know whether `lb` is the only selected **price unit**. Parse the response once with `HtmlDocument.Parse(body)`. Traversal, selectors, and typed helpers all query the same tree. Choose the operation that expresses the scope of the question.

| What do you want to know? | What does the query visit, and when? |
| --- | --- |
| **Which controls are children of the form?** Use XML-style traversal when the parent-child relationship matters. | `form.Element("select")` checks direct children and stops at the first select. `form.Elements("select")` collects all direct selects immediately. If controls can be nested inside a wrapper, `form.Descendants("select")` searches the entire subtree and collects matches at the call. The typed variants `Elements<HtmlSelectElement>()` and `Descendants<HtmlSelectElement>()` walk the corresponding scope as you enumerate. Breaking early skips the rest, and enumerating again starts a fresh walk. |
| **Which destination options carry the selection attribute?** Use a DOM selector when the combination of ancestry, ID, and attribute identifies the elements. | Shipping uses `document.QuerySelectorAll("#country option[selected]")`. It parses the selector and walks the document at the call, collecting every matching option in document order. `QuerySelector` stops at the first match. On an element, selector results come from its descendants. On a document, the root is eligible too. |
| **Is pounds the only selected price unit?** Use the typed helper when the question is about a particular HTML control. | `document.GetElementById("priceUnit")` scans in document order and stops at the first matching ID. `select.DefaultSelectedOptions` checks direct options and options in immediate option groups as you enumerate. It skips unrelated subtrees and returns a typed view only for options with a `selected` attribute. |

Use `menu.QuerySelector("option[value='lb'][selected]")` to find a marked pound option when you already hold the price-unit menu. To prove that pounds is the only selection, the price-unit check needs to inspect every option in that control. Finding a selected `lb` alone would also pass a form that accidentally selected both `lb` and `kg`.

```raven
import System.Optional.*
import System.Web.Dom.*
import System.Web.Dom.Elements.*

func OnlyPoundsSelected(document: HtmlDocument) -> bool {
    let Some(control) = document.GetElementById("priceUnit") else { return false }
    if control is not HtmlSelectElement select { return false }
    var selectedCount = 0
    for option in select.DefaultSelectedOptions {
        if option.AttributeValue("value") is not Some("lb") { return false }
        selectedCount += 1
    }
    return selectedCount == 1
}
```

**What stays alive?** The parser reads the whole document up front. A lazy traversal or option collection keeps the source tree available for iteration. A collected result holds its matching element views, and even one view keeps the source tree alive for navigation. If a form test only needs a yes-or-no answer, return the boolean as above. If a component needs to keep the option and its contents after releasing the page, `option.Detach()` copies that subtree into independent storage. [Shipping form test](/features/neo-web/#test-the-rendered-shipping-quote-form) · [DOM API reference](/docs/api/System/Web/Dom/index.html)

If a test checks several responses, parse the selector once with `let pounds = HtmlSelector.Parse("option[value='lb'][selected]")!`. Reuse it as `document.QuerySelector(pounds)` on each response or `option.Matches(pounds)` on an individual candidate. Reuse saves selector parsing. Each operation still examines the tree you pass it.

If you already hold an option, `option.Matches("option[value='lb'][selected]")` checks whether that option is a marked pound option.

From a selected option, `option.ParentElement` returns the containing element, such as a `select` or `optgroup`. To find the select across an optional group, use `option.Closest("select")`. Use `option.Closest("form")` to find the enclosing form. Both check the option itself first and stop at the current tree’s root. Text nodes also expose their immediate parent. The document root’s `ParentNode` is the owning `HtmlDocument`. A standalone or detached root has no parent.
