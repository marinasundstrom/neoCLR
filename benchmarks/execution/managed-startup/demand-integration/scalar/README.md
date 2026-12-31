# Direct scalar execution on Shipping

The experimental demand-driven tier can compile a short CLI I4 expression as one Cranelift block. The experiment asks whether eliminating instruction callbacks makes first-use framework publication worthwhile on the Shipping home page and PostgreSQL quote. All three policies use the same release executable, frozen managed inputs, assets and response oracles. The source policy still executes the published application entry.

## Execution boundary

Publication inspects only the closed body already admitted for execution. A sequence can read a local, argument, literal or existing stack operand, project a scalar field of a plain value record, combine two I4 values using wrapping arithmetic, bitwise operations or a signed or unsigned comparison, and finish with a conditional branch. The native function receives copied scalars. Intermediate values stay in Cranelift SSA and the branch returns the next managed PC. A fall-through expression commits one scalar result to the traced stack.

Field projection borrows the record under the normal slot guard and runs the existing access check. This first slice admits records whose fields are all Int32 or Boolean. The managed heap layout stays private. Object references, byrefs, field and local stores, array accesses, checked arithmetic, allocations and calls retain their original instruction services. The same published frame can resume a scalar block at the next eligible PC.

The VM checks temporary stack depth including intermediate pushes, reserves the remaining instruction fuel atomically and respects the scheduler quantum. Debugging, cancellation and controlled workers take individual steps. A failed operand, field or resource guard leaves the operands and remaining fuel available for ordinary checked execution at the original PC. Every interior PC retains its ordinary continuation for control flow entering the middle of a sequence. The native function holds no managed pointer across a service, suspension or collection. Managed mutations use the existing barriers. The owning thread finalizes the code and descriptors before publishing the entry in its load-local arena.

## Measurements

Two fresh launches per policy ran serially in reverse order on the second round. The first Shipping log announces its listener. Home and quote columns under “warm” are per-launch medians of the alternating request sequence. Peak RSS is for the entire process.

| Framework policy | First log / listener | First page | First database quote | Warm home | Warm quote | Alternating requests/s | Peak RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Source host | 5.16–5.18 s | 5.43 s | 6.07 s | 238–240 ms | 622–625 ms | 2.31 | 696–700 MiB |
| First-use continuations | 5.86–5.88 s | 6.48–6.50 s | 7.49–7.50 s | 257–263 ms | 683–694 ms | 2.09–2.12 | 765–768 MiB |
| First-use with direct blocks | 5.85–5.89 s | 6.47–6.53 s | 7.48–7.55 s | 253–254 ms | 663–669 ms | 2.17–2.18 | 766–770 MiB |

Through the first quote, both first-use policies published the same 2,421 framework bodies. Cumulative elapsed time inside framework verification, operand binding, Cranelift emission and publication rose from 1.125–1.126 s to 1.198–1.200 s. This measures the cost paid by the application for publication. Backend-only CPU was outside that timer. The source policy published 67 application bodies by the same milestone.

A separate, fingerprinted binary timed backend definition through finalization on all three policies. Through first quote, cumulative wall time was 30 ms for source, 1237 ms for continuations and 848 ms for direct blocks. This includes application compilation and scalar-block IR construction when enabled. Each policy had one instrumented launch with allocator counters enabled. Compare these three measurements within this probe only.

## Work removed from a warm request

Each row below covers eight homogeneous requests in a separate diagnostic process. CPU is exclusive managed-frame thread CPU under the profiler. Native callbacks count calls from published code into an instruction service. Source-host instructions execute within the VM and do not increment this counter.

| Route and measure | Source | Continuations | Direct blocks |
| --- | ---: | ---: | ---: |
| Home, native instruction callbacks | 6,240 | 1,462,312 | 1,181,118 |
| Home, response encoder CPU, 8 calls | 251 ms | 264 ms | 250 ms |
| Quote, native instruction callbacks | 13,432 | 4,628,170 | 3,657,764 |
| Quote, ArrayList.Add CPU, 12,384 calls | 540 ms | 589 ms | 562 ms |

