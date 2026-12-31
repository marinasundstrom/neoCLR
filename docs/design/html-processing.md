# HTML processing and DOM storage

Shipping reads an HTTP response, locates a select element and checks which option carries the selected attribute. That operation needs tree order, tag names and a few attributes. It needs a decoded string only for the values it inspects. The public node and element types let us express those requirements independently of the parser's storage model.

## Architecture decision

Use one document-owned tree with overlapping node and element views. The format parser, writer and internal row storage live in `System.Web.Html`. The format-level syntax tree exposes normalized tag names, ordered attributes, text, and child and sibling traversal. `HtmlDocument.FromSyntax` uses that same storage for DOM navigation. The DOM and selector contracts live in `System.Web.Dom` in the same assembly. The parser owns the representation. It can change the layout of its rows, strings and attribute storage independently of the public DOM. The library stores parsed or constructed content in preorder rows with a separate attribute table. The earlier source-span implementation remains available as a benchmark prototype.

Prefer read-only interfaces for the public contracts. In the public API, `HtmlElement` extends `HtmlNode`, so a writer or component that accepts a node can also accept an element. An element-specific contract such as `HtmlOptionElement` extends the element contract. Keep the built-in façade implementations closed and the row types concrete and internal. Factories, builders and the parser choose implementations. A component can depend on the smallest interface it needs.

| View | What a caller can do |
| --- | --- |
| Node | Walk children and siblings in document order, including interleaved text and elements. A node representing an element can project to an element view. |
| Element | Read the tag and attributes, run element queries and return to the same node. Traversing children or filtering by tag can operate directly on the storage. |
| Typed element | Pattern-match the returned view for tag-specific behavior, such as reading an option's selected state. Standard types belong under `System.Web.Dom.Elements`. Custom and unknown tags still support the generic element API. |

A view identifies a node by its owning document and its position within that document. Projecting an option to a node and back preserves that identity. Callers need no guarantee that successive projections reuse the same wrapper object. Parsing records the tag name in the row. When navigation or a query returns an element, it creates the corresponding standard view by default. A query can inspect the tag and attributes of rows it passes without creating views for them.

Ownership is part of the API. A retained view keeps its document alive. `HtmlElement.Detach()` copies the subtree’s rows and attribute entries into independent tables so the source can be collected. The two trees can share immutable strings and attribute values. The [selected-option benchmark](../../benchmarks/html-dom/retention/README.md) exercises the difference for one option. A writer should be able to consume either a view or a detached subtree in document order, while direct writer calls continue to support pages that need no tree.

## Query evaluation

Typed results and evaluation order are separate API choices. `Nodes()` walks direct children and creates a view as each child is accessed. `QuerySelector` stops at the first matching row. `QuerySelectorAll` scans its scope and returns a snapshot of typed matches in document order.

## Rendering from a component framework

A server-rendered component can accept a writer and emit its part of a page. Its parent owns the surrounding markup and destination. Components can also return or accept a subtree when callers need to inspect, compose or reuse content. Both operations can occur in the same response. For example, given an open writer and an option supplied by a child component:

```raven
writer.StartElement("select")!
writer.WriteAttribute("name", "priceUnit")!
writer.WriteNode(option)!
writer.EndElement()!
```

Only `option` needs a node representation. A component that emits a long list can write one option at a time. Production renderers should propagate stream failures and invalid-subtree errors to the response owner. The owner decides how to handle a response whose first bytes have already been sent.

For an interactive framework, component identity, stable keys, event subscriptions and change tracking belong to its rendering contract. A compact parsed-document index can identify a node within one document. Matching a component across successive renders requires an identity that survives edits and reordering. Keep those lifetimes separate when evaluating a render-tree or hydration design.

## How other libraries handle the work

