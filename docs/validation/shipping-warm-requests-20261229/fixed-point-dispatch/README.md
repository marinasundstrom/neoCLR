# What fixed-point dispatch does on the shipping link

The [linker phase profile](../linker-phase-profile/README.md) found that dispatch time varied considerably even when the number of returned targets stayed constant. This diagnostic follows both dispatch selection passes through receiver discovery, type and method resolution, conformance and target lookup.

On this local shipping link, 91.9% of nominal receiver–contract encounters revisited a pair within the same pass. Of 98,680 returned target rows, 5,846 added a new method to the worklist, 1,938 referred to a method already pending, and 90,896 referred to an already reached method. Each pass returned 49,340 target rows from 4,023 distinct successful receiver–contract pairs. A repeated contract query can still discover a target as the receiver inventory grows.

Across the four direct controls, the candidate loop averaged 44.65 CPU seconds, implementation lookup 23.93 s, named type-row resolution 10.78 s, and semantic conformance 7.07 s. The candidate loop includes receiver membership tests, relationship-cache probes and the diagnostic pair census. The allocation columns below distinguish the CPU cost from the volume of temporary data created.

The next experiment worth running is to reuse a successful or missing implementation lookup for the same immutable receiver and contract method within a selection pass. That lookup has a measurable cost and its key can be tested independently of receiver discovery. Keep visiting newly eligible receivers in the existing order and compare target rows, verification errors and the linked bytes. Separately timing the candidate census with a coarser clock would establish how much of the measured scan cost is available in production. This profile changes no dispatch policy.

Each link made exactly 29,969,332 fixed-point allocations and requested 4,919,037,805 bytes across the two passes. Conformance requested 1,461 MiB and implementation lookup requested 1,012 MiB. Signature preparation alone requested another 728 MiB. These totals count memory each time the allocator is asked for it.

## Timing and variability

| Run | Policy | Fixed-point CPU / elapsed s | Allocation calls | Requested GiB | Unassigned CPU s | Whole link CPU / elapsed s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | direct | 123.33 / 237.65 | 29,969,332 | 4.581 | 0.01 | 341.88 / 593.33 |
| 2 | direct | 92.87 / 121.56 | 29,969,332 | 4.581 | 0.01 | 297.13 / 412.48 |
| 3 | shared | 116.25 / 176.39 | 29,969,332 | 4.581 | 0.01 | 287.78 / 467.84 |
| 4 | direct | 113.51 / 163.33 | 29,969,332 | 4.581 | 0.01 | 334.19 / 479.22 |
| 5 | shared | 101.24 / 130.18 | 29,969,332 | 4.581 | 0.01 | 258.84 / 330.30 |
| 6 | direct | 97.19 / 114.88 | 29,969,332 | 4.581 | 0.01 | 293.40 / 355.23 |

Direct fixed-point CPU ranged from 92.87 to 123.33 seconds over four serial controls. The adjacent direct runs differed by 30.46 seconds. The empty enter/leave calibration measured 647–826 ns of process CPU per scope. The probe entered 9,008,974 scopes across both passes in the first control. At this frequency, even empty scopes would account for roughly 6–7 seconds of CPU. The timings include probe overhead. Both shared runs fell inside the direct fixed-point CPU range.

## Dispatch outcomes

| Work counter | Pass 1 | Pass 2 |
| --- | ---: | ---: |
| First queries · successful / eligible empty / ineligible | 417 / 203 / 10,774 | 417 / 203 / 10,777 |
| Repeat queries · successful / eligible empty / ineligible | 7,714 / 75 / 115,659 | 7,714 / 75 / 115,698 |
| Receiver–method encounters · distinct / repeated | 1,241,401 / 14,099,649 | 1,241,401 / 14,099,649 |
| Distinct receiver–method pairs · yielded a target / never yielded one | 4,023 / 1,237,378 | 4,023 / 1,237,378 |
| Exact relationship checks · negative / positive | 865,080 / 2,219 | 865,080 / 2,219 |
| Relationship cache hits · negative / positive | 14,369,549 / 38,142 | 14,369,549 / 38,142 |
| Implementation searches · returned / no override | 49,340 / 30,820 | 49,340 / 30,820 |
| Returned targets · new / already queued / already reached | 2,923 / 969 / 45,448 | 2,923 / 969 / 45,448 |
| Distinct returned method rows | 3,012 | 3,012 |
| Census receiver bitset bytes | 307,520 | 307,520 |

