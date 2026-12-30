# An owned relationship catalogue for Shipping

The [previous per-pair prototype](../per-pair-assignability/README.md) kept Shipping's complete source module alive to answer reflection queries. This experiment compares three policies inside one native executable. **Matrix** builds the original generated dispatcher. **Source** evaluates each requested pair against a retained source module. **Catalogue** serves the same dispatcher entry from integer rows, edges and a handle map.

Across two serial LazyJIT comparisons the catalogue took **13.09–13.59 CPU seconds** to prepare, versus **46.16–46.39 s** for the matrix. Through the verified PostgreSQL quote it used **225.72–231.76 s of process CPU**, versus **273.00–279.58 s**. The first page arrived in **3m 51s and 3m 58s** with the catalogue, compared with **4m 52s and 4m 49s** with the matrix. These are frozen-workload measurements on a shared macOS ARM64 host.

The catalogue and its native-handle map own **71,576 bytes**. The source control added 213,046,272 live malloc bytes around cloning and 1,651,168 bytes around handle binding in both runs, about **205 MiB** combined. The source control was cheaper to construct and its two end-to-end results straddled the catalogue's. Peak process RSS overlapped the matrix range. The ownership saving is reproducible; its contribution to total application memory needs separate attribution.

Keep the catalogue experimental. The next measurement should separate the cost of constructing composition and variant-interface edges within the 13-second preparation phase. [Run data and fingerprints](results.json)

## What survives loading

1. **Validate.** The source module and all of its bodies still pass the ordinary load-set checks. In the assignability binder, the existing conservative preflight checks compositions, nominal array projections, substitutions and complete base chains before lowering. If a safe closed catalogue cannot be constructed, the original matrix runs at the same binder position. It selects the observable error, including when malformed metadata and a bad InternalCall signature are present together.
2. **Project.** During linking, semantic type equality identifies unique closed descriptors. Hash collisions still require equality. Native handles can alias one semantic identity. The builder uses the existing closed base substitution and interface closure, including inherited views and `Self` substitution. Structural compositions and variant/native interface targets have rules beyond ordinary ancestry. For these exceptions the prototype asks the existing evaluator at build time and stores successful edges. This trades some preparation CPU for a small evaluator and preserves ambiguous-variance and reference-only composition semantics.
3. **Query.** A read-only native-handle array maps into the catalogue. The evaluator handles identity and the ordinary Object shortcut, then binary-searches the source's sorted edge range. It allocates nothing and retains no functions, names, original type objects, hash tables or evaluation cache. Unknown handles continue through the existing dispatcher behavior. Open descriptors encounter the existing generated fault prefix. Temporary identity maps are dropped after the final handle order is available.

The catalogue is a partial evaluation of the closed image. It still performs some work for unused pairs, especially those involving compositions. The reported byte count covers its two exact-length heap slices, their descriptors and the complete final native-handle map. It excludes allocator size-class rounding, diagnostic globals and build-only scratch space. For the source policy the Darwin allocator's change in live bytes around the two ownership steps provides a separate estimate. Process peak RSS covers the whole launch and is measured independently.

## Qualification method

Each launch takes a private loopback port and verifies the 26 input file fingerprints. The ordinary requests are an English GET and a POST of 2.5 kg to Sweden. The driver checks the response status, content type and expected content, then hashes the complete response bodies. It exports the entire selected module and report, and the token order, in each configuration. Export cost is included equally in the startup scope. CPU to page and quote is cumulative child process CPU. Peak RSS is the macOS child high-water mark collected with `wait4`.

Preparation CPU covers the matrix loop, source snapshot construction, or catalogue construction and final ID remapping. The source control retains the original diagnostic timing boundary, which excludes final handle-array construction. End-to-end process CPU includes that step for all policies.

The first-query clock starts inside the primary generated body and includes continuation compilation. Publication of the primary body has a separate clock on LazyJIT. Repeated-query CPU sums the fourteen invocations whose ordered pair was already observed. The audit uses a fresh process, compares every closed pair against the original semantic evaluator and reverses the rates-service operands at the first POST. Its exhaustive comparison is outside the timing series. An initial control was excluded because the harness searched the raw HTML for a literal space in the formatted price. The qualifying driver decodes HTML entities to check the price and hashes the unmodified bytes to compare complete responses.

## Shipping measurements

Fourteen of the 32 calls repeated a previously observed pair. CPU times below include both application threads and the compiler worker. Peak RSS is for the process through the verified quote. Each cell with two values gives runs 1 and 2, respectively.

