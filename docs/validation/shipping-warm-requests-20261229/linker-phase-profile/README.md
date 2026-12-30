# Where the shipping linker spends CPU

The [shared membership comparison](../shared-interface-membership/README.md) measured a repeatable reduction in discovery CPU and variable whole-link timings. This profile measures the rest of the same local link, including the two specialization and selection passes.

All nine local links produced byte-identical modules and reports (119,800,075 bytes each). The largest unaccounted remainder was 0.52 CPU seconds and 1.06 seconds elapsed. Input and executable fingerprints were rechecked after the final run.

## Decision

Keep shared membership experimental. Discovery saved CPU in all three bracketed comparisons. In the middle comparison it saved 29.07 s, but dispatch consumed 35.80 s more than the neighboring direct mean. All counted dispatch queries, scans and returned targets matched. Over the three comparisons, dispatch moved in both directions. The measurements do not identify a reproducible increase in dispatch work caused by the table.

The next profile should split fixed-point dispatch into receiver inventory construction, target search and relationship resolution. Also split reflection metadata binding from the boxing and other projection steps currently timed together. Reflection/boxing requested about 22.14 GiB through 150.8 million allocation calls per link. Profiling those callers would establish which ones are worth changing. Verification, materialization and serialization are accounted for separately below.

## Work performed

| Counter | First pass | Second pass |
| --- | ---: | ---: |
| Shape rows materialized | 3,554 | 3,554 |
| Method instances | 11,392 | 11,395 |
| Function clones | 6,113 | 6,115 |
| Functions in expanded module | 17,113 | 17,115 |
| Fixed-point receiver scans | 14 | 14 |
| Fixed-point dispatch queries | 134,842 | 134,884 |
| Targets returned, including revisits | 49,340 | 49,340 |

Original verification visited 9,045 IL bodies and 299,468 reachable instructions. Serialization emitted a 64,739,257-byte module and a 55,060,815-byte report, plus three tuple delimiters. The harness asserts equality of these work counts between runs. Discovery is the intentional exception: every shared pass avoids 8,914,483 exact conformance checks, with the same positive answers and visited method counts as direct discovery.

The 711,572-byte peak included the wave-local receiver list. That list goes out of scope at the end of its wave. In each shared pass, the remaining table owned 707,562 bytes at its final use. Bracketing its explicit destructor with allocator counters recorded exactly 707,562 bytes freed before materialization. A process allocator may keep the underlying pages reserved for reuse.

## Timing results

| Run | Policy | CPU s | Elapsed s | Outside phases CPU / elapsed s |
| --- | ---: | ---: | ---: | ---: |
| 1 | direct | 228.53 | 288.65 | 0.34 / 0.68 |
| 2 | direct | 223.64 | 252.74 | 0.35 / 0.46 |
| 3 | shared | 170.10 | 185.89 | 0.33 / 0.38 |
| 4 | direct | 259.05 | 464.53 | 0.40 / 0.76 |
| 5 | shared | 282.52 | 477.56 | 0.52 / 0.87 |
| 6 | direct | 273.07 | 352.04 | 0.41 / 0.58 |
| 7 | shared | 289.44 | 534.09 | 0.44 / 0.88 |
| 8 | direct | 355.46 | 687.05 | 0.41 / 0.78 |
| 9 | direct | 368.40 | 708.85 | 0.47 / 1.06 |

The six direct controls had the following spread. Process CPU was 266.06 s median (223.64–368.40 s); adjacent changes -4.89 and +12.94 s. Elapsed time was 408.28 s median (252.74–708.85 s); adjacent changes -35.91 and +21.81 s. For each shared run, the table below subtracts its cost from the mean of the direct runs immediately before and after it. Positive values indicate a saving. These local comparisons share controls and are not independent samples.