Both passes together returned 98,680 target rows. Per-pass uniqueness is meaningful within each expanded module; the two passes can rediscover the same logical target. All six links matched the established module/report fingerprint byte for byte (119,800,075 bytes each). Operation counts and scope-entry counts matched across configurations. [Per-run measurements and input fingerprints](results.json)

Process-wide live malloc-zone storage at the two fixed-point exits ranged from 1,336 to 1,939 MiB across the runs. Those are boundary observations, not peak process RSS. Each pass also reports its exact diagnostic bitset payload.

## Subphase costs

Times are means for each policy, summed across both passes. Allocation columns give the first direct link; individual runs include per-subphase traffic and frees. The last column is sampled live memory at scope boundaries on the linker thread, including pre-existing allocations, **not** memory owned by that subphase. The outer phase includes publishing and dropping the diagnostic census. Its time outside the subphase timer is included in the unassigned column above.

| Exclusive subphase | Direct CPU / elapsed s | Shared CPU / elapsed s | Allocations (first direct) | Requested MiB (first direct) | Max observed live MiB, direct / shared |
| --- | ---: | ---: | ---: | ---: | ---: |
| nominal search | 44.65 / 64.73 | 45.94 / 63.28 | 2,035,806 | 365.71 | 1,762.3 / 1,762.3 |
| implementation | 23.93 / 35.95 | 24.12 / 34.00 | 5,912,309 | 1,012.40 | 1,762.3 / 1,762.3 |
| named resolution | 10.78 / 15.75 | 10.81 / 15.06 | 1,778,330 | 54.27 | 1,782.1 / 1,782.1 |
| initializers | 8.59 / 13.12 | 8.14 / 11.40 | 94,342 | 13.19 | 1,762.2 / 1,762.2 |
| conformance | 7.07 / 10.43 | 7.44 / 10.67 | 13,545,498 | 1,460.57 | 1,762.3 / 1,762.3 |
| call resolution | 2.62 / 3.88 | 2.77 / 4.11 | 0 | 0.00 | 1,762.1 / 1,762.1 |
| seed types | 1.91 / 4.07 | 2.06 / 3.65 | 1,697,808 | 644.85 | 1,782.1 / 1,782.1 |
| walk types | 1.68 / 2.52 | 1.68 / 2.41 | 305,072 | 36.72 | 1,782.1 / 1,782.1 |
| inventory | 1.31 / 2.19 | 1.38 / 2.16 | 136,646 | 24.72 | 1,762.3 / 1,762.3 |
| relation metadata | 1.03 / 1.46 | 1.12 / 1.55 | 0 | 0.00 | 1,762.3 / 1,762.3 |
| owner temporary | 1.00 / 1.46 | 1.06 / 1.54 | 1,894,918 | 264.68 | 1,762.3 / 1,762.3 |
| signature temporary | 0.75 / 1.46 | 0.76 / 1.21 | 1,688,110 | 727.98 | 1,762.9 / 1,762.9 |
| reach | 0.36 / 0.85 | 0.36 / 0.67 | 89,481 | 3.17 | 1,762.1 / 1,762.1 |
| loop | 0.35 / 0.49 | 0.38 / 0.50 | 0 | 0.00 | 1,782.1 / 1,782.1 |
| primitive targets | 0.25 / 0.35 | 0.27 / 0.39 | 269,778 | 3.35 | 1,762.3 / 1,762.3 |
| accounting | 0.23 / 0.35 | 0.25 / 0.33 | 72 | 1.23 | 1,762.3 / 1,762.3 |
| relation temporary | 0.19 / 0.26 | 0.21 / 0.31 | 520,482 | 78.26 | 1,762.3 / 1,762.3 |

