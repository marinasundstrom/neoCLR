# Edit one Shipping option

The experiment reads Shipping’s quote form and changes the unselected FR option from “France” to “France & Monaco”, setting its boolean selected attribute. Both strategies start with the same parsed document and previously located target. The original form stays usable. The larger fixture inserts 32 sibling options in the same menu.

The rebuild creates a replacement option and passes all children to the existing menu factory, which copies their subtrees. It returns an independently owned menu. The shared version freezes the original row and attribute tables and adds one edit record represented by fields on a second storage view. Names, text and attribute lookups read through this view. The new document owns its façades and uses the existing DOM navigation and writer. The benchmark checks backing-table identity, original selection and label, document ownership through parent traversal, escaping, and identical menu serialization for both strategies. It also checks that a detached edited menu serializes identically and has no parent.

## Results

Apple M1. One warm-up pair and five measured pairs per size and engine, alternating which strategy went first. Edit time includes producing the resulting menu view. Render time covers a separate call to the existing HTML writer via ToHtmlString. File I/O, parsing, target discovery, setup, assertions and compiler startup are outside those intervals. Both arms use the benchmark copy of the DOM. Raw measurements are in [timings.csv](timings.csv).

| Options | Strategy | JIT edit (ms) | JIT render (ms) | Interpreter edit (ms) | Interpreter render (ms) | Tracked objects per edit¹ |
|---:|---|---:|---:|---:|---:|---:|
| 3 | Rebuild | 0.201 | 0.887 | 12.044 | 77.801 | 69 |
| 3 | Share | 0.040 | 0.809 | 3.769 | 77.714 | 4 |
| 35 | Rebuild | 1.180 | 7.897 | 69.436 | 500.501 | 330 |
| 35 | Share | 0.047 | 7.948 | 3.804 | 494.434 | 4 |

¹ Median tracked-object deltas from the interpreter. These exclude allocations outside its tracked object heap.

With only the returned menu held, the shared version keeps the entire form’s storage reachable. The instrumented demand JIT measured bytes released by dropping that final reference and explicitly collecting. A subsequent control sweep released zero objects and bytes in each case. The detached result had the same footprint as the rebuilt menu. These measurements describe the pinned runtime and its table capacities. [Retention results](retention.csv)

| Options | Rebuilt menu | Shared menu | Shared menu after detaching |
|---:|---:|---:|---:|
| 3 | 121,358 B | 637,287 B | 121,358 B |
| 35 | 644,506 B | 1,225,235 B | 644,506 B |

Sharing is useful while a framework already keeps the form alive and needs multiple readable versions. Detaching serves a different lifetime, such as a cached menu that outlives the page. Full serialization still visits the menu. The experiment handles a single edit to an option with one text child, preserving the row shape. Chained edits, inserting children, and moving selection from another option would need additional representation and tests.

## Reproduce

Use a development SDK containing the current HTML APIs. The runner patches and compiles a private copy of the HTML and DOM modules in a temporary directory, leaving the installed libraries untouched. Run from this directory.

```sh
python3 measure.py --execution jit --output reports
python3 measure.py --execution interpreter --output reports
python3 measure.py --execution interpreter --allocation-control
python3 measure.py --execution jit --probe "$cli" "$instrumented_codegen" "$host"
```

The default path runs four Neo.Benchmarking cases per size. Each report contains separate calibrated edit and render samples for rebuilt and shared menus. The fixture verifies both outputs before timing. Use the allocation control to reproduce the alternating paired samples and tracked-object deltas.

The historical timing runs used the macOS ARM64 development SDK runner with SHA-256 prefix `cc643ea5fc0a2963`. The byte probe uses the same [allocator instrumentation and explicit-sweep protocol](../retention/README.md) as the prior Shipping retention experiment. The interpreter allocation control also reports retained object counts.
