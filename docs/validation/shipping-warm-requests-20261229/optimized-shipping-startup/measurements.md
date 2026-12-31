# Production LazyJIT measurements

## Shipping milestones

Elapsed seconds / process CPU seconds, cumulative from process launch. Peak RSS covers the process lifetime.

| Build | CLI to entry | Listener | First page | PostgreSQL quote | Peak RSS (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Current production | — | 228.43 / 227.43 | 236.49 / 235.46 | 240.35 / 239.30 | 3,089 |
| Current production with clocks | 205.60 / 205.20 | 225.19 / 224.35 | 233.35 / 232.48 | 237.32 / 236.44 | 3,307 |
| Current production with counters and exports | 206.58 / 206.04 | 226.13 / 225.53 | 234.35 / 233.75 | 238.39 / 237.78 | 3,360 |
| Frozen production | — | 236.47 / 234.79 | 245.05 / 243.33 | 249.03 / 247.30 | 3,210 |
| Frozen production with clocks | 214.83 / 213.87 | 233.64 / 232.29 | 241.57 / 240.20 | 245.40 / 244.02 | 2,996 |
| Frozen production with counters and exports | 208.56 / 207.75 | 227.17 / 226.32 | 235.36 / 234.44 | 239.40 / 238.36 | 3,009 |
| Receiver-local experimental build with clocks | 192.52 / 188.67 | 212.23 / 207.85 | 220.91 / 216.17 | 224.99 / 220.21 | 2,999 |
| Receiver-local experimental build with counters and exports | 189.49 / 185.73 | 209.27 / 205.15 | 218.09 / 213.66 | 222.22 / 217.76 | 3,281 |

## Production Shipping before entry

Exclusive CPU and elapsed seconds from the clock run. Allocation calls and requested GiB come from the separate traffic run. Values below 0.005 seconds display as 0.00.

| Phase | Elapsed (s) | CPU (s) | Allocation calls | Requested GiB |
| --- | ---: | ---: | ---: | ---: |
| Generic specialization | 57.58 | 57.49 | 508,070,120 | 65.991 |
| Closed assignability matrix | 45.36 | 45.28 | 144,472,970 | 20.230 |
| Verification of selected execution projection | 39.53 | 39.46 | 400,514,809 | 650.645 |
| Fixed-point dispatch | 37.38 | 37.32 | 29,362,688 | 4.497 |
| Reflection roots and source conformance | 9.17 | 9.16 | 9,892,002 | 2.074 |
| Original scopes and verification | 3.84 | 3.83 | 41,294,676 | 11.497 |
| Selected validation and materialization | 3.77 | 3.76 | 4,923,996 | 1.302 |
| Reflection helper generation | 1.84 | 1.84 | 8,480,155 | 2.200 |
| Relocation and remaining projections | 1.70 | 1.69 | 15,393,810 | 3.114 |
| GC support and entry wrapper | 1.63 | 1.63 | 17,626,855 | 2.320 |
| Backend type and dispatch profile | 1.57 | 1.57 | 1,561,063 | 0.186 |
| Method-entry infrastructure | 0.56 | 0.56 | 4,513,870 | 1.163 |
| Stack flow for all selected bodies | 0.42 | 0.42 | 2,134,376 | 0.253 |
| Release link inputs | 0.38 | 0.38 | 0 | 0.000 |
| Native handle inventory | 0.24 | 0.22 | 3,822 | 0.001 |
| Metadata loading | 0.22 | 0.22 | 1,103,940 | 0.354 |
| Boxing projection | 0.13 | 0.13 | 2,463,199 | 0.344 |
| JIT snapshot and host | 0.13 | 0.09 | 568,595 | 0.326 |
| Native data and service declarations | 0.07 | 0.07 | 322,287 | 0.022 |
| CLI and orchestration | 0.06 | 0.06 | 32,345 | 0.006 |
| Initial host import validation | 0.00 | 0.00 | 110 | 0.000 |
| Backend admission | 0.00 | 0.00 | 0 | 0.000 |
| Diagnostic exports | 0.00 | 0.00 | 113 | 0.000 |
| **Total** | 205.60 | 205.20 | 1,192,735,801 | 766.525 |

## First-use CPU

Each row covers only the interval since the preceding milestone. The three compiler columns and the remainder partition interval CPU approximately. Publication counts use the same timed launch.

| Through | Elapsed (s) | CPU (s) | Lowering | Import checks | Compile and publish | Remainder | New bodies |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| listener | 19.18 | 19.14 | 12.09 | 0.21 | 6.62 | 0.22 | 1529 |
| page | 8.16 | 8.13 | 5.92 | 0.08 | 2.06 | 0.06 | 612 |
| quote | 3.97 | 3.96 | 2.47 | 0.09 | 1.30 | 0.09 | 664 |

## Managed-startup suite

The terminal milestone is exit for console cases, the first verified response for the HTTP cases, and the first verified page for Shipping. Entry is measured immediately before invoking the managed entry wrapper. Requested bytes include diagnostic export traffic.

| Workload | Entry elapsed (s) | Entry CPU (s) | Requested GiB | Terminal elapsed / CPU (s) | Published / selected | Largest pre-entry CPU phase |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| entry | 1.127 | 1.124 | 3.60 | 1.14 / 1.13 | 1 / 1 | Original scopes and verification (0.81 s) |
| hello | 1.147 | 1.147 | 3.61 | 1.16 / 1.15 | 3 / 4 | Original scopes and verification (0.81 s) |
| collections | 1.230 | 1.229 | 3.63 | 1.25 / 1.25 | 11 / 15 | Original scopes and verification (0.82 s) |
| reflection | 1.252 | 1.251 | 3.67 | 1.30 / 1.29 | 39 / 57 | Original scopes and verification (0.81 s) |
| di | 1.705 | 1.701 | 4.56 | 1.99 / 1.98 | 168 / 484 | Original scopes and verification (0.91 s) |
| http | 150.620 | 150.324 | 739.76 | 167.83 / 167.47 | 1,991 / 9,198 | Generic specialization (38.40 s) |
| database | 168.451 | 167.873 | 695.11 | 191.36 / 190.67 | 2,545 / 10,001 | Generic specialization (44.29 s) |
| shipping | 205.602 | 205.201 | 766.53 | 233.35 / 232.48 | 2,141 / 12,868 | Generic specialization (57.49 s) |

## Shipping demand

Inventory is from the production allocation run. Counts refer to distinct compiled method indices in each group. A method can appear in more than one group. Compiled IL is the number of source instructions in the published bodies.

| Category | Prepared | By listener | By page | By quote |
| --- | ---: | ---: | ---: | ---: |
| All selected bodies | 12,868 | 1,526 | 2,141 | 2,806 |
| Selected IL instructions | 635,083 | 138,957 | 165,384 | 184,904 |
| Specialized methods | 6,428 | 925 | 1,250 | 1,638 |
| Dispatch implementations | 1,595 | 212 | 276 | 336 |
| Host roots | 271 | 5 | 6 | 6 |
| Native binding wrappers | 150 | 48 | 73 | 89 |

## First observable application work

A separately compiled minimal HTTP app prints as its first authored operation and again after registering its route. These are elapsed seconds on an external clock, using the uninstrumented current production LazyJIT and matching host. Both requests returned HTTP 200 and the complete expected body. The second request measures the same route after first use.

| Milestone | From launch (s) | Since prior milestone (s) | Process CPU (s) |
| --- | ---: | ---: | ---: |
| First application line: STARTING | 150.831 | 150.831 | 150.52 |
| Route registered | 159.731 | 8.900 | 159.41 |
| Listener announced | 160.187 | 0.456 | 159.86 |
| First verified response | 167.466 | 7.279 | 167.14 |
| Second verified response | 167.592 | 0.127 | 167.26 |

[Fixture](progress/Main.rvn) · [Raw observations](progress/results.json)
