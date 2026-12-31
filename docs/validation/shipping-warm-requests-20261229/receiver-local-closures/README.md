# Receiver-local interface closures during catalogue construction

A Shipping source row can have hundreds of closed variant-interface targets. Each question needs the same set of substituted interface views of that receiver. The [construction profile](../catalogue-construction/README.md) measured 2,179,000 requests for that set across 3,291 distinct receivers in the variant phase.

**Receiver-local reuse is the preferred experimental construction policy.** Preparation saved 4.49 and 5.46 CPU seconds in the paired runs (31% and 40%). Both policies served byte-identical pages and the SEK 120.00 PostgreSQL quote. Elapsed time to the quote improved by 4.12 seconds in the first pair and increased by 22.70 seconds in the second. These runs establish a builder improvement. Overall readiness remains dominated by other preparation, and the next investigation should profile the entire launch before considering further catalogue tuning.

## What changed on Shipping

| Detailed builder measurement | Direct | Receiver-local |
| --- | ---: | ---: |
| Variant closure requests | 2,179,000 | 36,003 |
| Variant uncached traversals | 2,179,000 | 36,003 |
| Ordinary closure requests | 3,303 | 0 |
| Ordinary uncached traversals | 3,303 | 0 |
| Composition closure requests | 10,483 | 10,483 |
| Composition uncached traversals | 10,483 | 10,483 |
| Scoped allocation and reallocation calls | 50,857,925 | 10,028,336 |
| Cumulative requested bytes | 7,242,265,315 | 1,352,378,049 |
| Variant-phase requested bytes | 6,894,068,370 | 1,013,243,753 |
| Peak net live bytes above builder entry | 209,279 | 209,279 |
| Peak net live bytes above a row’s entry | 21,261 | 25,809 |
| Maximum bytes owned by a prepared receiver slot | 0 | 5,392 |
| Prepared receiver slots released | 0 | 3,303 |
| Final catalogue and handle map (bytes) | 71,576 | 71,576 |

In the variant phase, row-local reuse avoided **2,142,997 closure requests**, including **2,142,997 uncached traversals**. Across the scoped phases it eliminated **5,889,887,266 requested bytes** (81.3%). Closure calls inside individual type-argument conversions remain governed by the ordinary recursive resolver.

| Timed measurement (runs 1 / 2) | Direct | Receiver-local |
| --- | ---: | ---: |
| Construction and handle binding CPU (s) | 14.638 / 13.749 | 10.151 / 8.293 |
| Variant-phase CPU (s) | 13.519 / 12.719 | 8.848 / 7.274 |
| First assignability query CPU (ms) | 220.14 / 170.76 | 196.78 / 186.04 |
| 14 repeated queries combined (ms CPU) | 0.348 / 0.269 | 0.354 / 0.360 |
| Listener elapsed (s) | 310.06 / 256.33 | 310.63 / 278.46 |
| First verified page elapsed (s) | 321.47 / 265.12 | 320.71 / 287.73 |
| First PostgreSQL quote elapsed (s) | 329.50 / 269.58 | 325.38 / 292.28 |
| Total process CPU through quote (s) | 283.61 / 244.48 | 279.22 / 258.01 |
| Peak RSS (MiB) | 1,843 / 2,424 | 1,863 / 1,820 |

A zero for direct-policy prepared slots means that policy owns no row-local slot. Its resolver still constructs temporary interface vectors; those are included in row and builder high-water marks. The first-query CPU includes compilation of continuations, with publication of the primary body timed separately in the driver.

## Ownership and correctness

`interfaces::closure` receives the module and projected receiver type. It substitutes the receiver’s generic arguments, binds `Self` to the implementing type, walks base classes and inherited interfaces, and deduplicates diamonds. Array projection is applied before selection. The target does not enter this traversal. The existing module lookup service can affect its construction cost.

The experimental builder creates one empty row-local slot per ordinary source. The first target that reaches interface selection prepares the closure. Later targets borrow the same slice, and the ordinary edge pass can borrow it too. A failed closure stays a failure for that row. The slot is dropped before advancing to the next source. The load-time preflight and fallback to ordered matrix validation remain in their original positions.

