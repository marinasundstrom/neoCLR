# Warm Shipping execution

Keep the application-only native policy as the baseline. Compiling ordinary framework bodies on demand worked on the frozen Shipping application. Publishing almost every reached framework body into the current native continuation ABI increased warm latency and resident memory. Delaying publication until the sixteenth invocation spread compilation across requests, with a further cost to sustained throughput.

## User-visible performance

The matched release executable ran six fresh processes serially on macOS ARM64, in threshold-16, first-use, source, source, first-use, threshold-16 order. Each used the same managed files, host library, assets and live local PostgreSQL database as the [integration baseline](../README.md). Every process returned the expected page and SEK 120.00 quote, served 16 alternating warm requests, another six quotes and four overlapping requests. The following ranges span the two runs of each policy. Allocation counting, method timers and stack sampling were disabled during this comparison.

| Framework policy | First log / listener (s) | First home (s) | First quote (s) | Warm home median (ms) | Warm quote median (ms) | Alternating requests/s | Peak RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Source host | 5.17–5.19 | 5.42–5.46 | 6.07–6.16 | 239–240 | 622–626 | 2.31–2.32 | 696–699 |
| Publish at first use | 5.87–5.90 | 6.46–6.52 | 7.46–7.51 | 259 | 683–685 | 2.11–2.12 | 768–773 |
| Publish on call 16 | 5.39–5.85 | 5.67–6.12 | 6.39–6.85 | 263–264 | 686–698 | 2.01 | 746 |

Shipping's first log announces its listener. Body hashes independently confirm service. The earlier, separately measured production LazyJIT reference served warm pages and quotes in 7 and 21 ms, respectively. All new runs used private ports. See [measurements and binary fingerprints](results.json) for the individual runs.

First-use publication verified, bound and compiled the reached framework bodies for about 1.11 seconds of cumulative elapsed preparation through the first quote. Threshold 16 spent 134–135 ms in that work by the same milestone and continued publishing during the warm batch. First-use had compiled 2,488 bodies by the first quote, including the application's 67. The source-host control compiled the 67 application bodies. In the separate small-leaf pilot, including field accessors, first-use publication also produced no reproducible warm speedup.

## Which methods cost CPU?

A separate diagnostic accumulated execution-thread CPU over twelve consecutive requests per route. A frame's interval includes VM work, descriptor preparation, host services and calls into Rust on its behalf. Transferring control to a managed callee starts a different interval. Counts are frame entries, aggregated across closed instantiations of the same producer row. The timings are exclusive of time charged to other active managed frames. Process CPU and request latency are measured independently.

| Route | Framework method (producer row) | Calls | Source CPU (ms) | Published CPU (ms) |
|---|---|---:|---:|---:|
| Home | `HttpServer.EncodeResponse` (876) | 12 | 366 | 398 |
| Home | `Result<T,E>..ctor` (2842) | 1,598 | 211 | 214 |
| Home | `ArrayList<T>.Add` (3792) | 2,496 | 120 | 131 |
| Home | `Array<T>.get_Item` (3702) | 16,872 | 74 | 81 |
| Quote | `ArrayList<T>.Add` (3792) | 18,576 | 807 | 879 |
| Quote | `Result<T,E>..ctor` (2842) | 5,307 | 505 | 519 |
| Quote | `HttpServer.EncodeResponse` (876) | 12 | 396 | 424 |
| Quote | `PostgresConnection.Next` (25) | 300 | 269 | 299 |
| Quote | `Packet.get_Bytes` (98) | 42,828 | 182 | 189 |

The most frequently called method on either route was different from the most expensive one. The application accounted for about 16 of 2,759 attributed CPU milliseconds on home and 101 of 8,081 on quote in the source control. The rest was charged to framework or runtime service frames. The JSON includes separate rankings by time and by invocations.

## Where request CPU goes

The main-thread stack sample assigns each sample to its innermost recognizable operation. Allocator frames take their own share even when called by resolution, dispatch or reflection. Instruction services and other VM work include unsplit helper work; inlining can move attribution between buckets. CPU milliseconds are estimates, scaled to the separately measured process CPU per verified request. The managed-method table is another view of the same execution and must not be added to these totals.

