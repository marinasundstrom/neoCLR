# Filtering dispatch candidates during specialization

The [prepared identity experiment](../prepared-conformance/README.md) avoided repeated checks but still recomputed millions of negative answers. This experiment starts from the direct-check implementation on main. It asks whether an interface definition is even present in the receiver’s transitive interface list before invoking the full conformance operation. It changes shared native linker preparation before managed entry.

Each eligible invariant interface target selects one of 64 bits from its nominal definition name. Each ordinary record receiver gets an eight-byte mask built from the runtime’s transitive interface views, including inherited interfaces and the runtime’s existing generic and Self substitutions. A clear bit rules out the target. A set bit always takes the ordinary check, including when unrelated names collide or when two instantiations share a definition. Class contracts, variant or lowered interface targets, non-nominal types and failed receiver-closure lookups retain direct checks. String dispatch and the final intrinsic projection also retain their existing handling. The masks follow the existing ordered receiver list as new shapes appear within a wave and are dropped at the wave boundary.

## Local shipping comparison

Every HTTP request uses a private listener on `127.0.0.1` and the existing local PostgreSQL database. The shared demo listener is outside the experiment. A single fingerprinted release executable supports three policies. Direct mode bypasses filtering. Filter mode skips the rejected pairs. Audit mode recomputes every proposed rejection with the original conformance routine and fails on the first discrepancy.

The audit checks both specialization passes and serializes the selected module and report. Next, four serial cold launches compare direct and filter modes in opposite orders on lazy and eager JIT. Each serves the English form and verifies a 2.5 kg quote to Sweden for 120.00. Four further processes repeat the complete launches and HTTP checks in reverse order. All outputs are compared byte for byte and checked against the established shipping fingerprint. Specialization timing brackets each full pass with a monotonic wall clock and macOS process CPU clock. There are no timers inside the receiver loop.

The process-wide CPU and elapsed milestones include loading, verification and the rest of the linker. The first-quote milestone includes managed startup, the first page and the quote request. The comparison records two end-to-end observations per policy per JIT. Machine load can affect the measurements.

## Results

Each cell shows elapsed / process CPU seconds. Each mean includes the full local launch and its reverse-order repeat. All eight timed launches verified the page and PostgreSQL quote. Audit timings are excluded. [Raw runs, counters and input fingerprints](results.json)

| JIT | Policy | Specialization | Link complete | Listener ready | First verified quote |
| --- | --- | ---: | ---: | ---: | ---: |
| lazy | direct | 58.63 / 58.50 | 162.13 / 161.73 | 230.17 / 229.60 | 241.99 / 241.39 |
| lazy | filter | 46.75 / 46.65 | 151.76 / 151.39 | 221.57 / 220.99 | 233.63 / 233.03 |
| eager | direct | 57.69 / 57.61 | 160.77 / 160.51 | 330.69 / 329.34 | 330.75 / 329.38 |
| eager | filter | 54.24 / 52.64 | 168.12 / 164.74 | 344.74 / 338.35 | 344.80 / 338.38 |

The first pass proposed 3,525,159 rejections in 14,167,426 eligible and fallback receiver-loop queries (24.88%). The original check handled the remaining 10,604,576 negative and 37,691 positive results. The masks reached 16,040 bytes in one wave. Across all waves this pass prepared 25,273 inventory entries, including 25 that needed unrestricted fallback. Existing runtime metadata caches can have additional allocations; mask capacity measures only the new persistent vector.

The audit independently recomputed 7,050,318 proposed rejections across the two passes. Every result was negative. All nine 119,800,075-byte module/report outputs matched each other and the historical fingerprint. All eight HTTP processes returned the expected local PostgreSQL quote.


The focused release filter and specialization suites passed 37 tests with 1 ignored. They cover inherited generic interfaces, new receivers discovered mid-wave, colliding name bits, variant targets and incomplete metadata.

## Integration decision

Mean specialization CPU changed from 58.50 to 46.65 seconds on lazy JIT and from 57.61 to 52.64 seconds on eager JIT. The full local startup comparisons went from 241.99 to 233.63 seconds through the first verified quote on lazy and from 330.75 to 344.80 seconds on eager. Keep the filter on the experiment branch. Lazy saved specialization CPU in both pairs. Eager saved 9.55 seconds in the first pair and 0.40 seconds in the repeat; the first-quote difference also changed sign. Two end-to-end trials per configuration give insufficient evidence of a shared startup benefit. Before widening the filter, measure which contract kinds account for the remaining exact checks and how much CPU they consume. Current main and bootstrap retain direct checking.

## Reproduction

Apply [the measurement patch](measure.patch) to [the candidate](https://github.com/marinasundstrom/neoCLR/commit/4b3ee5d48) in a private checkout with `git apply --unidiff-zero` and build `neoclr-codegen` in release mode on macOS. Run [the local harness](compare.py) with the SDK’s shipping codegen arguments in a shell-quoted argument file. Supply the demo environment as described for [shipping startup](../startup-memory/README.md).

```sh
python3 compare.py --binary /path/to/private/neoclr-codegen \
  --arguments /path/to/shipping-arguments --cwd /path/to/shipping \
  --out /path/to/empty/results --port 55601
```
