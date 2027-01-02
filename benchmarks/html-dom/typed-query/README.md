# Finding the selected pound option

The [Shipping retention fixture](../retention/measure.py) inserts 1,024 options immediately before the selected pound option. The rendered page is 42,345 bytes, with `lb` last among 1,026 price options. Every method starts from the same parsed, typed `priceUnit` select. Each run verifies that the fixture has exactly one selected option and checks the value `lb` and label `pound` after every lookup.

| Method | Scope and stopping condition |
| --- | --- |
| `select.Descendants<HtmlOptionElement>()` | Walk descendant rows in document order, resolve candidate element views, and stop at the first option with `IsDefaultSelected`. |
| `select.QuerySelector("option[selected]")` | Parse the selector on each call, then visit descendant elements until the selector matches. |
| `select.Options` | Walk direct options and options in immediate optgroups, skipping unrelated subtrees. Stop at the first option with `IsDefaultSelected`. |
| `select.DefaultSelectedOptions` | Use the same option and group scope as `Options`. Check the stored attribute on each candidate row and return the first marked option. |

On this flat menu the four searches return the same option. Its position forces a full menu scan. Finding the first match and proving uniqueness are different operations. The fixture check verifies uniqueness outside the timed interval.

## Measurements

Each engine ran three fresh processes on macOS ARM64 (Apple M1). Each process parsed the file and resolved the control once, warmed all four methods, then rotated their order for eight measured rounds. Each sample times a single lookup. Explicit collection before the lookup, validation, file I/O, parsing, ID lookup, console output and process startup are outside the stopwatch interval. Medians use all 24 samples per method and engine. Automatic collection during a lookup contributes to elapsed time.

The allocation column counts managed objects reported by the interpreter's cumulative `GC.AllocatedObjectCount`. It measures allocation traffic, including short-lived objects. Neither byte size nor JIT allocations are measured. The JIT timing builds use the same lookup code with the object counter disabled.

| Lookup | Demand JIT (ms) | SDK closed-world JIT (ms) | Interpreter (ms) | Interpreter objects |
| --- | ---: | ---: | ---: | ---: |
| `DefaultSelectedOptions` | 269.39 | 2.67 | 219.52 | 3 |
| `Options` | 374.50 | 32.00 | 304.93 | 1028 |
| `QuerySelector` | 810.52 | 33.98 | 659.94 | 2068 |
| `Descendants<T>` | 851.38 | 61.72 | 707.59 | 1028 |

The filtered collection allocated 3 tracked objects per first-match lookup in the interpreter, compared with 1028 for the `Options` loop. It checks attribute presence on the stored row and creates an option view only when the caller reads a match. Both lookups scan to the end of this fixture because the selected option is last.

Compared with filtering `Options` in the same run, the median lookup took 28.1% less time under demand JIT, 91.6% less under closed-world JIT and 28.0% less under the interpreter.

[Demand JIT samples](demand-jit.csv) · [SDK closed-world JIT samples](jit.csv) · [Interpreter samples](interpreter.csv)

## Passing a string or reusing a parsed selector

This comparison uses the `System.Web` assembly from `fc350b543` (SHA-256 prefix `b1e4c595c6b3`). Both overloads search the same menu for `option[selected]`. The selected `lb` is the last of 1,026 options. Parsing the form, finding the menu, and preparing the reusable selector happen once per process before timing.

Each of three fresh processes warms both lookups, then times eight pairs, alternating which overload runs first. After each pair a separate interval times one parse, and its result is checked outside that interval. Explicit GC precedes every sample. Every lookup is checked for value `lb` and label `pound`. The table gives medians over 24 samples per engine. Paired saving is the string lookup time minus the reused lookup time in the same round. The middle 50% shows the spread of those differences.

| Engine | String lookup (ms) | Reused lookup (ms) | Paired saving (ms) | Middle 50% of paired savings (ms) | Parse only (ms) |
| --- | ---: | ---: | ---: | ---: | ---: |
| demand-jit | 926.445 | 946.988 | +3.070 | -34.631 to +19.923 | 4.4010 |
| jit | 36.034 | 35.877 | -0.069 | -1.014 to +0.533 | 0.2760 |
| interpreter | 750.059 | 748.561 | +15.140 | -33.137 to +25.197 | 3.8006 |