Target selection still depends on the target. The resolver first tests exact identity. Otherwise it searches for a single compatible view, checking variance direction and argument conversions. Two compatible views are ambiguous. The full resolver and the borrowed path share this selection routine. The ordinary resolver still returns an owned selected view when its caller needs one. Compositions retain their reference-only checks, including any nested member checks. The immutable rows, edge layout, native-handle mapping and allocation-free runtime query are the original catalogue's.

For the exhaustive audit only, the original matrix selector is retained verbatim as an independent oracle. It runs under a scoped flag during semantic comparisons, including recursive lookup. The Shipping path runs the experimental builder normally.

The complete audit compared 3,434 × 3,434 closed relationships. All 13,267 positive and 11,779,089 negative answers matched. Of the 36,003 remaining variant-phase closure requests, 3,303 populated a receiver slot. The others occurred inside target-specific work, including recursive reference conversions. The ordinary pass reused the populated slot and made zero additional closure calls.

Four catalogue fixtures passed with reuse enabled, including a failed closure, an inherited generic interface with exact, covariant and unrelated targets, ambiguous variance and array projection after dropping the module. Five relationship fixtures, the variance fixture, two open-query fixtures and two binder diagnostic fixtures passed. The binder fixtures ran under both catalogue and original matrix policies. All five captured malformed CLI messages matched the frozen matrix baseline byte for byte. The pre-existing stale substring in the regular CLI assertion is recorded in the [control report](../relationship-catalogue/README.md#correctness-evidence).

## Measurement

The matching release executable selects the direct policy by default and enables row-local reuse with `RC_ROW_REUSE=1`. Both policies use the same release executable. Four timing launches use `RC_LIGHT=1` to bypass allocation and live-byte accounting while keeping the batch CPU clocks and query trace. The two separate diagnostic launches enable counters on both policies. Each timed launch uses a fresh process and private loopback port, the same frozen module and host fingerprints, the [historical static assets](../catalogue-construction/asset-fingerprints.json) and the local PostgreSQL fixture. Launch order is direct, reuse, reuse, direct. The detailed direct launch runs through the quote. The detailed reuse launch audits every pair and reverses the rates-service operands. The exhaustive audit begins after the builder returns, so its work is excluded from the reported construction counters. All launch timings include the full link export.

Closure requests include cache hits that clone an existing view vector. Uncached traversals count calls that actually enter `closure_uncached`. Requested allocation bytes include reallocations at their new size. The builder high-water mark tracks the maximum net increase in requested live Rust heap bytes on its thread, from entry through return. The row high-water mark measures the largest net increase over any row's starting balance and can include edge-vector growth. The maximum row-local closure size is the number of requested bytes actually freed by dropping the largest prepared view vector and its children. The process RSS high-water mark is measured independently. The final handle remap runs after builder return.

## Interpretation

Scoped construction allocation dropped from **50,857,925 to 10,028,336 calls**, or **6.74 to 1.26 GiB** of cumulative requested memory. The builder high-water mark was 209,279 bytes in both detailed runs. The largest increase within a row rose from 21,261 to 25,809 bytes. The reuse policy retired 3,303 prepared receiver slots; its largest slot freed 5,392 bytes. This distinguishes allocation traffic from the amount of storage that has to stay live.

Both policies recorded zero hits in the module lookup service during the measured closure calls. In this workload each avoided variant-phase request therefore removed an actual traversal. The remaining 36,003 calls include the initial row preparations and recursive work for individual targets. Further opportunities can be investigated inside target selection, such as rejecting incompatible nominal families or avoiding the construction of detailed failure objects when only a Boolean is consumed. Their individual costs have not been isolated.

## Reproduction

Apply the [previous profiling patch](../catalogue-construction/README.md#reproduction), then `git apply --unidiff-zero receiver-local.patch`. Build the release code generator on macOS and use the same local Shipping driver with `--policy compact` for both policies. Use `RC_LIGHT=1` and name the four timed output directories `row-direct1`, `row-reuse1`, `row-reuse2`, `row-direct2`. Run the direct allocation profile as `row-detail` without `RC_LIGHT`. For `row-audit` omit `RC_LIGHT` and use `RC_ROW_REUSE=1` and `--audit --challenge`. Run `python3 summarize.py DIRECTORY` to verify fingerprints, complete exports, ordered warnings, HTTP bodies, query traces and repeat counts. [Raw measurements](results.json)