| Shared run | Discovery CPU saved (s) | Dispatch CPU saved (s) | Reflection/boxing CPU saved (s) | Whole-link CPU saved (s) | Whole-link elapsed saved (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3 | 40.24 | 9.31 | 19.01 | 71.25 | 172.74 |
| 5 | 29.07 | -35.80 | -3.28 | -16.46 | -69.27 |
| 7 | 47.37 | -9.91 | -11.36 | 24.82 | -14.55 |

## Phase breakdown

Cells are per-policy arithmetic means. Repeated passes are summed for timing and allocation traffic. The live-heap column uses the boundary after the last occurrence in each process. The raw record retains both passes separately, allocation calls, freed bytes, live blocks, reserved heap, work counters and the unaccounted remainder. [Per-run phase records and fingerprints](results.json)

| Phase, repeated passes summed | Direct CPU / elapsed s | Shared CPU / elapsed s | Direct / shared allocation traffic (MiB) | Direct / shared live heap at last exit (MiB) |
| --- | ---: | ---: | ---: | ---: |
| cli | 0.00 / 0.00 | 0.00 / 0.00 | 0.0 / 0.0 | 0.1 / 0.1 |
| load inputs | 0.30 / 0.43 | 0.28 / 0.38 | 362.1 / 362.1 | 203.3 / 203.3 |
| validate inputs | 0.00 / 0.00 | 0.00 / 0.00 | 0.9 / 0.9 | 203.3 / 203.3 |
| bind original program | 5.22 / 6.89 | 4.46 / 5.07 | 9446.1 / 9446.1 | 419.7 / 419.7 |
| verify original program | 1.70 / 2.55 | 1.28 / 1.38 | 2871.7 / 2871.7 | 203.3 / 203.3 |
| join and prepare roots | 18.99 / 27.15 | 19.12 / 28.04 | 3486.6 / 3486.6 | 934.6 / 933.0 |
| specialization setup | 0.06 / 0.14 | 0.08 / 0.22 | 15.4 / 15.4 | 1541.9 / 1540.3 |
| discovery | 83.82 / 126.84 | 40.20 / 64.55 | 52544.5 / 23419.3 | 1870.2 / 1869.3 |
| release membership | 0.00 / 0.00 | 0.00 / 0.00 | 0.0 / 0.0 | 1870.2 / 1868.6 |
| materialize shapes and specialization report | 1.03 / 3.49 | 1.08 / 3.64 | 584.2 / 584.2 | 1911.3 / 1909.7 |
| before selection | 0.04 / 0.10 | 0.04 / 0.10 | 0.0 / 0.0 | 1900.3 / 1898.7 |
| validate selection source | 0.02 / 0.04 | 0.02 / 0.03 | 3.3 / 3.3 | 1900.3 / 1898.7 |
| selection indexes and roots | 0.05 / 0.08 | 0.06 / 0.08 | 19.3 / 19.3 | 1905.7 / 1904.1 |
| dispatch fixed point | 85.63 / 129.77 | 92.85 / 152.60 | 4689.2 / 4689.2 | 1941.9 / 1940.3 |
| project selected module and report | 8.33 / 13.22 | 9.11 / 16.14 | 1317.1 / 1317.1 | 2185.7 / 2184.1 |
| host roots and cleanup | 0.63 / 3.18 | 0.55 / 2.57 | 0.2 / 0.2 | 1537.7 / 1536.1 |
| restore identities and relationships | 1.61 / 3.84 | 1.35 / 2.29 | 749.6 / 749.6 | 1783.1 / 1781.5 |
| native bindings | 0.11 / 0.27 | 0.09 / 0.14 | 0.4 / 0.4 | 1783.4 / 1781.8 |
| dispatch and member projection | 1.40 / 3.11 | 1.31 / 2.14 | 1003.4 / 1003.4 | 1792.5 / 1790.9 |
| reflection and boxing | 74.46 / 133.49 | 74.10 / 116.27 | 22669.3 / 22669.3 | 2051.3 / 2049.7 |
| finalize module and report | 0.23 / 1.18 | 0.24 / 0.79 | 38.6 / 38.6 | 2057.9 / 2056.3 |
| serialize module | 0.33 / 0.94 | 0.36 / 0.99 | 0.0 / 0.0 | 2057.9 / 2056.3 |
| serialize report and flush | 0.33 / 1.54 | 0.33 / 1.04 | 0.0 / 0.0 | 2057.9 / 2056.3 |
| remainder | 0.40 / 0.72 | 0.43 / 0.71 | — | — |
| whole | 284.69 / 458.97 | 247.35 / 399.18 | — | — |

## Method

The sequence is direct, direct, shared, direct, shared, direct, shared, direct, direct. Each link runs in a fresh process. The adjacent direct pairs at the start and end measure ordinary variation without changing policy. The direct links bracketing each shared link provide local comparisons as machine load changes. These observations are descriptive; they are consecutive trials on a shared machine. Other development activity continued, including checkout of the documentation worktree during the final direct control.

Every phase uses the macOS process CPU clock and a monotonic elapsed clock. Phase intervals are disjoint. The outer harness measures child user plus system CPU and elapsed time from process launch to exit. Subtracting the sum of the measured intervals gives the unaccounted remainder, including startup, exit and probe reporting. The two CPUs have process scope. No per-check timers run. The profile stops after the buffered module/report output is flushed and does not start the managed app.

A wrapper around the Rust system allocator counts successful allocation calls, bytes requested and bytes freed on the linker thread. Reallocation counts the new request and releases the old size, even if the allocator grows the block in place. These are allocation-traffic measurements. At each boundary the probe also samples live allocation blocks, live bytes and reserved bytes across all macOS malloc zones. The snapshots include process allocations beyond Rust. An end-of-phase snapshot is neither an in-phase peak nor memory owned exclusively by that phase. Timings include the same lightweight allocation counters in all configurations.

The discovery loop drops the wave-local receiver list at wave end. This probe explicitly drops the pass-wide membership table after discovery and before shape materialization. It measures the exact requested bytes released by that drop and compares them with the table, full-identity keys and scratch buffer owned at its last use. The prior experimental implementation allowed the pass-local table to live to the end of the function.

The discovery interval includes rewriting discovered method instances. The materialization interval begins when discovery reaches its fixed point and covers emitting private shapes and building the specialization report. The dispatch fixed-point interval excludes the later construction of the selected module and dispatch report. Reflection/boxing includes the reflection adapters, enum queries, erased values, union and boxing projections, and reflection metadata binding.

Verification counts verified IL bodies and their reachable instructions. Dispatch counts receiver scans, calls to the fixed-point target search and returned targets, including repeat discoveries. Materialization counts shape rows, method instances and clones. Serialization reports the exact module and report byte lengths separately, excluding the three outer tuple delimiters. Every output is compared byte for byte with the first output and against the historical fingerprint.

## Reproduction

Apply [the full diagnostic patch](measure.patch) to [the candidate-filter revision](https://github.com/marinasundstrom/neoCLR/commit/4b3ee5d48) with `git apply --unidiff-zero` and build `neoclr-codegen` in release mode on macOS. Run [the serial harness](compare.py) with the local shipping arguments and the [reference input fingerprints](../conformance-target-kinds/results.json).

```sh
python3 compare.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/new/results --reference ../conformance-target-kinds/results.json
```
