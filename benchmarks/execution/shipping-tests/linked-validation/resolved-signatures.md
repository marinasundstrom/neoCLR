# Borrow effective declarations for signature access

Signature access now asks the existing method selector for an effective declaration. A borrow is allowed for known, unchanged definitions after inspecting all type operands. Generic substitution, dependent returns, boxed adapters and operands that could change or fail continue through materialization. The selector still visits losing candidates in order and validates definition and import identity. Each caller checks the owner, parameters and return type in its own visibility scope. No result or access decision is cached.

## Frozen worker comparison

`original` is the production runtime at `993ce6ca4`, before the owner-index and composition traversal changes. `control` is `9a90b50e7`, the immediate baseline for the constructor experiment. `ctor` includes constructor reuse only. `both` adds borrowed signature access. All four source configurations were rebuilt and rerun with matching probes, SDK libraries, worker, private dependencies and manifest. Measured boundaries and counters follow the [constructor comparison](constructor-reuse.md).

| Engine and build | Resolutions | Resolver CPU, ms | Resolver allocation calls | Resolver MiB | Linked validation CPU, ms | Linked allocation calls | Linked MiB | First test, s | PASS, s | Exit, s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| JIT, original | 125,557 | 700.0 | 10,826,114 | 4,046.5 | 1919.8 | 19,102,262 | 6,201.4 | 4.884 | 16.380 | 16.432 |
| JIT, control | 125,557 | 665.4 | 10,826,114 | 4,046.5 | 1193.4 | 14,222,735 | 4,615.1 | 4.307 | 15.656 | 15.714 |
| JIT, ctor | 112,363 | 559.4 | 9,163,155 | 3,196.2 | 1111.3 | 12,559,776 | 3,764.8 | 4.505 | 15.971 | 16.031 |
| JIT, both | 112,363 | 447.3 | 6,809,193 | 2,106.9 | 971.4 | 10,205,814 | 2,675.5 | 4.151 | 15.274 | 15.327 |
| Interpreter, original | 125,557 | 661.7 | 10,826,114 | 4,046.5 | 2059.2 | 19,102,262 | 6,201.4 | 4.433 | 16.053 | 16.150 |
| Interpreter, control | 125,557 | 656.7 | 10,826,114 | 4,046.5 | 1215.6 | 14,222,735 | 4,615.1 | 3.240 | 14.280 | 14.336 |
| Interpreter, ctor | 112,363 | 573.1 | 9,163,155 | 3,196.2 | 1107.5 | 12,559,776 | 3,764.8 | 3.235 | 14.275 | 14.348 |
| Interpreter, both | 112,363 | 448.8 | 6,809,193 | 2,106.9 | 970.6 | 10,205,814 | 2,675.5 | 3.082 | 14.358 | 14.443 |


## Time before the first test

The phases below are exclusive wall time through the selected test’s first instruction. Nested intervals are subtracted from their parent. Remaining time includes host startup, handoff, disposal and preparation outside the named scopes. The JIT process CPU in the raw measurements includes its launcher through child spawn.

| Time before first test, elapsed ms | JIT original | JIT control | JIT ctor | JIT both | Interpreter original | Interpreter control | Interpreter ctor | Interpreter both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Loading and decoding | 255 | 257 | 350 | 341 | 323 | 303 | 317 | 297 |
| Module assembly and normalization | 341 | 325 | 343 | 341 | 443 | 413 | 375 | 362 |
| Explicit binding | 178 | 174 | 172 | 172 | 185 | 172 | 178 | 174 |
| Linked structural validation | 1,930 | 1,196 | 1,115 | 974 | 2,270 | 1,220 | 1,109 | 972 |
| Source and reference checks | 1,026 | 1,019 | 1,005 | 1,004 | 1,071 | 1,000 | 1,129 | 994 |
| Typed verification | 1,073 | 1,057 | 1,085 | 1,056 | 0 | 0 | 0 | 0 |
| Managed entry to first test | 28 | 23 | 23 | 19 | 23 | 15 | 15 | 14 |
| Remaining launch time | 53 | 256 | 413 | 245 | 117 | 117 | 112 | 268 |


The independent resolver CPU and allocation runs also passed. The valid and malformed inherited-context and compound-operand CLI fixtures returned identical stdout, diagnostics and exit status on the control, constructor-only and combined builds. Resolver regressions cover losing overloads, invalid body substitutions, ambiguity, import and declaration identity, and a boxed adapter with a malformed branch. Visibility tests cover hidden return types, cross-module owners, and generic code operating on caller-supplied internal types.

[Launch data](resolved-signatures.csv) · [Exclusive startup phase measurements](resolved-startup-phases.csv)

Borrowed access eliminated another 2,353,962 allocations and 1,142,199,643 requested bytes per worker while preserving the number of lookups. Relative to the immediate constructor-only predecessor, mean JIT time to PASS fell from 15.97 to 15.27 s and interpreter time rose from 14.28 to 14.36 s. Relative to the freshly measured original baseline, the combined builds reached PASS 1.11 s sooner on JIT and 1.70 s sooner on interpreter. Two wall-time observations per configuration on this shared machine do not establish the size of a repeatable command-level gain. Reported allocation traffic concerns cumulative requests, not retained memory.

## Remaining linked-validation work

One additional CPU-only launch and one allocation-counted launch per engine measured the check boundaries. The same 23 in-process requests passed. The table shows the five checks with the largest combined CPU. The CSV includes all checks and the remaining work, including index construction and disposal.

| Check | JIT CPU, ms | Interpreter CPU, ms | Allocation calls | Requested MiB |
| --- | ---: | ---: | ---: | ---: |
| method_contracts_bodies | 452.9 | 450.4 | 5,824,594 | 1,793.2 |
| access | 194.9 | 193.9 | 1,928,423 | 437.4 |
| inheritance | 96.2 | 94.4 | 832,264 | 137.4 |
| composition | 65.2 | 66.7 | 547,763 | 106.7 |
| interfaces | 63.3 | 63.5 | 834,090 | 156.1 |

[All linked-validation checks](resolved-checks.csv)