| LazyJIT measurement | Matrix | Source | Catalogue |
| --- | ---: | ---: | ---: |
| Relationship preparation CPU (s) | 46.392 / 46.158 | 0.108 / 0.120 | 13.088 / 13.587 |
| Publish primary helper (ms CPU) | 362.45 / 356.59 | 361.68 / 358.37 | 452.64 / 355.01 |
| First query (ms CPU) | 367.28 / 362.98 | 171.88 / 171.07 | 212.10 / 172.73 |
| 14 repeated queries combined (ms CPU) | 0.349 / 0.319 | 0.516 / 0.494 | 0.300 / 0.344 |
| All 32 queries combined (ms CPU) | 368.42 / 364.04 | 174.03 / 173.00 | 213.11 / 173.76 |
| Cumulative CPU to listener (s) | 260.78 / 267.53 | 203.70 / 224.12 | 213.55 / 219.24 |
| Elapsed to listener (s) | 283.23 / 280.76 | 209.79 / 239.63 | 222.23 / 229.35 |
| Cumulative CPU to page (s) | 269.04 / 275.66 | 212.25 / 232.36 | 221.78 / 227.76 |
| Elapsed to page (s) | 291.66 / 288.94 | 218.60 / 247.97 | 230.64 / 238.08 |
| Cumulative CPU to quote (s) | 273.00 / 279.58 | 216.19 / 236.37 | 225.72 / 231.76 |
| Elapsed to quote (s) | 295.70 / 292.92 | 222.61 / 252.12 | 234.64 / 242.16 |
| Peak RSS (MiB) | 2,115 / 2,807 | 2,547 / 2,703 | 2,341 / 2,194 |

## Correctness evidence

The frozen Shipping catalogue matched the semantic matrix for all **11,792,356** ordered pairs. There were **13,267 positives** and **11,779,089 negatives**. The first quote normally checks that `PostgresShippingRates` can be used as `ShippingRates`. Reversing those operands in a fresh process exercised the negative path in the generated service. The standalone fixtures cover ambiguous variance and precedence of an exact interface view. They also test duplicate semantic identities, unknown IDs, generic substitutions, variance, composition and an array projected through its declared nominal backing.

The source and compact policies generate identical link exports because the ownership change lives behind the same import. Compared with the original matrix, the projection reduces the assignability family from seven generated bodies to three. The complete report and all module-level data match. The other 12,861 functions match after adjusting two moved continuation IDs. All 455 open handles keep their order. The closed inventory has the same 3,434 identities, with 1,286 positions changed. The host map uses final emitted token order. [Complete export comparison](compare_exports.py)

Two binder tests passed under both compact and matrix policies, including cyclic ancestry, failed substitution, invalid compositions and a competing invalid reserved signature. The core relationship suite passed five tests. Two open-query tests passed. A separate CLI regression has a stale expected substring: it expects `external types` and receives `unsupported external type in nominal profile: System.Object`. The unmodified frozen baseline fails the same assertion. Continuing through all five malformed fixture inputs in a diagnostic copy produced the same ordered messages on both builds, including the cyclic-base error.

## Engine ownership

EagerJIT served the same complete page and PostgreSQL quote with the same catalogue, selected export, token order and 32-answer trace. Its one hosting check reached the quote in 340.66 s elapsed and 327.35 s of process CPU. The first query took 0.277 ms of process CPU with its body already compiled. This run establishes hosting compatibility. A paired eager-compilation benchmark was outside this LazyJIT ownership comparison.

The evaluator lives in the core Rust crate. Its constructor borrows the source module and its query takes only the immutable catalogue and two IDs. The unit test drops the module and all source type descriptors before running the comparisons. The diagnostic host import remains the bridge from generated code. The experiment supports one linked application per process.

An AOT image could embed the row flags, row offsets, edges and handle map as read-only data and call the same evaluator with an image-scoped view. An AOT loader would need an explicitly versioned layout tied to the same verified image and token order. It would check monotonic row offsets, the terminal offset, target-ID bounds, sorted edges and valid flag bits before publishing an image-scoped view. The JIT and AOT host ABI must distinguish an unknown handle from a valid false answer. The exported on-demand module relies on the host import. A portable AOT catalogue image and its loader remain future work.

## Reproduction

Use the frozen baseline `97b130f08`. Apply [the original per-pair patch](../per-pair-assignability/prototype.patch), then `catalogue.patch`, with `git apply --unidiff-zero`. Build `cargo build --release -p neoclr-codegen`. Run the core `relationship_catalogue` test with `--features native-metadata`. Run the `neoclr-codegen` library tests filtered to `assignability_` in separate processes with `PAIR_POLICY=eager` and `PAIR_POLICY=compact`.

Run `measure.py` with the [frozen manifest](../startup-consolidation/launches.jsonl), private launch command, release binary, Shipping assets directory and a fresh output directory. Policy values are `eager` (matrix), `pair` (source) and `compact`. Engine selection is independent. Use `--audit --challenge` for the separate exhaustive run. See `summarize.py` for the directory labels and assertions.
