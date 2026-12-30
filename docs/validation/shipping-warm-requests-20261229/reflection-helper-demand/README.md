# Which reflection and boxing helpers does Shipping use?

This profile follows a fresh LazyJIT process from preparation through the English parcel form and its first database quote. It measures the cost of constructing helper bodies, rewriting their call sites and computing the metadata they depend on. It then joins the *first actual trampoline demand* to the same selected function index. This distinguishes a large family of cheap unused helpers from a small family that is expensive to prepare.

## Where the CPU went

**Investigate the unit of work in assignability.** The selected-stage reflection and boxing projections together took **50.31 CPU seconds**, made **150,822,152 allocation calls**, and requested **22.14 GiB**. Computing the closed assignability relation alone took **48.04 CPU seconds** (95.5% of that CPU), made 140,170,618 calls and requested 19.64 GiB. The binder tests every ordered pair of 3,434 closed descriptors: 11,792,356 checks. Another 455 open descriptors were inventoried separately. The whole ReflectionAssignable query, including body and continuation construction, took 48.07 CPU seconds. Thus deferring only the final copying or splitting of executable bodies has a small budget.

The app called ReflectionAssignable **before listening**. It entered the main query at selected index 187 and continuations 12860 and 12861. Four other bodies in that family stayed cold through the quote. The three reached bodies contain branches for many descriptor pairs. This trace counts demanded bodies; the number of distinct pairs actually queried is still unknown.

Of the 1,758 identified reflection and boxing service/helper bodies, 28 first ran by listener readiness, five more by the first page, and five more by the first quote. Across the entire JIT input, those intervals first demanded 1,526, 615 and 665 bodies respectively. The selected image contained 12,868 methods. All 26 input hashes matched and the complete 114 MiB module/report export compared byte for byte with the [frozen graph](../startup-consolidation/graph.json). Both request checks passed. [Phase counters, binary and input hashes, first-use names and ordered indexes](results.json)

## What is worth deferring

1. **Test individual assignability queries before changing the linker.** Record the concrete source and target identities requested before the listener, on the page and on the quote. Count distinct pairs and distinct source rows, including failed matches. Compare that demand with the 11.79 million pairs prepared. The first experiment should preserve the current answers as an oracle. If the requested set is small, compare a first-use source row with direct per-pair evaluation using the authoritative relationship rules. Charge all first-use CPU and check cold latency, warm throughput and retained memory. Moving the entire matrix to the first call would put nearly the same work on the path to listener readiness.
2. **Preserve verification at load time.** The relationship check can fail while validating structural compositions or following a cyclic or excessively deep base chain. Establish which validation can run once per descriptor or inheritance chain before permitting any deferred answer. Check diagnostic order, closed generic variance, boxed Object and array relationships, and unknown tokens. Keep stable descriptor identities scoped to the verified load set. The measured 48 seconds is a phase budget, not a promised launch saving. [Authoritative relationship rules](../../../../src/type_relationships.rs)
3. **Keep the other candidates proportional to their cost.** The early reflection snapshot binder used 10.82 CPU seconds and six of its nine selected service/helper bodies ran before listening. Split this binder by service and metadata recipe before proposing deferral. Generic type application is a smaller clean candidate: none of its ten bodies ran, while preparation consumed 0.99 CPU seconds and requested 1.08 GiB. The 455 ordinary box helpers and 953 scalar box-query helpers had only eight first uses combined, yet together cost just 0.134 CPU seconds to prepare. Leave their production preparation in place for now.

## Cost and first demand by family

CPU and allocation columns measure preparation. The last three columns count bodies first called in each interval. “Selected” counts identifiable services and generated helper bodies; a zero can describe work that prepares descriptors or rewrites callers. Earlier snapshot and catalogue binders precede the selected-stage projection total above. The query inventory, generic application and individual named queries are subdivisions of the query binder. The assignability pair loop is included in its query row.

