# Finding the selected pound option

The [Shipping retention fixture](../retention/measure.py) inserts 1,024 options immediately before the selected pound option. The rendered page is 42,345 bytes, with `lb` last among 1,026 price options. Every method starts from the same parsed, typed `priceUnit` select. Each run verifies that the fixture has exactly one selected option and checks the value `lb` and label `pound` after every lookup.

| Method | Scope and stopping condition |
| --- | --- |
| `select.Descendants<HtmlOptionElement>()` | Walk descendant rows in document order, resolve candidate element views, and stop at the first option with `IsDefaultSelected`. |
| `select.QuerySelector("option[selected]")` | Parse the selector on each call, then visit descendant elements until the selector matches. |
| `select.Options` | Walk direct options and options in immediate optgroups, skipping unrelated subtrees. Stop at the first option with `IsDefaultSelected`. |

On this flat menu the three searches return the same option. Its position forces a full menu scan. Finding the first match and proving uniqueness are different operations. The fixture check verifies uniqueness outside the timed interval.

## Measurements

Each engine ran three fresh processes on macOS ARM64 (Apple M1). Each process parsed the file and resolved the control once, warmed all three methods, then rotated their order for six measured rounds. Each sample times a single lookup. Explicit collection before the lookup, validation, file I/O, parsing, ID lookup, console output and process startup are outside the stopwatch interval. Medians use all 18 samples per method and engine. Automatic collection during a lookup contributes to elapsed time.

The allocation column counts managed objects reported by the interpreter's cumulative `GC.AllocatedObjectCount`. It measures allocation traffic, including short-lived objects. Neither byte size nor JIT allocations are measured. The JIT timing builds use the same lookup code with the object counter disabled.

| Lookup | Demand JIT (ms) | SDK closed-world JIT (ms) | Interpreter (ms) | Interpreter objects |
| --- | ---: | ---: | ---: | ---: |
| `Options` | 369.35 | 34.56 | 300.98 | 1028 |
| `QuerySelector` | 795.73 | 36.77 | 670.41 | 2068 |
| `Descendants<T>` | 833.48 | 66.79 | 734.23 | 1028 |

The typed option collection was fastest in all three configurations. It jumps from each option row to the end of that option’s subtree. General descendant traversal also visits text rows and resolves candidate element types. The selector checks its pattern against each candidate and parses the pattern on every lookup. Its interpreter allocation count was about twice the count for the two typed loops. The counts alone do not attribute allocations to individual instructions.

[Demand JIT samples](demand-jit.csv) · [SDK closed-world JIT samples](jit.csv) · [Interpreter samples](interpreter.csv)

## Reproduce

From this directory, set `NeoClrBundleRoot` to a development SDK containing the typed queries and the inherited-interface constraint fix. The runner compiles the guest in a temporary directory. The first two commands use the measured SDK’s interpreter and closed-world JIT. For demand JIT use the demand-capable CLI and raised-budget compiler described in the [retention benchmark](../retention/README.md).

```sh
python3 measure.py --execution interpreter
python3 measure.py --execution jit
python3 measure.py --execution demand-jit --probe "$cli" "$instrumented_codegen" "$host"
```

Measured against the System.Web sources at `5c4b24660`. SHA-256 prefixes identify the System.Web assembly (`52611baca5c0`), SDK CLI (`cc643ea5fc0a`), SDK codegen (`11ffc4fa0800`), demand CLI (`3340f3d6e1ed`), raised-budget demand codegen (`5d7bd7ee4cd9`) and shared JIT host (`29c475a2e3ee`). The demand compiler uses the retention benchmark’s explicit-sweep instrumentation. Compare methods within each configuration.
