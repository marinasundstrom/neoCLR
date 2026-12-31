# Reusing an admitted identity on warm Shipping requests

The control serializes the producer identity, owner, closed method arguments, return and parameter types, instance/receiver mode, readonly and out flags, conditional outputs and no-result convention. The audit measures that exact operation. It records full byte equality, the requesting operation, closed generic participation, allocator calls and requested bytes, and per-thread serialization CPU. A site means an original caller member plus IL offset and closed callee identity. Caller instantiations using that same authored site are grouped together. Top-level frames can lack a caller.

The audit resets on every allocator snapshot. Equivalent bytes in different rows have independently counted requests. Diagnostic row construction, set insertion and site bookkeeping are outside the serialization timer and byte scope. Wall latency comes from separate fresh processes with these probes disabled.

## What the actual callers need

| Caller | Required information and lifetime |
| --- | --- |
| First binding / publication | Retain exact identity and effective ABI across future calls. Own a structural key when inserting a genuinely new descriptor or publication. |
| Frame admission | Retrieve the result of admitting this immutable resolved function. Lookup of an already admitted frame needs only a handle. The promotion countdown still needs to see each eligible call. |
| Bound call check | Compare the expected descriptor to the independently resolved target. Check structurally on the first encounter or replacement. The exact same immutable target can reuse a successful check. |
| Materialization and dispatch accounting | Track distinct identities and contract/implementation pairs for measurements. These sets supply reports. Executable publication decisions use the separate body table. |
| Reflection adapter | Record its materialization for diagnosis. The adapter frame carries its own synthesized IL and stays local to the invocation regardless of matching declaration or signature. |
| Method CPU profiling | Group attribution by canonical closed identity when profiling is enabled. Disabled during timing and the identity-only audit. |

For six source-host quotes, frame admission requested 188,229 serializations of 1,547 closed identities. Of those requests, 90,018 had method or owner generic arguments. The audit identified 3,341 distinct authored-site/closed-target combinations in 188,097 located requests. The materialization bookkeeping within admission repeated all 188,229 serializations. Together these two operations requested 83.55 MB per quote. The resolver's separate materialization observer accounted for another 18.45 MB. Twelve reflection-adapter observations described two distinct identities.

Across six direct-scalar quotes, bound-call checking requested 183,627 serializations of 1,443 identities. Existing continuations requested 183,621 checks. This is roughly 40 MB per quote spent re-establishing the identity of independently resolved targets. The small differences in total counts include scheduler work in the measurement window.

Across all audited operations, mixed execution went from 76,723 serializations to 23,228 per quote (69.7% fewer). Scalar execution went from 107,032 to 26,104 (75.6% fewer). In the instrumented run, serialization thread CPU fell from 52.50 to 18.39 ms per mixed quote and from 72.61 to 20.64 ms per scalar quote. Those timers cover key construction only. Whole-request CPU is measured separately below.

## Experimental handle

The opt-in policy stores a weak reference to the immutable resolved function beside its admission result in a load-local, 1,024-slot table. A collision, a new object for an equivalent closed method, or an unpublished promotion countdown takes the original lookup path. Only an exact allocation match reuses the result. A weak reference pins the allocation identity against address reuse and allows the function's contents to drop. The table lives in the execution's publication arena state.

A bound direct call similarly remembers one successfully checked target weakly. Access, receiver, argument, constructor and other VM checks still run. A mismatch goes through the authoritative ABI check before updating the handle. Separate admission and check handles avoid sharing a structural-signature cache between loads. Frame admission can also pass its existing serialized key to the materialization observer on a miss.

## Controlled comparison

The uninstrumented comparison uses the same executable for each half of a pair. The two later rounds reverse order within each policy. Allocator scopes and exact identity auditing have their own process runs. Execution times on the shared machine include scheduling variation. One early direct-reuse process passed its sequential requests and failed the response status/content-type check during the four-client batch. The original handler did not preserve the status or body for that attempt. It is excluded from successful timing summaries. Subsequent rejection diagnostics include the status, content type and response excerpt.

| Policy | First log, s | First verified quote, s | Warm quote median, ms | CPU per homogeneous quote, ms | Alternating responses/s | Requested MB/quote | Allocations/quote |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Mixed control | 5.81–6.26 | 6.74–7.49 | 717–748 | 670–737 | 1.86–2.02 | 887.91 | 4,955,496 |
| Mixed reuse | 6.28–6.30 | 7.30–7.31 | 768–785 | 723–730 | 1.83–1.85 | 816.92 | 4,773,404 |
| Direct scalar control | 7.34–7.38 | 9.29–9.33 | 746–829 | 722–762 | 1.76–1.87 | 927.29 | 5,055,470 |
| Direct scalar reuse | 6.41–7.24 | 8.39–9.69 | 753–893 | 733–802 | 1.51–1.68 | 824.17 | 4,786,280 |

The duplicate admission key and the weak handle together save 71.0 MB per mixed quote and 103.1 MB per scalar quote (decimal MB, including reallocations). CPU per quote improved for each policy in the first ordering and worsened in the reverse ordering. Leave the handle experimental. Owned resolution still requests about 227 MB per quote and the previously unclassified scope about 555 MB. The follow-up allocation profile groups map-time function clones under owned resolution. It subdivides the earlier unclassified scope into frame construction, binding validation on a target-cache miss, value-type projection outside those scopes, and a remainder. Only the innermost matching scope is charged.

The [raw summary](results.json) includes earlier runs under build contention, separate allocation-only runs, and the exact per-operation audit. The table uses the `repeat` and `clean` runs for elapsed/CPU and `alloc` for traffic. The focused valid and malformed HTTP fixtures, cold publication checks and expected ordered diagnostics passed under mixed, direct scalar and sixteenth-call promotion. The bound-call regression exercises two declarations with the same signature, a changed conditional-output convention, repeat admission and release of the original target.

## Remaining allocations

| Exclusive allocation scope | Mixed MB/quote | Direct scalar MB/quote |
| --- | ---: | ---: |
| Additional unclassified | 439.11 | 438.93 |
| Identity and ABI | 34.83 | 41.02 |
| Scalar lowering | 0.00 | 0.05 |
| Other owned resolution | 86.59 | 86.59 |
| Mapping clone within owned resolution | 140.25 | 140.25 |
| Frame creation | 15.28 | 15.28 |
| Resolved-call validation and retention | 47.02 | 47.00 |
| Value type projection outside those scopes | 53.81 | 53.82 |

## Reproduction

Build the release code generator with `experimental-framework-facts`. Run the [Shipping driver](../shipping.py) on the frozen inputs with `--reuse-identity` for the candidate and without it for the control. Add `--promote 1 --nonleaf --direct-scalar` to both halves of the native comparison. For audit runs use `--identity-audit --counters`; allocation-only runs use `--counters`. Each homogeneous batch used six requests after the first page, first quote, repeats and six alternating requests. Every completed run verifies response bytes again with four overlapping clients. The [summary script](summarize.py) checks asset and assembly fingerprints before aggregating runs.