| Family | CPU s | Allocation calls | Requested MiB | Selected | By listener | First page | First quote |
|---|---:|---:|---:|---:|---:|---:|---:|
| early.construction | 0.0013 | 1,546 | 0.30 | 2 | 2 | 0 | 0 |
| early.properties | 0.0004 | 1,340 | 0.58 | 4 | 0 | 0 | 0 |
| early.constructors | 0.0010 | 782 | 1.19 | 2 | 0 | 0 | 0 |
| early.enums | 0.0007 | 2,554 | 1.45 | 2 | 0 | 0 | 0 |
| early.fields | 0.0001 | 40 | 0.02 | 0 | 0 | 0 | 0 |
| early.collections | 0.1174 | 2,253,851 | 316.43 | 5 | 1 | 0 | 0 |
| early.snapshots | 10.8193 | 1,043,003 | 198.47 | 9 | 6 | 0 | 0 |
| early.function_snapshots | 1.2989 | 2,078,979 | 366.02 | 265 | 4 | 0 | 0 |
| catalogue | 0.3622 | 4,469,176 | 542.54 | 0 | 0 | 0 | 0 |
| arrays | 0.0224 | 192,032 | 34.23 | 3 | 0 | 0 | 0 |
| function_invocation | 0.0040 | 6,172 | 6.13 | 2 | 0 | 2 | 0 |
| selected_snapshots | 0.0142 | 1,987 | 0.16 | 1 | 1 | 0 | 0 |
| enum_queries | 0.0009 | 0 | 0.00 | 0 | 0 | 0 | 0 |
| erased_values | 0.0027 | 1 | 0.00 | 0 | 0 | 0 | 0 |
| union_objects | 0.0035 | 2,373 | 0.80 | 12 | 0 | 0 | 0 |
| boxing | 0.0657 | 1,410,037 | 201.84 | 455 | 0 | 0 | 1 |
| scalar_queries | 0.0686 | 1,016,060 | 145.16 | 953 | 0 | 3 | 4 |
| char_tests | 0.0024 | 0 | 0.00 | 0 | 0 | 0 | 0 |
| object_type | 0.0083 | 24,041 | 9.03 | 1 | 1 | 0 | 0 |
| queries.generic_application | 0.9859 | 5,271,904 | 1,103.32 | 10 | 0 | 0 | 0 |
| queries.inventory | 0.8503 | 1,720,181 | 282.74 | 0 | 0 | 0 | 0 |
| TypeArgumentCount | 0.0053 | 24,245 | 65.65 | 3 | 1 | 0 | 0 |
| TypeMetadataToken | 0.0054 | 24,245 | 65.66 | 3 | 1 | 0 | 0 |
| TypeDisplayName | 0.1236 | 512,413 | 214.38 | 6 | 0 | 0 | 0 |
| TypeShape | 0.0320 | 260,646 | 83.02 | 3 | 3 | 0 | 0 |
| TypeArgument | 0.0276 | 68,707 | 85.26 | 4 | 3 | 0 | 0 |
| TypeName | 0.0065 | 31,567 | 65.89 | 3 | 1 | 0 | 0 |
| ReflectionAssignable | 48.0656 | 140,206,020 | 20,238.57 | 7 | 3 | 0 | 0 |
| TypeGenericDefinition | 0.0099 | 49,521 | 67.41 | 3 | 1 | 0 | 0 |

This was one instrumented launch. The earlier bundled phase profile also requested about 22.14 GiB and measured 74.46 CPU seconds in its direct control. Different executables and host conditions limit timing comparisons. The present run identifies the internal cost distribution; it changes no production policy. [Earlier phase boundaries and control runs](../linker-phase-profile/README.md)

## Workload and measurement

The 26 inputs come from the [December 30 Shipping snapshot](../startup-consolidation/README.md). The harness checks every SHA-256 before launch, disables the optional account routes and allocates a private loopback port. It verifies the English form and an HTTP 200 quote of SEK 120.00 for 2.5 kg to Sweden using local PostgreSQL. Other routes, inputs and later requests can demand more helpers.

Preparation CPU comes from the macOS process CPU clock. Allocation calls and requested bytes come from the Rust allocator on the serial linker thread. A successful reallocation counts as one request for its new size. These numbers include temporary work and exclude native allocations outside that allocator. Each phase brackets its production binder or projection. A binder can inspect existing instructions, validate a contract, change an existing body, generate new bodies or update report metadata. Its cost cannot all be assigned to generating the unused bodies. Early binders include preview invocations where they occur; the surrounding cloning and root selection are outside those scopes.

At runtime the worker logs the selected index on successful first-demand publication, before replying to the requesting trampoline. Lazy lowering checks that it produced the requested method. Array offsets are tied to the exact linked image. The analyzer resolves private renamed service methods using the selection report and attributes partition helpers to their parent query. Direct casts in caller bodies, metadata rows and native intrinsics such as TypeEquals have no independent managed helper invocation. A demand for a multi-case method does not identify which case ran.

The listener is the application's own log marker. The next two boundaries are log offsets sampled immediately after validation of each HTTP response. Activity between a response and the parent's observation belongs to that interval. First-use counts are incremental across these three intervals. The separate audit writes the selected module and report after preparation and before JIT execution. Neither audit I/O nor phase logging is intended as a production startup benchmark.

## Reproduction

Apply [the diagnostic patch](probe.patch) to `41db545be` with `git apply --unidiff-zero` in a disposable checkout, then build `cargo build --release -p neoclr-codegen` on macOS ARM64. Prepare a Shipping command JSON and local database as in the [matched-input comparison](../startup-consolidation/README.md#reproducing-the-comparison). Use an empty results directory and the archived graph fingerprint.

```sh
python3 measure.py --binary /path/to/probe --command /path/to/command.json \
  --cwd /path/to/shipping --out /path/to/results \
  --manifest ../startup-consolidation/launches.jsonl \
  --reference-hash 9daa180cd0bf5c03971d675581fd868cd5bd0976d0c2ec12fff7a33ada381465
python3 analyze.py /path/to/results
```

[Launch and HTTP checks](measure.py) · [Family mapping and first-use analysis](analyze.py)
