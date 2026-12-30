# Computing Shipping assignability on first use

This macOS ARM64 experiment compares two policies in the same LazyJIT executable. The control builds the closed assignability matrix during linking. The candidate retains the source metadata and calls the existing semantic assignability operation for each closed pair that managed code requests. Repeated calls repeat the calculation. The deployed runtime continues to build the matrix.

## Where the work moves

The binder already has the lowered native token and its original semantic type for every retained closed descriptor. The prototype preserves that association through final handle numbering. It emits the existing open-token fault prefix, identity shortcut, checked source dispatch and unknown-descriptor handling. In the candidate, the closed rows have empty target lists. At a successful return from the top-level query, a host callback computes the answer for two recognized closed descriptors. Other operands keep the generated dispatcher's behavior. Subclass queries use their existing implementation. The generated candidate helper depends on this LazyJIT callback and cannot be exported as a standalone implementation.

A failed relationship query during binding can prevent the program from loading. Before deferring any pair, the candidate checks nested compositions, including the nominal projection of arrays, and walks each applicable source's full base chain using the existing substitution rules. An invalid composition, failed base substitution, cycle or excessive depth sends the binder back through its original ordered matrix. This lets that binder pick the first observable fault, including its precedence over a later reserved-signature diagnostic. The preflight depends on the error paths of the current semantic resolver. A change to those paths would require reviewing it.

## Measurement boundaries

The harness fingerprints the release executable and all 26 frozen inputs, starts a fresh process on a private loopback port and verifies the English form and the PostgreSQL quote for 2.5 kg to Sweden. The timed requests use normal arguments. A second fresh launch for each policy reverses just the query operands on its first POST. A warm repeat POST no longer queries the rates service. The separate launch exercises the false answer without contaminating startup or first-use measurements.

The preparation clock covers the eager pair loop or, for the candidate, the load-time preflight and the retained metadata copy. It ends before helper partitioning and lowering. A second process-CPU clock spans first-use lowering, compilation and publication of the primary query body. The query clock starts inside that body and ends after the result is available, before logging. It includes nested continuation compilation, the checked dispatcher and any semantic lookup. Milestone CPU is cumulative for the entire child. RSS is sampled at the milestones. The quoted elapsed times include local scheduling and I/O.

## Normal Shipping requests

Both policies served the English form and returned **SEK 120.00** from PostgreSQL. All 32 ordinary calls returned true and covered 18 distinct ordered pairs. Both executions made 30 calls before listening and one additional call per HTTP request.

| Fresh-process milestone | Eager matrix CPU | Per-pair CPU | Eager matrix elapsed | Per-pair elapsed |
| --- | ---: | ---: | ---: | ---: |
| Listener | 287.60 s | 260.08 s | 339.58 s | 418.78 s |
| First verified page | 296.34 s | 268.70 s | 349.45 s | 427.59 s |
| First verified quote | 300.52 s | 273.05 s | 354.06 s | 432.37 s |

Through the normal quote, per-pair evaluation saved 27.47 seconds of process CPU but took 78.31 seconds longer on the clock. During this per-pair launch the one-minute host load average exceeded 400. The first eager launch also overlapped a focused test build early in preparation. Shipping processes ran serially. The full-process figures include every linking, compilation and execution phase.

| Assignability operation, normal run | Eager matrix | Per pair |
| --- | ---: | ---: |
| Prepare 3,434 closed descriptors | 48.209 s CPU | 0.185 s CPU |
| Publish the primary query body on first use | 383.38 ms CPU | 376.39 ms CPU |
| Execute the first query, including any continuation compilation | 408.66 ms CPU | 189.35 ms CPU |
| Execute all 32 queries through the quote, including the first | 409.89 ms CPU | 191.43 ms CPU |

The first query dominates the execution clock on both paths. The prototype still compiles a generated dispatcher. All 31 later calls combined took 1.23 ms with the matrix and 2.08 ms with per-pair evaluation. At this observed demand, caching repeated semantic answers would address very little of startup.

The candidate keeps a clone of the source module plus token mappings alive until process exit. RSS at the normal quote was 611 MiB with the matrix and 1,598 MiB with the candidate. Sampling resident pages on this host cannot establish how much of that difference the retained metadata owns. A production candidate should use an image-owned relationship catalogue and measure its retained bytes directly. It also needs a native lowering that owns the callback semantics together with its generated query body.

## Repeat and diagnostic checks

The four fresh launches ran in matrix, per-pair, per-pair, matrix order. The latter two used the ordinary route through the first page, then challenged the first POST. Preparation took **47.186 s** with the matrix and **0.076 s** per pair on the repeat. CPU to the page fell from **276.09 s to 228.17 s**. The elapsed result reversed the normal run, falling from **285.54 s to 250.54 s**. Page RSS also reversed direction, from 1,176 MiB to 926 MiB on the repeat. The two comparisons establish a repeatable CPU saving on this workload. They leave the wall-clock effect and the memory cost attributable to the prototype open.

The positive call trace matched the earlier eager dispatcher replay at every milestone, including native handle identities. The ordinary quote asked whether `PostgresShippingRates` can be assigned to `ShippingRates`. Both policies answered true. The fresh challenge asked the reverse and both returned false, taking 37 µs and 59 µs respectively with their query bodies already published. All four runs emitted the same five ordered dynamic-access warnings.

Two focused binder tests passed under each policy. They cover a wrong reserved signature on a valid catalogue and the first faults from cyclic ancestry, failed base substitution and a malformed composition when the reserved signature is also wrong. The existing identity and relationship-contract regression passed as well. The benchmark checks the exercised closed pairs. The open-descriptor prefix is retained, and this workload does not exercise it.

Keep the optimization experimental. Eliminating the 11,792,356 eager comparisons pays for itself on the exercised routes. The next qualification question is how little immutable metadata a LazyJIT image must retain to answer the same queries and preserve the original loading diagnostics. [Fingerprints, clocks, warnings and query traces](results.json)

## Reproduction

Use a private checkout of `97b130f08` and apply `prototype.patch` with `git apply --unidiff-zero`. Build with `cargo build --release -p neoclr-codegen`. The process CPU probe uses the Darwin clock. The diagnostic registry supports one linked application per process.

Run `cargo test --release -p neoclr-codegen --lib assignability_` in separate processes with `PAIR_POLICY=eager` and `PAIR_POLICY=pair`. The fixtures inject invalid descriptor metadata directly into the query binder so an earlier load-set verifier cannot mask a diagnostic difference.

For each policy, run `measure.py` with `--binary`, `--policy`, `--out`, the frozen `--command` JSON, the Shipping assets directory as `--cwd`, and the [launch manifest](../startup-consolidation/launches.jsonl) as `--manifest`. Supply a new output directory and the local Shipping PostgreSQL fixture. Run the processes serially. Repeat each policy with `--challenge` in a fresh directory. Use `python3 compare.py EAGER_DIRECTORY PAIR_DIRECTORY EAGER_CHALLENGE_DIRECTORY PAIR_CHALLENGE_DIRECTORY` to check the traces and produce the summary.