## Measurement boundaries

The linker starts a fresh census and timer for each fixed point. Each query is keyed by the exact contract function row in that immutable expanded module. A repeat can see additional receivers discovered since the first query. A receiver–contract pair is a candidate type row and a contract **method** row after receiver inventory filtering and before the conformance test. The relationship cache has a different key: a receiver row and the contract’s closed **owner type**. Distinct identities are counted separately in each pass.

A successful nominal query returns at least one target. The outer loop also queries functions that are ineligible for nominal dispatch and immediately return an empty list. The report distinguishes these from eligible empty searches. An attempted per-receiver implementation lookup has already passed filtering. Object overrides can be absent, while an invalid class or interface immediately fails the link. Scalar, string and char target providers are timed separately and excluded from the nominal target census.

For each returned target the probe observes the original worklist before the original enqueue decision. A new discovery is neither reached nor pending. A revisit is already queued or already reached. It also counts distinct target method rows and successful receiver–contract pairs, regardless of which wave first returned them.

Each transition between nested subphases charges one exclusive bucket, using the macOS process CPU clock and a monotonic elapsed clock. Requested allocation bytes, frees and allocation calls use the linker-thread Rust allocator counters from the preceding profile. Reallocation counts a new request and releases the previous requested size. Every bucket records its maximum observed **whole linker-thread live requested bytes** at sampled boundaries. This is a lower bound on the instantaneous peak and includes live allocations from earlier work. The outer phase records process-wide live and reserved malloc-zone bytes. The exact pair census allocates bitsets on demand; their payload size is reported separately. Census bookkeeping, timer transitions and clock reads add overhead. Empty scopes are calibrated after serialization. The reported timings use the measured values without a modeled overhead subtraction.

Type operand and signature cloning, nominal row resolution, receiver owner construction, and actual conformance have separate buckets. The conformance bucket includes the underlying runtime assignability implementation and the class-ancestry decision; it excludes separately instrumented compiler-side target/ancestor metadata lookups and temporary owner/ancestry construction. Internal allocations made by the runtime to answer assignability remain in that bucket. Signature preparation counts the existing clone-and-substitute routine, including any method body copied by that routine.

The `reach` bucket visits pending method bodies. `call_resolution` resolves their call references. `seed_types` gathers type operands from reachable signatures and bodies; `walk_types` follows their structure; `named_resolution` locates named rows in the input module. `initializers` identifies required type initializers. `inventory` prepares each wave’s receivers and conformance names. `accounting` includes the diagnostic queue-state check and the original enqueue operation. The candidate bitset update runs inside `nominal_search`, so that bucket includes the cost of counting pairs. A high bucket time by itself does not give the speedup available to an uninstrumented linker.

## Output fingerprints

| Serialized artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| Linked module | 64,739,257 | `a220de4853d487e80d8cd58ee8f6a4bb3fb32601129f9e44323f0e257cd7d361` |
| Link report | 55,060,815 | `6b971e5923b037c1cb5ea3ab966dbef858477e0c58dc46a19bf46e76fa54d092` |

The comparison checks the combined serialization against the historical fingerprint and compares each complete output file byte for byte with the first control.

## Reproduction

In a private checkout of [the candidate-filter revision](https://github.com/marinasundstrom/neoCLR/commit/4b3ee5d48), apply [the phase instrumentation](../linker-phase-profile/measure.patch) and then [the dispatch probe](measure.patch), each with `git apply --unidiff-zero`. Build `neoclr-codegen` in release mode on macOS and run [the comparison](compare.py).

```sh
python3 compare.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/new/results --reference ../conformance-target-kinds/results.json
```
