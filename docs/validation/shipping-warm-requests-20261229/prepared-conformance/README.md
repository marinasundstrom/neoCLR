# Preparing conformance identities at inventory boundaries

The previous bounded-cache experiment spent 25–41 seconds looking up structurally keyed types. This comparison moves the receiver lookup to admission into the ordered wave inventory and the target lookup to the contract boundary. It retains the [previous table](../negative-conformance/README.md), its 4,096-type admission limit, 16,384-block ceiling, exact-key comparisons and collision eviction policy. An unadmitted identity always takes the ordinary conformance path. The pass reads one immutable source module.

## Comparison

Every process loads the same shipping assembly and dependencies, starts a private listener, serves the English form and returns the PostgreSQL quote of 120.00 for 2.5 kg to Sweden. The harness compares the entire serialized selected module and report with the first output and checks the previously qualified fingerprint. Each of the following modes is selected on the same release executable.

| Mode | Identity preparation | Receiver check |
| --- | --- | --- |
| Direct (0) | Skipped | Existing conformance operation |
| Prepared/direct (1) | Once per inventory entry and contract | Existing conformance operation |
| Prepared/cached (2) | Same as mode 1 | Negative cache with direct conformance on miss or admission failure |

The first round interleaves engines and policies. The second runs the reverse order. Processes run serially against the private benchmark ports, independent of the shared demo. Judge the change on repeatable specialization CPU savings in both JITs, supported by first-quote CPU and elapsed milestones. A high cache-hit rate alone would be insufficient to enable the change.

The probe times batches with a monotonic elapsed clock and the macOS process CPU clock. There are no timers inside the receiver-check loop. Each contract resolves its target ID, checks the intrinsic string fast path, extends the inventory if required, prepares any additional receiver IDs and evaluates the candidates in their original order. Only the diagnostic builds materialize the candidate list to stop the filter timer before visiting the selected implementations. All modes do this. Timing the intrinsic projection as a batch includes construction of the projected interface list. Phase timings overlap the enclosing specialization interval.

At map insertion a thread-local allocator probe counts net requested bytes for cloned structural keys and the hash table, including control storage and unused buckets. The block table and receiver-ID or intrinsic-target-ID vector contribute their allocated capacity in bytes. The reported heap high-water mark is the largest simultaneous retained sum at a contract boundary or after intrinsic projection. Inline headers, allocator padding and temporary overlapping allocations during table growth are distinct from this heap measure. Input metadata and the diagnostic candidate list are shared costs outside the cache.

## Results

Each cell shows mean elapsed / process CPU seconds over two fresh processes. The individual runs, input fingerprints, cache counters and milestone times are in [the measurement record](results.json).

| JIT | Policy | Identity preparation | Conformance processing | Specialization | Link complete | First verified quote |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| lazy | Direct | 0.01 / 0.01 | 83.34 / 70.84 | 102.97 / 87.18 | 310.96 / 253.75 | 478.87 / 394.78 |
| lazy | Prepared/direct | 0.07 / 0.06 | 76.83 / 72.98 | 94.78 / 89.82 | 303.73 / 272.84 | 487.22 / 424.38 |
| lazy | Prepared/cached | 0.09 / 0.06 | 50.47 / 38.20 | 76.08 / 56.08 | 294.06 / 228.15 | 508.14 / 384.17 |
| eager | Direct | 0.01 / 0.01 | 63.40 / 62.25 | 77.42 / 75.91 | 218.41 / 214.19 | 481.22 / 451.42 |
| eager | Prepared/direct | 0.11 / 0.08 | 96.19 / 79.68 | 122.50 / 99.66 | 385.06 / 287.92 | 639.54 / 524.17 |
| eager | Prepared/cached | 0.07 / 0.06 | 40.94 / 37.35 | 59.39 / 54.01 | 271.06 / 231.28 | 535.17 / 476.24 |

Conformance processing covers contract classification, the string fast path, the ordered receiver filter and the intrinsic projection. It excludes measured ID preparation, wave inventory construction, successful string implementation resolution and visiting the selected receiver implementations. It includes the diagnostic candidate collection, bookkeeping and building the final projected list. The measurements bracket whole batches. The direct preparation column is the cost of the empty timing boundaries.

The first cached pass made 34,186 identity-map requests, admitted 3,338 of 4,096 possible identities (81.5% occupancy), and recorded 0 refusals and 0 direct fallback checks for missing identities. Of 14,194,493 checks, 7,278,734 hit (51.3% of all checks, 51.4% of negative checks). It recomputed 6,877,965 negative and 37,794 positive answers. The regression fixture exhausts the ID table, then checks a newly discovered receiver with a known positive conformance. The previous per-check interning order produced 7,277,918 hits. Boundary preparation numbers some types earlier, changing the hit count by +816 without changing the table policy or linked traversal output.

| Peak retained storage | First cached pass |
| --- | ---: |
| Identity map, including keys and bucket allocation | 1,545,587 B |
| Negative blocks | 262,144 B |
| Inventory ID vector, maximum capacity | 8,192 B |
| Simultaneous cache-owned heap at sampled boundaries | 1,815,923 B |
| Cache header and active ID vector header, additional inline storage | 104 B |

All twelve complete module/report pairs matched byte for byte, including method discovery order. The first and second passes processed 11,392 and 11,395 methods respectively. Every process served the English form and calculated the expected 120.00 PostgreSQL quote.

The focused release specialization tests passed (37 passed, one ignored). They cover ordered entries added mid-wave, distinct closed generic targets, module boundaries, collision eviction and a positive receiver first seen after ID exhaustion.

## Decision

Keep the cache on the experiment branch. Continue using direct conformance checks on main and bootstrap. Mean specialization CPU went from 87.18 to 56.08 s on lazy JIT and from 75.91 to 54.01 s on eager JIT. Across the entire launch to the verified quote, mean process CPU changed by -10.61 s on lazy and +24.81 s on eager. Mean elapsed time to the first quote increased in both cached comparisons. Prepared/direct and direct perform identical conformance decisions yet their startup times also varied substantially. These are shared-machine observations from two runs per configuration. They establish a phase improvement, with insufficient evidence of an end-to-end startup improvement on both JITs. The work measured here runs in native link preparation after assembly loading and before managed entry. This experiment does not isolate binary decoding or change the JIT compilation policy.

A possible next experiment is conservative candidate filtering. For an ordinary closed nominal receiver, index all transitively reachable base and interface definitions. A missing target definition can rule out a pair only when that inventory is complete. Preserve the existing checks for generic variance, scoped identity, projected scalars, structural types and incomplete metadata, and use the exact relationship check for every surviving pair. Measure filter construction and compare every decision with the direct path before considering integration.

## Reproduction

Apply [the phase and memory probe](measure.patch) to [the candidate](https://github.com/marinasundstrom/neoCLR/commit/c13420afc) in a private checkout with `git apply --unidiff-zero`, then build the release code generator on macOS. Run the comparison harness with the SDK’s shipping codegen arguments in a shell-quoted argument file. Supply the benchmark database credentials and demo environment as for the [shipping startup fixture](../startup-memory/README.md). The harness replaces the executable and HTTP port. It fingerprints the executable and file inputs, checks the response bodies and records process CPU and elapsed seconds from launch through the first quote.

```sh
python3 compare.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/empty/results --port 55571
```
