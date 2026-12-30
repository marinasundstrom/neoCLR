# Cost of the remaining receiver checks

This profile covers the ordered receiver loop in the experimental [candidate filter](../receiver-candidate-filter/README.md). It measures the exact checks that survive filtering during each of the shipping app’s two specialization passes. Display dispatch, skipped string entries, the separate string fast path and final intrinsic projection are outside the measured population.

## Results

Across both passes, the linker performed 21,284,534 exact checks on 733,895 distinct receiver–target pairs. The repeat spent 36.43 seconds of thread CPU in the check batches.

| Target kind | Checks, both passes | Negative checks | Distinct pairs across both | Batch CPU | Share |
| --- | ---: | ---: | ---: | ---: | ---: |
| Variant or lowered interface | 20,328,878 | 20,285,848 | 705,760 | 34.888 s | 95.76% |
| Invariant interface | 276,060 | 244,088 | 1,934 | 0.882 s | 2.42% |
| Class | 672,220 | 671,864 | 26,065 | 0.635 s | 1.74% |
| Invariant interface, receiver mask unavailable | 7,376 | 7,352 | 136 | 0.028 s | 0.08% |
| Other | 0 | 0 | 0 | 0.000 s | 0.00% |

Four collection contracts accounted for 34.40 seconds (94.4% of all measured check CPU). In descending order these were `Iterator<T>` (14.28 s), `Iterable<T>` (7.47 s), `Collection<T>` (6.45 s) and `Sequence<T>` (6.20 s). The audit and timing repeat agreed on checks and answers for each target definition. Each produced the same 119,800,075 bytes of linked module and report as the preceding filter experiment. The audit took 165.05 seconds elapsed and 164.47 seconds of process CPU. The timing repeat took 149.52 and 149.31 seconds respectively. [Fingerprints and per-pass measurements](results.json)

## Next experiment

Start with `Iterator<T>`. Count how often the receiver’s transitive interface closure lacks the target’s generic definition, accounting for lowered interfaces that share a source definition. A complete closure with no compatible definition could rule out the receiver before comparing type arguments. For incomplete metadata or a possible match, retain the existing check, including variance and ambiguity handling. Audit every proposed rejection and measure the cost of the filter itself. If most receivers already have a compatible definition, profile copying and scanning the interface closure before adding an index.

Class checks account for 0.64 seconds across both passes. A class lookup optimization has little scope to improve this workload. These batch timings identify expensive contracts. They do not separate the costs of retrieving the closure, scanning it and comparing generic arguments, or measure application readiness.

## Method

One release executable linked the local shipping assembly twice on macOS, with identical assembly inputs. Both runs stopped after serializing the selected module and report, before managed entry. This workload requires no listener, tunnel or database request.

The first run recomputed every proposed filter rejection with the original operation. For every surviving check it interned the complete receiver and target metadata types using structural equality and recorded the pair of IDs, boolean answer and pass. Hash collisions therefore cannot merge distinct types. The census includes per-pass distinct positives and negatives and the cumulative number of unique pairs across passes. Counts by target definition pool its generic instantiations; pair identity preserves the full arguments.

The second run omitted the census and rejection audit. It partitioned the surviving receivers for a contract into batches by kind, timed the exact conformance loop and wrote the decisions back by original receiver index before visiting implementations. The macOS thread CPU and monotonic wall clocks bracket a nonempty batch. Selection of candidates, interning, reporting and visiting implementations are outside that interval. The timed loop includes reading each receiver and storing the boolean. The measurement record includes batch counts and singleton counts to expose timer granularity.

Class means a target with record representation. Variant includes native lowered interfaces handled by the same variance-aware path. Invariant-interface checks are split according to whether the filter had a usable receiver mask. A missing mask falls back to the full check. Other unsupported targets have their own bucket. The report counts exact checks independently of how many interfaces a receiver implements.

## Reproduction

Apply [the private probe](measure.patch) to the [filter revision](https://github.com/marinasundstrom/neoCLR/commit/4b3ee5d48) with `git apply --unidiff-zero` and build `neoclr-codegen` in release mode. Pass the same local shipping argument file used by [the preceding comparison](../receiver-candidate-filter/README.md) to the [two-link harness](measure.py).

```sh
python3 measure.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/empty/results
```
