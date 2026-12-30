# Reusing implementation searches during fixed-point dispatch

The [dispatch census](../fixed-point-dispatch/README.md) found that each shipping selection pass returned 49,340 target rows from 4,023 distinct successful receiver–contract pairs. This experiment asks whether remembering the resolved method row, or the absence of an Object override, reduces CPU for a complete local link.

## Results

Per selection pass, the cache answered 73,591 of 80,160 implementation searches (91.8%). It returned a previously resolved method 45,317 times and a previously established missing override 28,274 times. The remaining 6,569 searches populated the table. Both passes reached 7,168 usable slots. These are row and capacity counts; allocated bytes and peak RSS were not measured in this experiment.

| Run | Policy | Fixed-point CPU / elapsed (s) | Whole-link CPU / elapsed (s) |
| --- | --- | ---: | ---: |
| 1 | direct | 76.94 / 95.39 | 244.16 / 285.96 |
| 2 | cached | 33.00 / 33.15 | 164.49 / 164.93 |
| 3 | cached | 30.07 / 30.13 | 152.65 / 153.00 |
| 4 | direct | 44.16 / 44.76 | 173.86 / 177.49 |
| 5 | audit | 53.57 / 60.60 | 200.00 / 215.55 |

In forward and reverse order, direct minus cached fixed-point CPU was +43.94 s, +14.09 s. Whole-link CPU differences were +79.67 s, +21.21 s in the same order. The direct controls themselves differed by 70.30 s in whole-link CPU. The audit’s timings include both consulting the table and repeating the original lookup, so the audit is excluded from the performance comparison.

All five links reproduced the same 119,800,075-byte module and report as the preceding study. The audit checked 147,182 hits across both passes against fresh resolution. [Per-pass counts, timings and fingerprints](results.json)

The fixed-point loop used less CPU in both orders. The 70-second spread between direct whole-link controls makes the end-to-end magnitude uncertain. This supports qualifying the pass-local table for the shared selector. The candidate and probe are published as reproducible experiment patches; the production selector still uses direct implementation lookup.

The subsequent [shipping startup qualification](shipping/README.md) measured the first page and PostgreSQL quote on both JITs. The dispatch CPU differences changed sign in reverse order. Direct lookup remains the production default.

## What the candidate reuses

The table belongs to one fixed-point search in one immutable expanded module. Its key is the pair of exact receiver type and contract method row indices. A stored target is a method row in that same module. A missing Object override is also reusable. A lookup error propagates immediately and creates no entry.

Every wave still enumerates receiver rows in declaration order. Box visibility, construction, closed-owner conformance and receiver representation are checked before using the table. Previously unseen pairs follow the original lookup, including inherited, virtual and explicitly mapped implementations. The table is released when the wave loop ends, before materialization or final dispatch-table emission.

## Procedure

A single fingerprinted release executable uses direct search or the candidate table on the same local shipping assemblies, host roots and bindings. Two serial comparisons use reverse order. A fifth, untimed-for-comparison audit recomputes every cache hit, including missing overrides, and asserts equality with direct resolution. Each run compares the entire serialized module and report against the first control and the previous study’s fingerprint.

CPU for a fixed point is the macOS process CPU clock sampled around the complete wave loop. Elapsed time uses a monotonic clock at the same boundaries. Whole-link CPU is child user plus system CPU from launch to exit after serialization. Both modes count lookup attempts. Cache hits are counted in the cached and audit configurations. No per-query clocks or receiver census run. This measures common linker preparation before either JIT compiles managed code.

The focused selector suite exercised ten behavioral cases under direct, cached and audit configurations. They include an explicitly mapped interface method, a Char override reached through another dispatch, and a boxed value whose receiver inventory starts empty, grows, repeats and becomes empty again. The ignored case is the suite’s manual timing probe. Run the tests on the instrumented checkout with `TARGET_MODE=audit cargo test --release -p neoclr-codegen --lib composition_admission_tests`.

## Reproduction

Apply [the candidate](candidate.patch) followed by [the diagnostic patch](probe.patch) with `git apply --unidiff-zero` to [the measured source revision](https://github.com/marinasundstrom/neoCLR/commit/218aa6e701133df53b5569f3ff51b507688cfac7). Build with `cargo build --release -p neoclr-codegen` on macOS and run the [serial comparison](compare.py) with the same shipping assembly set.

```sh
python3 compare.py --binary /path/to/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/new/results --reference ../fixed-point-dispatch/results.json
```