| Stack category | Home share | Home CPU (ms/request) | Quote share | Quote CPU (ms/request) | First-use native quote share |
|---|---:|---:|---:|---:|---:|
| Instruction services | 38.46% | 84.3 | 36.63% | 231.1 | 35.76% |
| Other VM execution | 7.56% | 16.6 | 9.62% | 60.7 | 8.88% |
| Rust/system allocator | 18.90% | 41.4 | 19.59% | 123.6 | 19.55% |
| Array limit accounting | 9.12% | 20.0 | 9.08% | 57.3 | 9.04% |
| Method resolution | 9.45% | 20.7 | 8.65% | 54.6 | 7.53% |
| Tier services and identity checks | 7.23% | 15.9 | 7.05% | 44.5 | 11.41% |
| Virtual/interface dispatch | 3.86% | 8.5 | 2.14% | 13.5 | 2.12% |
| Generic substitution/materialization | 2.57% | 5.6 | 3.71% | 23.4 | 3.16% |
| Reflection helpers | 0.08% | 0.2 | 0.03% | 0.2 | 0.05% |
| External I/O service | 0.23% | 0.5 | 0.28% | 1.8 | 0.08% |
| Unclassified | 2.55% | 5.6 | 3.23% | 20.4 | 2.42% |

The independent allocation batches averaged **1.84 million requests and 330 MB per home page**, and **4.96 million requests and 888 MB per quote** (decimal bytes requested, including short-lived storage). Twelve quotes took 7.58 s elapsed and 7.57 s of process CPU. The batch includes client overhead and PostgreSQL replies. This near-equality and the small sampled I/O-service share place the dominant cost inside the runtime. Neither measure isolates PostgreSQL server CPU or exact off-CPU socket wait.

## What publication enables

The application-only gate was a policy restriction for ordinary closed managed implementations. The wider trial admitted their methods, including calls, virtual call sites and generic closed bodies, through the existing verified operand and traced-frame ABI. The original loader still verifies unused code and constructor obligations. A reached body's effective signature, identity, instruction effects and direct call operands are checked before publication.

A failed trial identified a separate identity requirement. A reflection service synthesizes an adapter using the arguments of the current invocation. Two adapters can share a declaration and ABI while executing different IL. Reusing the first adapter for a later shape caused `InvalidProgram` in `InvokeFunctionCheck` after 16 verified responses. Runtime-generated reflection adapter frames now execute their call-local IL. Only stable managed closed bodies are candidates for the native table. The audit checks publication keys for duplicates and checks producer rows against the frozen input assemblies.

The VM's owning execution thread serializes threshold updates, verification and insertion of a finalized code pointer. Existing frames retain their source or native implementation until return. New frames see the published implementation. Overlapping HTTP clients exercise a shared scheduler; this design does not establish a cross-thread native publication protocol.

## Next architectural experiment

Lower a straight-line block of scalar, argument and field operations directly against a typed frame ABI. Keep charged instruction budgets, initialization, access checks, cancellation, GC roots and scheduler boundaries explicit. Exit the block through a checked descriptor when a call, allocation or suspension requires runtime service. A field accessor is a small correctness fixture for that category. `ArrayList<T>.Add` and the response encoder are the workload tests.

The present continuation receives a program counter and generally calls back into the VM for each instruction, including the actual field or array operation. A bound direct call still passes through host resolution and an identity/ABI check. Consequently a published method can do almost all of its previous work and add a tier transition. Frequency-based promotion will become useful when successive native instructions can eliminate some of that work. Qualify the block on both routes before widening the default policy.

The [direct scalar experiment](../scalar/README.md) implements this first slice and measures it on both routes.

## Reproducing the profiles

Use the [integration driver's build and frozen input instructions](../README.md). The default invocation selects the established baseline. `--promote 1` or `--promote 16` opts into native framework leaves. Add `--nonleaf` to include ordinary closed managed bodies. `--warm-route home|quote --batch-size 12` adds a uniform batch after the alternating sequence.

Use separate runs for `--method-profile --counters`, `--counters` alone, and `--stack-sample`. Choose a long enough batch for the six-second macOS sample. Per-method attribution takes thread CPU timestamps when the active managed method changes and at quantum exit. The allocator probe counts cumulative Rust requests in the executable. It excludes PostgreSQL and allocations in separately loaded native libraries. The sampler captures the main thread at approximately 1 ms intervals. The scripts retain raw logs in each chosen output directory.

```sh
python3 warm/summarize.py --inputs "$FROZEN_INPUTS" --runs "$RUN_PARENT" > warm/results.json
```

The summarizer reads `neo-warm-*/results.json` and sibling logs, audits the original fingerprints and publication identities, and aggregates the named profile series.


## Correctness gates

All three policies passed six edited HTTP load sets and six malformed fixtures. They matched the baseline's ordered verification-report digests, constructor obligations, application publication sequences and first diagnostics. Four overlapping cold requests returned the expected body. The publication audit uses complete identity/ABI keys and rejects duplicates and publication of a framework row without source IL. The frozen Shipping runs also verified both response hashes under the four-client batch.

The focused Rust gates passed 11 constructor tests, four LazyJIT publication/trampoline tests, four declaring-identity tests, the method-identity/ABI test and the source-row diagnostic-precedence test. A final release rebuild reproduced the 2,488 compiled bodies at first quote and passed the sustained and concurrent response checks.
