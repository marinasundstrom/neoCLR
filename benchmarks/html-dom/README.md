# A node table and lazy HTML element views

This experiment compares Shipping's pre-migration `System.Web.Html.HtmlDocument` with a read-only parser whose only tree is a document-owned table. It runs both on neoCLR in the same process, with identical UTF-8 input. The experiment is outside the runtime library.

## Representation

The reader appends element and text rows in preorder. Each row has five integers: a byte range in the original input, an attribute range, and the index immediately after its subtree. Attributes occupy a separate flat table of four-integer name and value ranges. The first child follows its parent; its subtree boundary leads to its next sibling. The reader fills in the boundary when the closing tag arrives, then hands the tables to the document.

A node view holds the document and its position. `FirstChild` and `NextSibling()` return one view at a time, including text. `AsElement()` succeeds for an element row. `AsOption()` adds option-specific access to the same row. The scanner can skip nonmatching rows before constructing a view. Attribute lookup uses the first matching name, and text and attribute values are decoded when requested. A view keeps its document and source alive. Repeated view requests can allocate fresh wrappers; consumers should use the document and row for identity.

The prototype implements the traversal and typed façade needed for this comparison. The production library provides broader selectors, a full tag hierarchy, construction and writer integration. The experimental reader follows its explicitly nested grammar, void-element rules, entity decoding and nesting bound. Keeping the reader local permits a comparison without changing the eager implementation.

## Workload

`shipping.html` is the response body captured from the in-process Shipping factory for a POST to `/quote` with `country=SE&weight=0&priceUnit=lb`. The English response has status 400 and contains 1,385 UTF-8 bytes. Capturing the response once excludes HTTP dispatch, rendering, resource loading and disk I/O from the measured regions.

Each query finds `priceUnit`, verifies it is a select, visits descendant options, and requires exactly one selected option with value `lb` and label `pound`. The eager version uses Shipping's existing descendant snapshot. The prototype walks matching rows and resolves just the option façades used by the query. These are end-to-end operation comparisons that include both storage and traversal differences.

Before timing, the program compares both trees recursively, including decoded text, eager attributes and mixed child order. It also checks an unknown tag, UTF-8 text, entities, duplicate and boolean attributes, and corresponding byte offsets on malformed input. Six paired rounds alternate execution order. Each measures one parse, the first query on that document, and eight further queries. The first pair warms both paths. Stopwatch ticks are 100 ns. Allocation counts are deltas from `GC.AllocatedObjectCount`. Separate forced-collection checks hold either the whole root or just the selected option. After parser and query frames return, each check measures the increase in tracked heap objects with the input already retained.

## Shipping results

Two independent interpreter processes on macOS 27.0.1 arm64 used the same compiled executable and bundle. The table shows medians across the ten measured pairs after dropping each process’s first pair. Each repeated-query sample is the eight-query batch divided by eight. [Raw timing and allocation samples](measurements.csv)

| Operation | Eager time | Node-table time | Eager tracked allocations | Node-table tracked allocations |
| --- | ---: | ---: | ---: | ---: |
| Parse the Shipping form | 441.3 ms | 310.6 ms | 321 | 17 |
| Find and check the selected option once | 53.6 ms | 26.1 ms | 58 | 5 |
| Repeat the same query, per query | 57.8 ms | 29.2 ms | 58 | 5 |

The allocation counts were identical in every round. Timings varied: parse samples ranged from 239–844 ms eager and 185–421 ms with the node table. These wall-clock results describe one small form on the interpreter. They do not measure JIT throughput or isolate the cost of type resolution from deferred decoding and snapshot creation.

| Object held after collection | Eager additional live objects | Node-table additional live objects |
| --- | ---: | ---: |
| Document root | 224 | 6 |
| Selected option alone | 8 | 6 |

Both processes produced the same retention counts. The eager option retains its own subtree. The option façade keeps the entire table and original string reachable, even though its retained **object count** is small. The input string was already live in this benchmark. The counters do not report retained bytes, the capacity of the backing arrays, or GC pause time. The [selected-option retention benchmark](retention/README.md) measures bytes on larger Shipping forms and also tests detaching the option.

The baseline source revision was `67c6108184`. SHA-256 fingerprints of the input and measured binaries:

| Input | SHA-256 |
| --- | --- |
| Shipping response | `d62af53748e6ac50d412f6cd6519dbf9532a11f703d5fd04713b2b3cc72bed83` |
| System.Web.dll | `c73f4be51218fa25fe598bb2a72437c764ed4f805a33a01a05975521fec8d6fe` |
| neoCLR interpreter | `cc643ea5fc0a29637a3bbd6dbab092988889619a108e1b65bd1f9fd62f44b2cc` |

## Reproduce

To reproduce the eager baseline, use the harness from `6cec8a106` with a development bundle containing the pre-migration System.Web.dll fingerprinted above. The current library also uses row-backed elements.

```sh
"$NeoClrBundleRoot/bin/rvnc" neoclr --project HtmlDom.rvnproj
lib="$NeoClrBundleRoot/lib"
"$NeoClrBundleRoot/bin/neoclr" run bin/neoclr/HtmlDom.dll \
  --execution interpreter --instructions 500000000 \
  --system "$lib/System.runtime.neox" --object-root "$lib/System.Runtime.dll" \
  --module "$lib/System.Runtime.dll" --module "$lib/System.Data.dll" \
  --module "$lib/System.Networking.dll" --module "$lib/System.Web.dll"
```
