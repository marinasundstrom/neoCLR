# Shipping startup on December 30

The earlier two direct-selector LazyJIT runs served the first correct page in 356.789 and 366.610 seconds. A later uninstrumented production build took 645.718 seconds. The extra 279–289 seconds accumulated predominantly before the server accepted requests. The later listener took 629.486 seconds, leaving 16.232 seconds for the first page and another 8.638 seconds for the first PostgreSQL quote. That run recorded elapsed time only. [Earlier launches](../implementation-row-reuse/shipping/results.json) · [Later production launch](../implementation-row-reuse/shipping/production-lazy-20261230.json)

## Inputs and comparison

The application, native host, runtime contract, reflection roots and 21 other inputs had identical SHA-256 fingerprints. The author confirmed that the change to the remaining input, `Neo.Units.dll`, came from intentional side work. Its digest changed from `a758aa4b6612a61296984cb98c4d58e5f2038fb9e172b721bd834456e9c6916d` to `60eefa59d120237133834fbdafb095abfd7100f5dde12fb8b2b53a1bae130872`. The latter was preserved before further Units work updated the live SDK.

The six-minute executable was the release qualification probe at `c5e569b35`, running direct lookup. The ten-minute executable was the uninstrumented production release build at `786bddd45`. Between those revisions, production borrowed operands in access, reference, linked-signature and dynamic-access validation. The native codegen sources did not change. Both verifier signature projection experiments exist as benchmark patches only.

