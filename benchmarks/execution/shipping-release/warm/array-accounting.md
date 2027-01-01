# Linux Shipping live-array accounting

The default JIT checks live array elements and bytes across frames, managed heap cells and other invocation participants. With eight clients, parked request handlers make the frame walk longer even though each quote does roughly the same number of checks. In a separate release build, frame accounting took 8.87% and heap accounting took 5.26% of sampled warm user CPU. [Sampled symbols](linux-perf.txt)

## Work per verified quote

| Accounting work | One client | Eight clients |
| --- | ---: | ---: |
| Frame checks per quote | 493,219 | 491,143 |
| Frame visits per quote | 9.57 million | 19.48 million |
| Parked frame visits per quote | 3.48 million | 13.40 million |
| Visits with a verified reusable frame contribution | 94.5% | 97.3% |
| Heap rebuilds per quote | 1,001 | 980 |
| Heap cells visited per quote during rebuilds | 2.05 million | 2.70 million |
| Cell visits in verified clean heap buckets | 97.8% | 97.8% |

Start with a numeric summary per parked activation. Of the 13.40 million parked frame visits per eight-client quote, only three per quote lacked a reusable individual contribution. An activation-level prototype should measure invalidations and actual frames skipped, then compare uninstrumented CPU and latency. Heap grouping is a separate candidate: it could avoid about 2.64 million cell visits per eight-client quote. Neither estimate implies a proportional CPU saving.

Each client count covers two batches of 24 quotes, in the order 1, 8, 8, 1 after eight warm-up quotes. Both Linux x64 runs used the same frozen application and framework binaries, a private PostgreSQL database on loopback, and the response hash for the English SEK 120.00 quote. The table uses the audit run. The raw counters include a separate one-second idle sample. Each batch includes server activity during its measurement window. [Raw counts and fingerprints](array-accounting-linux.json) · [Observation run](https://github.com/marinasundstrom/neoCLR/actions/runs/53189132556) · [Audit run](https://github.com/marinasundstrom/neoCLR/actions/runs/53189382573)

## What can be reused

**Frames.** The audit saved each frame’s element and byte contribution and marked evaluation-stack edits and pooled stack replacement. It proposed reuse only with clean argument and local storage, an unchanged stack and no separate construction cell. It then compared the saved pair with the full traversal on every proposed reuse. Frame visits include callers and suspended activations. Reusing an individual contribution still requires visiting the frame. An aggregate for a parked activation could also avoid that walk if alias writes, suspension, resumption and frame removal invalidate the aggregate. Result values and all other participants still contribute to the invocation total.

**Heap.** Production already reuses the whole-heap total while it is clean. On a rebuild, even one modified cell can cause every live cell to be visited. The audit grouped heap identities into 64 buckets, marking each bucket on allocation, slot invalidation and collection of an object. It compared each clean bucket’s saved element and byte counts with the authoritative full scan. An implementation would need efficient access to the cells in a dirty bucket and correct invalidation across shared writes. The audit maintained full scans and numeric summaries, without retaining any additional managed roots.

**Limits and cost.** Each diagnostic build also ran with a 16 MiB byte ceiling. The first quote and the one- and four-client batches succeeded, then the server stopped serving at eight clients. The control recorded client disconnects. Focused array and payload-summary tests also cover stricter limits, alias and cross-thread writes, collection and combining roots. Any production optimization must add the current contributions and apply the caller’s element and byte limits at every existing check, preserving fault precedence. The diagnostic builds count work and check equality. They do not measure speedup.

The [parked-activation prototype](parked-activations.md) measures the effect of this change on Linux quote CPU and latency.