| Library | Implementation choice | Implication for neoCLR |
| --- | --- | --- |
| AngleSharp (.NET) | Its element constructor creates an attribute map. The element caches the child-element collection and class-token list on first access. [Element source](https://github.com/AngleSharp/AngleSharp/blob/devel/src/AngleSharp/Dom/Internal/Element.cs) | Laziness can apply to individual views of an existing node. A common query should not require allocating every convenience collection exposed by the API. |
| scraper and ego-tree (Rust) | The document uses a vector-backed tree with ID links. An element reference wraps an existing node reference after checking its kind. [Document](https://github.com/rust-scraper/scraper/blob/master/scraper/src/html/mod.rs) · [Tree storage](https://github.com/rust-scraper/ego-tree/blob/master/src/lib.rs) · [Element reference](https://github.com/rust-scraper/scraper/blob/master/scraper/src/element_ref/mod.rs) | A document-owned table and a small handle can support repeated navigation. Resolving a typed element can reuse the same row and attribute range. |
| net/html (Go) | Its tree uses a generic node with parent, child and sibling pointers, a tag atom and an attribute slice. Its tokenizer can expose byte slices valid until the next token, or return an owned token. [Node source](https://github.com/golang/net/blob/master/html/node.go) · [Tokenizer](https://pkg.go.dev/golang.org/x/net/html#Tokenizer) | A tag ID can serve both name matching and typed projection. A streaming API needs a clear rule about how long callers may keep returned text. |
| lol_html (Rust) | The rewriter can scan tag names and switch to full tokenization when a selector needs attributes or a handler needs content. It retains parsing context across input chunks. [Parser source](https://github.com/cloudflare/lol-html/blob/master/src/parser/mod.rs) · [Authors’ design account](https://blog.cloudflare.com/html-parsing-2/) | A one-pass transform can emit output before the full document arrives. It has a different contract from a retained tree that supports arbitrary later queries. |

## First experiment

The [Shipping node-table prototype](../../benchmarks/html-dom/README.md) implements this comparison with lazy element and option façades. Its harness checks both readers on the same captured response and measures allocation, retention and query time.

The original baseline reader eagerly constructed each concrete element and initialized child and attribute lists, including on leaves. Its first-match selector already stops the traversal at a match. Its all-match query returns a snapshot. Preserve those observable behaviors when comparing representations.

Prototype a document that owns UTF-8 input plus tables of nodes and attributes. Record node kind, tag ID or unknown name, navigation indices and value ranges. Let selectors inspect the rows directly. Decode an entity-containing value when requested. A typed option view can read its selected attribute from the same row. Define how a caller detaches a small result, since a retained view may keep the entire input alive.

Compare against one smaller change first: defer allocating the existing child and attribute lists until the first append. That isolates the cost of empty collections from the cost of element objects. Keep the writer's incremental interface as the baseline for output that never needs a retained tree.

| Workload | What to measure |
| --- | --- |
| Parse the Shipping quote response and discard it | Parse time, allocations and allocated bytes per input byte |
| Find the selected option once, then repeat against the same document | Time to first result, repeated query time, and allocations per query |
| Keep one option from a large document, release everything else | Retained bytes after collection, with a view and with a detached result |
| Write the complete tree, including mixed text and escaped attributes | Output equality, time to first byte, total time and peak live memory |

Use identical UTF-8 inputs, parsing rules, results and runtime settings for each comparison. Include a large option list, sparse attributes, unknown tags and non-ASCII text with entities. Measure startup separately from warmed operations. These are candidate experiments; none of the other runtimes' performance results establishes a speedup on neoCLR.

## Editing a parsed component

The Shipping country menu exercises file-based binding alongside compile-time construction with `html!`. The sample rebuilds option values and child lists in application code. Its source markers identify the original region because the normalized DOM has no source ranges. [Country binding and timing boundaries](../../benchmarks/html-dom/shipping-menu/README.md)

A future edit API could return a new root while sharing unchanged storage. A focused experiment would replace one label in a large form, then check the original and new label, parent navigation in each document, allocation during the edit, and retained bytes after dropping the original root. A detached subtree should still allow independent ownership. The existing contiguous row representation and per-document parent views make sharing a storage design question as well as an API naming decision.