The direct tier executed 272,329 managed instructions in 87,780 blocks on the home batch and 907,136 instructions in 273,286 blocks on the quote batch. One conditional branch in the old continuation can invoke two services. This explains why the change in callbacks can exceed the number of instructions run directly. One profile per policy and route establishes the counts more precisely than the small differences in CPU.

## Allocation attribution

Six warm quotes per policy ran with allocator counters enabled and the method profiler disabled. These are requested bytes in the runtime executable, including reallocations. Nested allocation scopes charge the innermost active operation; the unclassified row includes the rest of the runtime and measurement overhead. PostgreSQL and allocations in separately loaded libraries are outside the probe.

| Per quote | Source | Continuations | Direct blocks |
| --- | ---: | ---: | ---: |
| Rust allocation calls | 4,969,176 | 5,063,201 | 5,060,882 |
| Total requested | 890.67 MB | 928.88 MB | 928.34 MB |
| Owned method resolution | 227.43 MB | 227.11 MB | 227.03 MB |
| Serializing method identity and ABI | 106.08 MB | 145.61 MB | 145.57 MB |
| Scalar guards and stack commit | 0 | 0 | 0.053 MB |
| Other | 557.15 MB | 556.17 MB | 555.69 MB |

The direct boundary itself requested about 53 KB in 530 calls per quote. Its pure native scalar routine has no calls or heap access. Slot/field inspection, optional access checking and stack commit share the measured Rust scope. Total requests differed by only 0.54 MB per quote between the two native policies (0.06%) in this batch. The callback reduction survives on real traffic; bulk allocation savings have yet to materialize. Publishing framework code through this ABI still incurs about 39.5 MB more identity serialization per quote than source execution. A bounded next experiment is to carry the already-admitted identity/ABI through a direct call and measure how often it can safely replace reserialization. Reflection-generated adapter identity remains call-local.

Framework promotion and direct lowering both remain opt-in. The source policy still wins on listener time, first quote, warm throughput and peak memory.

## Reproduction

Build the release code generator with the experimental-framework-facts feature. Use the existing [loopback driver and frozen inputs](../README.md). Select the source default, first-use publication with `--promote 1 --nonleaf`, or first-use with `--promote 1 --nonleaf --direct-scalar`. Only the last policy enables scalar blocks. The runner verifies the response bytes for every home page and SEK 120.00 quote, including the final four overlapping clients.

Run the timing series in source, continuation, direct, direct, continuation, source order with `--requests 12 --warm-route quote --batch-size 6`. Run each homogeneous route separately with `--requests 4 --batch-size 8 --counters --method-profile`. The allocator-only quote probe uses six requests and omits method profiling. Name each private output directory `neo-warm-scalar-POLICY-TRIAL` and run `python3 scalar/summarize.py RUN_PARENT` with the benchmark Python dependencies. The [machine-readable results](results.json) include fingerprints and all individual timing runs.

## Correctness gates

All six edited valid HTTP applications matched the reference verification reports, constructor obligations and application publication order. All six malformed inputs retained their first diagnostic. The HTTP fixture exercised overlapping cold requests, checked publication uniqueness and excluded bodyless reflection adapters. Every Shipping process verified the response hashes on sequential and concurrent requests.

Three scalar tests exercised signed wrapping, unsigned comparisons and both branch outcomes, checked service boundaries, a scalar field of a stored record, and exact fault equivalence when fuel or intermediate stack capacity runs out. The focused suites also passed three shared-budget tests, eleven constructor tests, four LazyJIT publication tests, four declaring-identity tests, the method identity/ABI test and the diagnostic-precedence test. Cross-thread publication into one shared code arena remains outside the existing execution model.
