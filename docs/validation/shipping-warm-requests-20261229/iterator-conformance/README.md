# Filtering receivers for Iterator<T>

The [target-kind profile](../conformance-target-kinds/README.md) attributed 14.28 seconds of shipping link CPU to checks against `System.Collections.Iterator<T>`. This experiment asks how often a receiver lacks *any* implementation of that generic interface and what it costs to use that information during specialization.

## Results

In each pass, 1,831 of 2,005 distinct receivers had no implementation of the iterator definition. Of 4,195,114 receiver checks, the lookup rejected 3,829,026 (91.27%). Another 4,256 checks involved receivers for which the lookup could give no answer. The full check accepted 8,142 receiver–target combinations per pass. Across the two passes, the audit recomputed all 7,658,052 proposed skips without finding a valid implementation. A receiver can be checked against multiple instantiations and revisited across waves.

| Run | Iterator batch CPU | Discovery CPU | Whole-link process CPU | Whole-link elapsed |
| --- | ---: | ---: | ---: | ---: |
| 1 · baseline | 18.69 s | 60.41 s | 204.88 s | 208.14 s |
| 2 · lookup | 2.31 s | 45.31 s | 210.28 s | 238.54 s |
| 3 · lookup | 2.25 s | 41.69 s | 182.48 s | 194.26 s |
| 4 · baseline | 17.93 s | 57.79 s | 193.39 s | 202.00 s |

Across the two observations per policy, iterator batch CPU fell from 18.31 to 2.28 seconds, including inventory preparation. Mean discovery CPU fell from 59.10 to 43.50 seconds and whole-link process CPU fell from 199.13 to 196.38 seconds. All five links produced the same 119,800,075 bytes of module and report as the previous shipping profile. These are pre-entry measurements on one application. [Raw observations and fingerprints](results.json)

The iterator lookup saved CPU in both orders. The whole-link CPU difference changed sign, and mean elapsed time grew from 205.07 to 216.40 seconds. Keep the lookup experimental. The next comparison should prepare interface-definition membership once per receiver and share it with the other expensive collection contracts.

## Measurement

The control uses the existing experimental invariant-interface filter and runs the original conformance check for every iterator candidate. The lookup prepares one answer per ordered receiver in a specialization wave, extending the inventory when a contract discovers new receiver shapes. It inspects the full transitive interface closure for nominal record receivers. Ordinary interface views match by definition identity. Lowered views match by their recorded source definition identity. A receiver with a matching definition still goes through the full conformance check for the specific type arguments. An unsupported receiver or unavailable closure also goes through that check.

The probe selects the exact iterator definition in the fingerprinted shipping assembly. Both timed paths produce decisions in batches and consume them in the original order. Batch CPU includes preparing the inventory on the lookup path, scanning receivers, running any exact checks, and recording decisions. Discovery CPU spans initialization of the discovery loop through its fixed point in each pass. Whole-process CPU and elapsed time include loading, linking and serializing the output. The link stops before managed entry.

One audit repeats the original check for every proposed skip and counts distinct receivers by full type identity. Four serial timed links use the same release executable, inputs and host roots, first control/lookup and then lookup/control. The timed links omit the audit and distinct-receiver bookkeeping. Each run compares the serialized linked module and report against the audit bytes and checks the established shipping SHA-256. All runs are local.

## Reproduction

Apply [the private probe](measure.patch) to [the candidate-filter revision](https://github.com/marinasundstrom/neoCLR/commit/4b3ee5d48) with `git apply --unidiff-zero` and build `neoclr-codegen` in release mode on macOS. Run [the comparison](compare.py) with the same local shipping inputs as the target-kind profile.

```sh
python3 compare.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/new/results --reference ../conformance-target-kinds/results.json
```