The interpreter reported 2,069 tracked managed objects for the string call and 2,056 for the parsed call in every sample. Preparing the selector once allocated 13 objects, exactly the difference per subsequent lookup. Across N lookups the net saving is 13 × (N − 1) tracked objects for this selector. Both overloads still traverse the whole menu. The paired differences are sensitive to variation in that scan. The parse-only column measures the work avoided per repeat directly. These runs measure allocation counts on the interpreter only.

[Demand JIT samples](reuse-demand-jit.csv) · [SDK closed-world JIT samples](reuse-jit.csv) · [Interpreter samples](reuse-interpreter.csv)

Add `--selector-reuse` to each command below to run this comparison with an SDK containing `HtmlSelector.Parse`.

## Where the first-match allocations went

On this fixture all 1,026 option rows pass the tag check for `option[selected]`. At each of those rows the original matcher opened two `ArrayListIterator` objects, one for the empty ID test list and one for the attribute test list. Text rows and the select itself contribute none of those iterators. Indexing the already parsed tests removes 2 × 1,026 = 2,052 tracked objects per lookup.

| Change measured on the interpreter | String lookup | Reused selector | Parse alone |
| --- | ---: | ---: | ---: |
| Baseline | 2,069 | 2,056 | 13 |
| Index selector tests | 17 | 4 | 13 |
| Also return the first matching row directly | 14 | 1 | 13 |

The second change removes the first-match result list, its initial empty array and its first grown array. The remaining object in the successful parsed lookup is the returned typed element view. `QuerySelectorAll` still collects its results in document order. The string overload still parses its pattern at the call.

The intermediate interpreter build ran eight measured rounds. For the final build we repeated the paired string/parsed experiment above on all three engines, using the same fixture, CLI binaries and measurement boundaries. Each before/after figure is the median of 24 lookup samples in its own run. The object counts above were identical across all measured rounds of each build. Counts cover interpreter-tracked objects; the JIT columns measure elapsed time.

| Engine | String before → after (ms) | Reused before → after (ms) | Reused speedup |
| --- | ---: | ---: | ---: |
| demand-jit | 926.44 → 499.73 | 946.99 → 495.58 | 1.91× |
| jit | 36.03 → 5.79 | 35.88 → 5.44 | 6.60× |
| interpreter | 750.06 → 409.23 | 748.56 → 403.34 | 1.86× |

[Intermediate allocation samples](indexed-interpreter.csv) · [Final interpreter samples](optimized-interpreter.csv) · [Final closed-world JIT samples](optimized-jit.csv) · [Final demand JIT samples](optimized-demand-jit.csv)

Reproduce the final measurements with `--selector-reuse` and the optimized System.Web assembly (measured SHA-256 prefix `661ca5780f37`).

## Run with Neo.Benchmarking

Use a development SDK that ships Neo.Benchmarking. The default run measures
four lookup strategies. Pass `--selector-reuse` to measure string lookup,
preparsed lookup and parsing alone. Each isolated worker reads and verifies the
generated Shipping form before timing. A timed operation checks the returned
option or the parsed selector. Change fixture size with `--extra` and select
one case with `--filter`.

```sh
python3 measure.py --execution interpreter --output lookup.json
python3 measure.py --execution jit --selector-reuse --output reuse.json
```

The Python-driven control runs eight rotating rounds in the same process, forces
collection before each lookup and captures interpreter object counts. Use it
for allocation questions and comparisons with the historical CSVs. The
instrumented demand-JIT probe uses this control automatically.

## Reproduce the external control

From this directory, set `NeoClrBundleRoot` to a development SDK containing the typed queries, `DefaultSelectedOptions` and the inherited-interface constraint fix. The runner compiles the guest in a temporary directory. The first two commands use the measured SDK’s interpreter and closed-world JIT. For demand JIT use the demand-capable CLI and raised-budget compiler described in the [retention benchmark](../retention/README.md).

```sh
python3 measure.py --execution interpreter --allocation-control
python3 measure.py --execution jit --allocation-control
python3 measure.py --execution demand-jit --probe "$cli" "$instrumented_codegen" "$host"
```

The original four-method comparison measured the System.Web sources at `e1fc1e3db`. SHA-256 prefixes identify the System.Web assembly (`05b1f6988b8a`), SDK CLI (`cc643ea5fc0a`), SDK codegen (`11ffc4fa0800`), demand CLI (`3340f3d6e1ed`), raised-budget demand codegen (`5d7bd7ee4cd9`) and shared JIT host (`29c475a2e3ee`). The demand compiler uses the retention benchmark’s explicit-sweep instrumentation. Compare methods within each configuration.
