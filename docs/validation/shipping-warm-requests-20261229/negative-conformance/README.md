# Specialization conformance cache

A cache belongs to one expansion of one immutable joined module. It records only false answers to the existing receiver–target check. The cache assigns local IDs to complete metadata types, including generic arguments. A slot identifies one exact target and one group of 64 receiver IDs. A set bit means that this particular receiver was checked and rejected. Evicting a slot forgets its answers. Positives, unknown pairs and types beyond the 4,096-ID admission limit use the existing check. Discovery, ordering and the underlying conformance rules are unchanged.

## Integration decision

The implementation remains on the [experiment branch](https://github.com/marinasundstrom/neoCLR/tree/codex/pass-local-negative-conformance). The trace establishes repeatable reuse and the four link results establish equivalence for this workload. The timing pairs do not establish a consistent shipping startup benefit. Keep the current main and bootstrap specialization paths. For a follow-up, resolve the target identity once per contract and the receiver identity once as it enters the ordered inventory. This would remove structural hash lookups from the repeated inner-loop check. Measure specialization-thread CPU and repeat paired launches with the per-check timers disabled before revisiting integration.

## Choosing the size

The sizing run recorded the actual sequence of receiver ID, target ID and Boolean result in the two shipping specialization passes. Each replay reset the cache at each pass boundary and ran the same block lookup, growth and replacement code as the implementation. A hit on an observed positive result fails the replay. The capacity is a ceiling on bits, not a promise that every bit will contain a useful answer. The slot table starts at 16 blocks and grows on collisions. The type-ID map and its owned metadata keys are additional storage.

The selection rule was to test the smallest capacity delivering at least 95% of the hit count at the best tested capacity. Hit counts measure reuse for this input. The end-to-end experiments measure whether it buys enough time after lookup and insertion costs.

| Maximum answer positions | Allocated block table | Negative checks avoided per pass | Share of negative checks |
| ---: | ---: | ---: | ---: |
| 65,536 | 16 KiB | 3,315,735 | 23.4% |
| 262,144 | 64 KiB | 4,470,700 | 31.6% |
| 524,288 | 128 KiB | 5,726,747 | 40.5% |
| 1,048,576 | 256 KiB | 7,277,918 | 51.4% |

Both pass traces produced the same counts, including 37,794 positive and 14,156,699 negative answers each. Only the largest tested capacity met the selection threshold. The gap between its 7.28 million hits and the 13.27 million repeated negatives is the cost of forgetting answers under this placement and replacement policy. The type-ID admission limit was checked separately from slot collisions.

## Shipping startup

Four release processes ran serially on the shared machine, each starting cold. The single binary selects direct or cached checks at the same three specialization call sites. Times are seconds, rounded. Selection covers both selection passes. All milestones are cumulative from process launch.

| JIT | Cache | Specialization | Selection | Link complete | Managed host entry | Listening | First page | First quote |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lazy | direct | 117.19 | 73.98 | 289.92 | 385.76 | 411.65 | 423.62 | 428.59 |
| lazy | 256 KiB table | 114.87 | 121.51 | 339.51 | 436.15 | 474.89 | 484.31 | 490.17 |
| eager | direct | 92.57 | 93.93 | 275.12 | 546.66 | 546.80 | 546.82 | 546.88 |
| eager | 256 KiB table | 192.75 | 181.19 | 489.25 | 1013.17 | 1013.26 | 1013.29 | 1013.35 |

The probe serializes the selected module and report immediately after the link milestone. That diagnostic write is included in later milestones in all four runs. The two passes processed 11,392 and 11,395 methods in each run. All four outputs matched byte for byte and matched the previous experiment’s fingerprint. The two HTTP checks exercised both cold request paths.

On lazy JIT the two passes spent 24.55 s looking up keys and 0.43 s inserting negative answers. Total specialization changed by -2.31 s. The cached run spent 121.51 s in dispatch selection, 96.17 s from the diagnostic write to managed host entry, and 38.74 s from host entry to listener readiness. Each end-to-end comparison is one pair on a shared machine.

On eager JIT the two passes spent 40.74 s looking up keys and 0.64 s inserting negative answers. Total specialization changed by +100.18 s. The cached run spent 181.19 s in dispatch selection, 523.40 s from the diagnostic write to managed host entry, and 0.09 s from host entry to listener readiness. Each end-to-end comparison is one pair on a shared machine.

In the first pass the cache held 3,337 type keys, with 1,213,790 bytes in nested payloads, and 262,144 bytes in slots. The type map reported room for 3,584 entries, each 80 bytes before hash-table overhead. These are storage components at pass end. They exclude allocator overhead, temporary growth allocations and process RSS. All four cached passes admitted every observed type. The timers include type hashing and the block probe on both hits and misses. Only the cached path pays for the lookup and insertion timers. The startup deltas therefore include unequal instrumentation overhead as well as differences in machine load. The experiment branch omits the timers. [Per-pass results, timings and fingerprints](results.json)

## Reproducing the measurements

For the trace, apply the [preceding conformance timing probe](../startup-memory/README.md) in timing mode to a private checkout of `4b72d46df`, then apply [the trace hook](trace.patch) with `git apply --unidiff-zero`. Set `NEG_TRACE` to a new file and run the same shipping assembly with the timing binary. Each little-endian 64-bit entry contains a 32-bit receiver ID, a target ID and the answer bit. An all-ones entry ends a pass. To replay, use the experimental checkout and compile the code below from its root with this directory in `profile`. The replay runner shares the experimental table implementation.

```sh
sed -n '/^#\[derive(Clone, Copy, Default)\]/,/^pub(super) struct Conformance/{ /^pub(super) struct Conformance/!p; }' \
  runtime/codegen/src/specialization_conformance.rs > "$scratch/replay.rs"
cat "$profile/replay.rs" >> "$scratch/replay.rs"
rustc --edition 2024 -O "$scratch/replay.rs" -o "$scratch/replay"
"$scratch/replay" "$NEG_TRACE"
```

For the live comparison, apply the [measurement patch](profile.patch) to a private checkout of [the experimental implementation](https://github.com/marinasundstrom/neoCLR/commit/9614fe37b) with `git apply --unidiff-zero`. Build the release code generator and run the [shipping startup workload](../startup-memory/README.md) with `NEG_OUTPUT` set to a fresh file for each run. Set `NEG_BITS=0` for direct conformance checks, or `NEG_BITS=1048576` for the selected table. Use `NEOCLR_JIT_LAZY=1` for lazy and `0` for eager. The probe emits two pass and selection timings, cache counters, and markers immediately after linking, after serializing the module and report, and before calling the managed host. Readiness is the server’s listening message. Each process serves the English form followed by a PostgreSQL-backed quote for 2.5 kg to Sweden. The quote must return 120.00.
