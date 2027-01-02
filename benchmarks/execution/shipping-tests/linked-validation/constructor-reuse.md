# Reuse the resolved constructor during instruction validation

An instruction that constructs an object already resolves its exact method target before it checks dispatch rules. The constructor-specific checks now consume that resolved method at their original position. They validate the IL constructor contract, require a concrete owner and then check the caller’s access. Other consumers still resolve through the same candidate selector and call the same constructor checks.

The frozen Shipping worker exercises 13,194 constructor instructions. The control used the production source at `9a90b50e7`. The candidate changes only the second constructor lookup. Each row gives the mean of two timing runs plus separate resolver-CPU and allocation runs. PASS is elapsed time from direct worker launch to the first printed result for `shipping.forms`. Reporting and shutdown continue through exit.

| Engine and build | Resolutions | Resolver CPU, ms | Resolver allocation calls | Resolver MiB | Linked validation CPU, ms | Linked allocation calls | Linked MiB | First test, s | PASS, s | Exit, s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| JIT, control | 125,557 | 665.4 | 10,826,114 | 4,046.5 | 1193.4 | 14,222,735 | 4,615.1 | 4.307 | 15.656 | 15.714 |
| JIT, ctor | 112,363 | 559.4 | 9,163,155 | 3,196.2 | 1111.3 | 12,559,776 | 3,764.8 | 4.505 | 15.971 | 16.031 |
| Interpreter, control | 125,557 | 656.7 | 10,826,114 | 4,046.5 | 1215.6 | 14,222,735 | 4,615.1 | 3.240 | 14.280 | 14.336 |
| Interpreter, ctor | 112,363 | 573.1 | 9,163,155 | 3,196.2 | 1107.5 | 12,559,776 | 3,764.8 | 3.235 | 14.275 | 14.348 |


The protected-constructor regression checks competing errors across modules. Construction of an abstract class fails before the unrelated caller’s access is checked. Allowing concrete construction exposes the protected-access diagnostic. The same constructor helper accepts the resolved method in both instruction validation and standalone constructor resolution.

The measurement uses optimized builds in private copies of the SDK and the [fingerprinted Shipping worker](README.md#measurement). All runs completed the same 23 in-process POSTs on macOS ARM64. Allocation columns count Rust allocator calls and cumulative requested bytes during synchronous validation; resolver figures are a subset. Timing and resolver CPU runs disable allocation counting. Whole-worker timings disable per-request resolver probes. Each resolver CPU entry is one diagnostic observation. [Launch data](constructor-reuse.csv)

Constructor reuse eliminated 13,194 calls, 1,662,959 allocations and 891,630,261 requested bytes per worker on either engine. Mean time to PASS was 0.32 s longer on JIT and within 0.01 s on the interpreter. The lower resolver cost did not produce a repeatable command-to-result gain in this pair of runs.
