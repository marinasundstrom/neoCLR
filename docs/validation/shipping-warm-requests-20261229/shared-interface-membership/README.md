# Sharing receiver membership across four collection interfaces

This experiment extends the [Iterator-only lookup](../iterator-conformance/README.md) to `Iterator<T>`, `Iterable<T>`, `Collection<T>` and `Sequence<T>` in the local shipping link.

## Results

The shared table prepared 2,005 distinct receiver keys in the first pass and 2,005 in the second. The first pass populated 25,273 ordered receiver slots across waves. The audit repeated every one of the 17,828,966 proposed rejections with exact conformance checking. All were negative.

| Contract | Checks, two passes | Audited rejections | Rejected | Fallback checks | Exact positives |
| --- | ---: | ---: | ---: | ---: | ---: |
| `Iterator<T>` | 8,390,228 | 7,658,052 | 91.27% | 8,512 | 16,284 |
| `Iterable<T>` | 4,316,866 | 3,745,580 | 86.77% | 4,408 | 9,806 |
| `Collection<T>` | 3,722,602 | 3,259,492 | 87.56% | 3,820 | 8,496 |
| `Sequence<T>` | 3,602,518 | 3,165,842 | 87.88% | 3,704 | 8,098 |

One audit and six timed links produced byte-identical modules and reports (119,800,075 bytes each). Counts and positive answers matched the earlier target-kind census in each pass. [Individual runs, per-pass counters and fingerprints](results.json)

| Run | Prepare CPU | Four families CPU | Discovery CPU | Whole-link CPU | Elapsed | Peak retained bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 · baseline | 0.00 s | 47.71 s | 65.92 s | 223.86 s | 260.63 s | 0 |
| 2 · iterator | 0.09 s | 28.56 s | 44.17 s | 195.72 s | 212.73 s | 2,005 |
| 3 · shared | 0.04 s | 10.29 s | 26.47 s | 174.34 s | 191.18 s | 711,572 |
| 4 · shared | 0.05 s | 12.61 s | 34.38 s | 208.40 s | 290.45 s | 711,572 |
| 5 · iterator | 0.10 s | 33.19 s | 52.54 s | 217.17 s | 276.59 s | 2,005 |
| 6 · baseline | 0.00 s | 47.59 s | 63.88 s | 192.00 s | 208.97 s | 0 |

Mean discovery CPU was 64.90 s with direct checks, 48.35 s with Iterator-only and 30.43 s with shared membership. Mean whole-link CPU was 207.93, 206.45 and 191.37 s respectively. Shared membership preparation took 0.04 s on average across both passes.

The focused release tests passed for inherited and substituted interface views, fallback and collisions, and receivers discovered between contracts in the same wave.

## Decision

Keep shared membership experimental. It saved 21.38 and 8.77 seconds of whole-link CPU against Iterator-only in the two rounds. Against direct checking, it saved 49.52 seconds in the first round and cost an extra 16.40 seconds in reverse order. Discovery improved in both rounds against both controls. Before changing the default, isolate the variation after discovery and repeat the whole-link comparison under steadier machine load.

## What the three configurations compare

All three use the same release executable, assembly inputs, roots and existing filter for unrelated invariant interfaces. The baseline uses direct conformance checks for all four collection contracts. The Iterator-only configuration uses the earlier wave-local receiver list for that interface and direct checks for the other three. Shared membership walks the transitive interface closure once per distinct eligible receiver in each immutable specialization pass. It stores four membership bits in one mask. Missing or incomplete receiver metadata retains the exact check.

The shared table keys each receiver by its full serialized metadata type. Hash collisions compare key bytes, including generic arguments. Ordinary interface views match by definition identity and lowered views by their native source definition. A set bit only admits a candidate for exact conformance checking, which resolves substitutions, variance and ambiguity. New shapes append to the current wave’s ordered list. When a later wave encounters the same receiver, it retrieves the mask from the pass-local table.

The audit checks every proposed skip with the original conformance routine. Two timed rounds use opposite orders. In each, a fresh process stops after linking and serializing its module and report. The harness checks every byte against the audit output and verifies the historical shipping fingerprint. Each timed mode records the same encounter and positive-result counters and visits accepted receivers in their original order.

Preparation CPU covers additions to the ordered lists and shared membership table, including constructing keys and retrieving interface views. Batch CPU includes preparation and checking candidates for the four contracts. Discovery CPU spans both specialization discovery loops. Whole-link process CPU and elapsed time also include loading, verification, later linking stages and output serialization. Timing boundaries surround batches or phases. Peak retained membership memory counts requested heap bytes for the hash table, owned keys, reusable key buffer and wave list at the same instant. This excludes allocator overhead, temporary interface views, existing runtime metadata caches and shared instrumentation. Each receiver entry serves all four interfaces, so the shared bytes are counted once.

## Reproduction

Apply [the experimental patch](measure.patch) to [the candidate-filter revision](https://github.com/marinasundstrom/neoCLR/commit/4b3ee5d48) with `git apply --unidiff-zero` and build `neoclr-codegen` in release mode on macOS. Run the [local harness](compare.py) with the shipping arguments and the preceding target-kind reference.

```sh
python3 compare.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/new/results --reference ../conformance-target-kinds/results.json
```
