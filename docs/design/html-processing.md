# HTML processing and DOM storage

Shipping reads an HTTP response, locates a select element and checks which option carries the selected attribute. That operation needs tree order, tag names and a few attributes. It needs a decoded string only for the values it inspects. The public node and element types let us express those requirements independently of the parser's storage model.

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

Keep the current reader as the baseline. It eagerly constructs each concrete element and initializes child and attribute lists, including on leaves. Its first-match selector already stops the traversal at a match. Its all-match query returns a snapshot. Preserve those observable behaviors when comparing representations.

Prototype a document that owns UTF-8 input plus tables of nodes and attributes. Record node kind, tag ID or unknown name, navigation indices and value ranges. Let selectors inspect the rows directly. Decode an entity-containing value when requested. A typed option view can read its selected attribute from the same row. Define how a caller detaches a small result, since a retained view may keep the entire input alive.

Compare against one smaller change first: defer allocating the existing child and attribute lists until the first append. That isolates the cost of empty collections from the cost of element objects. Keep the writer's incremental interface as the baseline for output that never needs a retained tree.

| Workload | What to measure |
| --- | --- |
| Parse the Shipping quote response and discard it | Parse time, allocations and allocated bytes per input byte |
| Find the selected option once, then repeat against the same document | Time to first result, repeated query time, and allocations per query |
| Keep one option from a large document, release everything else | Retained bytes after collection, with a view and with a detached result |
| Write the complete tree, including mixed text and escaped attributes | Output equality, time to first byte, total time and peak live memory |

Use identical UTF-8 inputs, parsing rules, results and runtime settings for each comparison. Include a large option list, sparse attributes, unknown tags and non-ASCII text with entities. Measure startup separately from warmed operations. These are candidate experiments; none of the other runtimes' performance results establishes a speedup on neoCLR.