The 645.718-second process ran from approximately 20:38:34 to 20:49:28 CET on an 8-core, 16 GiB Apple M1. Local build logs show the Units library emitted at 20:41:10 and 20:41:41, and a website build checked 11,941 pages during a log interval from 20:39:22 to 20:44:06. The Units change was committed at 20:43:28. These timestamps establish overlapping work. They do not measure its CPU share, scheduler delay or memory pressure during that launch. The application had already snapshotted its binaries. [Concurrent Units change](https://github.com/marinasundstrom/neoCLR/commit/1b14310af)

## What changed in the linked program

The earlier qualification retained its full selected module and report. Running that same executable with direct lookup on the frozen later inputs gave the following comparison.

| Measure | Earlier Units | Later Units |
|---|---:|---:|
| Assemblies | 24 | 24 |
| Selected types before final projections | 3,554 | 3,554 |
| Selected methods before final projections | 11,397 | 11,398 |
| Excluded types / methods | 409 / 5,718 | 413 / 5,739 |
| Expanded generic type / method rows | 2,447 / 6,427 | 2,447 / 6,428 |
| Cloned specialized functions | 6,115 | 6,116 |
| Final JIT input types / methods | 3,557 / 12,867 | 3,557 / 12,868 |
| Host root rows / reflection snapshot factories | 273 / 697 | 273 / 697 |
| Implementation searches in each of two dispatch passes | 80,160 | 80,160 |

The extra selected method was `Neo.Units.UnitPlaceholder.Unsupported<MassUnit>(string)`. The rebuilt library added source declarations outside the selected graph as well. The complete reflection-retention and dynamic-access records matched. The six dispatch tables had the same contracts, receivers and implementation targets in the same order, including all 2,556 interface target entries. Comparing raw dispatch hashes alone would have given the wrong answer: indexes moved and one generated closed logging method has its expanded row in its display name. The audit compares declared contract signatures and closed arguments, resolves receiver and implementation indexes to identities, and retains per-table hashes of the ordered result. Generated names in host-root rows also differ. [Fingerprint and graph comparison](graph.json) · [Audit script](graph.py)

## Matched-input replay

The same historical probe that had served the first page in about six minutes served it in 673.430 seconds on the later frozen inputs and returned the expected SEK 120.00 quote. Its link took 291.94 CPU seconds and 430.98 elapsed seconds, compared with 214.68–226.73 CPU and 225.01–250.13 elapsed in the two earlier launches. Both processing cost and elapsed time outside process CPU changed. The host load average rose from 19.5 to 51.3 during this replay on eight cores. The per-launch counters describe the entire machine. The qualification does not provide equivalent load and paging counters for the earlier runs.

Four fresh processes ran serially in historical–production–production–historical order with direct lookup on the frozen later inputs. Each returned the English parcel form and the expected PostgreSQL quote. Values below are **process CPU seconds / elapsed seconds**. Each of the four phase columns is exclusive of the preceding phase. The named worker is the same observable boundary in both binaries. [Fingerprints, absolute milestones and host samples](launches.jsonl)

| Trial | Launch to JIT worker | Worker to listener | Listener to page | Page to quote | Launch to page |
|---|---:|---:|---:|---:|---:|
| 1 historical | 293.24 / 434.05 | 154.24 / 221.76 | 12.73 / 17.63 | 5.73 / 7.34 | 460.21 / 673.43 |
| 2 production | 320.42 / 527.55 | 162.19 / 276.05 | 13.56 / 24.53 | 7.23 / 13.56 | 496.17 / 828.13 |
| 3 production | 285.77 / 418.51 | 159.97 / 271.36 | 11.60 / 14.64 | 5.54 / 6.77 | 457.34 / 704.51 |
| 4 historical | 269.40 / 357.37 | 135.51 / 213.60 | 15.40 / 43.68 | 7.21 / 12.85 | 420.31 / 614.65 |

With identical production bytes and inputs, page readiness moved by 123.62 elapsed seconds and 38.83 process CPU seconds. Of that spread, 109.04 elapsed seconds and 34.65 CPU seconds had accumulated by JIT-worker creation. The historical executable itself took 10m 15s and 11m 13s on the later inputs. Its exact link alone took 268.06–291.94 CPU and 352.42–430.98 elapsed seconds, with unchanged per-pass lookup counts. System-wide swap-ins ranged from 17.0 to 45.5 GiB during individual runs on this 16 GiB machine. The counters include other processes. The first historical replay also overlapped analysis of the retained graph. The production timings used the uninstrumented release executable.

**Attribution.** A newer runtime is unnecessary to reproduce a ten-minute launch. The changed library has a measurable but small effect on graph size. Both production replays were slower than the adjacent historical controls, so a binary-dependent difference remains possible. Probe instrumentation and runtime revision differ together across executables, and host load changed substantially even between identical runs. These results establish a large variability component and locate most of the production spread before JIT-worker creation. They cannot assign the original 279–289 seconds between host, input and runtime. A release-to-release comparison on a quiet host would be the appropriate gate for a regression claim.

The archived earlier DLL has not been recovered. A private rebuild of the earlier Units source produced a different SHA-256 and was excluded from timing. The saved linked tuple permits an exact comparison of selected graphs. The missing raw input limits attribution of the historical timing difference between library input and host conditions.

## What the two resolver experiments established

Stack height needs one fact about the bound method: whether it pushes a result. Argument flow also needs effective parameter and return types, receiver and parameter mutability, unconditional and conditional outputs, and constructor and function-contract classification. Both prototypes project from the same authoritative candidate selection. An unchanged declaration can lend those facts to the verifier. On empty entry, stack-effect projection avoided 7,737 function clones and 65.35 MiB of allocation requests. With that projection held constant, borrowing for argument flow avoided another 16,952 clones and 151.94 MiB. On HTTP the respective traffic reductions were 235.78 and 571.35 MiB. These are cumulative allocator requests. Each experiment reproduced 14 linked module/report pairs byte for byte and preserved ordered diagnostics. Resolution CPU fell on both JITs. Whole-preparation CPU on HTTP moved in opposite directions between engines in the argument-flow trial. Both projections remain experimental. [Stack-effect measurements and caller inventory](../../../../benchmarks/execution/managed-startup/signature-resolution/README.md) · [Argument-flow measurements and tests](../../../../benchmarks/execution/managed-startup/argument-flow-signatures/README.md)

A method's identity can suffice for matching an explicit interface slot when paired with its closed owner. A signature can suffice for a flow check after binding. Interpreting a call, scanning a reachable body, recognizing a getter's backing field or analyzing structural composition still requires instructions. Even a consumer of a single signature flag can encounter a body substitution failure *before* an overload is ruled out. The resolver must retain definition-ID and import checks, visibility, candidate ordering, ambiguity and first-error precedence. The experiments retain materialization for generic substitution, dependent signatures and boxed adapters that need validation, and construct synthetic function contracts through the existing builder.

## Next architectural experiment

Prioritize **LazyJIT pre-entry preparation**. Start with one bounded question: how much of the reflection and boxing projection can remain a verified descriptor until its first consumer needs the executable helper? A prior Shipping phase profile put 74.46 process CPU seconds and about 22 GiB of cumulative allocation requests in the combined reflection/boxing phase in the direct control. That is a budget for the *whole phase*. The deferrable fraction is unknown. Of 12,867 selected managed bodies, Shipping actually compiled 2,899 through the first quote on LazyJIT. That measures demand for method bodies, not the share of linker work recoverable. [Linker phase profile](../linker-phase-profile/README.md) · [Shipping compilation milestones](../jit-compilation.md)

First count preparation CPU and allocations by helper family, with a stable helper identity joining creation, lookup and first use. Check uses during linking itself, managed initialization, the first page, the first quote and a reflection-heavy route. Only prototype deferral for a family with meaningful creation cost and sparse demand. Reserve its identity and dispatch slot during selection. Keep the present original-program verification, reflection answers, error timing and ordered root and dispatch reports. Materialize a body once, including under concurrent first calls. Compare clean launch, first-use spikes, warm responses and a workload that exercises most helpers. If helper preparation proves necessary at link time or contributes little CPU, stop there.

Two alternatives have narrower measured budgets. Framework receipts already avoided 221,223 allocations on empty entry, but checking artifact identity raised load CPU by 81 ms on eager and 105 ms on lazy. Broader framework facts require stable identities and application-dependent rebinding; one reflection app shifted every framework function index. First-use IL lowering remains worth a separate cold-request experiment. In the smaller database benchmark, it occupied 16.69 seconds of caller time through two requests, and worker handoffs took 54 ms. Shipping itself used 13.90 seconds of Cranelift CPU through its first quote; that clock excludes IL lowering. Neither figure explains minutes spent before the JIT worker starts. [Framework receipt](../../../../benchmarks/execution/managed-startup/framework-receipt/README.md) · [Combined-program verification](../../../../benchmarks/execution/managed-startup/combined-link/README.md) · [Database lowering profile](../../../../benchmarks/execution/managed-startup/README.md)

## Reproducing the comparison

Use the earlier qualification's `TARGET_IMAGE` probe and direct lookup to export the complete linked tuple once per input set. Run `python3 graph.py earlier.json later.json`. The table comparison resolves specialized receiver shape numbers through the specialization report. The contract identity includes the owner and method arguments and the effective parameter and return types. The raw hashes retain generated indexes and thunk rows.

For serial launches on macOS, supply a JSON array containing the native Shipping command with all 26 file arguments replaced by absolute paths to a private snapshot. The final arguments are the HTTP and local PostgreSQL ports. Run `python3 measure.py --command command.json --historical /path/to/probe --production /path/to/production --cwd /path/to/shipping --out /path/to/empty-directory`. Keep the account configuration fixed across trials. Each child receives an unused loopback HTTP port and opens the same local database. The harness verifies the parcel form and the 2.5 kg Sweden quote. Output includes cumulative process CPU, elapsed time, resident memory and system-wide host counters. The first observation of the named JIT worker is a common external landmark after linking. It includes preparation up to thread creation, with 100 ms polling resolution. Only the historical probe supplies exact internal link and dispatch boundaries.
