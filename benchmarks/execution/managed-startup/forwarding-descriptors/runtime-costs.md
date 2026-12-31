# Where the conditional HTTP application spends startup time

A fresh process announces startup and listener readiness, serves each branch twice, and then serves 40 warm loopback requests. Every response is checked for its status and full text. The application and SDK are identical across the observations.

## Measured costs

Before managed handoff the timing run used **166.65 s of process CPU in 172.22 s elapsed**. The allocation run requested **739.29 GiB** over **932,159,433 Rust allocations** in that part of startup. High-water RSS at handoff was 2.79 GiB in the timing run. Cumulative requested bytes count temporary storage each time it is allocated.

| Pre-entry phase | Process CPU (s) | Elapsed (s) | Rust allocation calls | Requested GiB |
| --- | ---: | ---: | ---: | ---: |
| Build closed assignability matrix | 42.92 | 46.89 | 117,983,955 | 16.569 |
| Specialize generic graph | 38.42 | 38.47 | 349,386,265 | 45.657 |
| Validate linked execution projection | 36.94 | 36.97 | 315,537,241 | 642.847 |
| Select dispatch targets to fixed point | 27.11 | 27.14 | 22,889,509 | 3.295 |
| Materialize selected functions | 3.45 | 3.77 | 3,696,110 | 1.003 |
| Prepare reflection helpers | 3.21 | 3.81 | 6,538,164 | 1.726 |
| Establish reflection roots | 2.90 | 2.90 | 7,199,941 | 1.507 |
| Prepare projection for verification | 1.53 | 1.54 | 26,077,602 | 5.710 |
| All remaining pre-entry phases | 10.18 | 10.73 | 82,850,646 | 20.971 |
| Total | 166.65 | 172.22 | 932,159,433 | 739.286 |

The assignability query builder examined a 3,040-type population (9,241,600 ordered pairs) and stored 9,104 positive off-diagonal relationships. The four largest CPU phases accounted for 87.2% of pre-entry CPU. The GC root-map phase took 1.03 CPU seconds. [Complete boundaries and fingerprints](runtime-profile-results.json)

Through the first verified response the worker published 1,999 native managed bodies. It used 11.48 thread CPU seconds to lower IL and 5.06 to define native code. Import checks used 0.21 seconds, and frame checks and finalization used 0.014. These bodies occupied 12.20 MiB of emitted machine code. The run reached its first log in 172.69 s, the listener in 182.46 s, and the first correct response in 189.87 s. Instrumented timings are diagnostic. [Matched execution without the phase probes](admission.md#local-http-results)

The scheduling run observed 1,999 resolver returns by the first correct response and 16.90 s of cumulative application-thread waits for them. That interval contains the worker’s compilation and publication time. Across all verified responses, 78 completed socket polls took 48.1 ms, including time waiting for the client.

The 40 warm requests added 0 compiled bodies and 132 collections in that scheduling run. Client latency was 3.77 ms median and 3.92 ms p95. For dedicated collection timing see the [collector observation](admission.md#time-in-the-managed-collector).

These costs share an architectural dependency on the selected execution module. The [entry audit](entry-obligations.md) examines which consumers can use stable descriptors and which still require type relationships or validated executable bodies. The independently audited relationship catalogue supplies a possible query path for reflection. [Prior catalogue audit](../../../../docs/validation/shipping-warm-requests-20261229/relationship-catalogue/README.md)

## Measurement boundaries

| Question | Measurement |
| --- | --- |
| What blocks managed entry? | A single sequence of named phase boundaries, beginning at the CLI and ending at managed handoff. Adjacent timestamps give exclusive elapsed and process CPU time. Repeated phase names accumulate across linker passes. |
| Which work creates allocation pressure? | A separate run counts Rust allocator calls and cumulative requested bytes, including reallocations. Process peak RSS at each phase and sampled resident bytes at application milestones describe resident memory. These quantities have different lifetimes and units. |
| What happens on a cold call? | The serial compiler worker records thread CPU for lowering, import validation, Cranelift definition, and frame checks and finalization. Each publication records native code size, excludes trampolines, and carries the callable slot ID. Import sweeps record both declarations visited and imports checked. |
| Is the mutator waiting? | An additional timing run records the elapsed interval from each resolver request to its reply and the durations and outcomes of completed socket readiness polls. Resolver intervals include compiler work. Poll time can include an idle server awaiting the diagnostic client. |
| What does managed collection cost? | A timed paced host records elapsed and thread CPU inside each collection, bytes reclaimed and failures. The compiler’s root-map construction has its own pre-entry phase. |
| What does the user experience? | The local client timestamps the first application log, route registration, actual listener, four verified cold/repeated responses and 40 warm requests. The warm batch records median, p95 and maximum request latency. |

Process CPU covers all threads. Worker CPU, collector CPU and synchronous resolver waits overlap the associated process intervals. Summing them would count the same work twice. Process CPU outside the measured worker and collector includes runtime services, managed execution, allocation overhead, diagnostic logging and synchronization. It cannot all be attributed to application code. The collector probe excludes mutator barriers and root publication. Socket polls cover the POSIX readiness path; busy execution, timers and other waits can also contribute.

## Reproducing the observations

1. Build from a disposable checkout of admission revision `da739e7ab` on macOS ARM64. Run the measurement driver from the profiling revision. Apply [the phase probes](phase-profile.patch) and build the release code generator. The probes extend the [production Shipping instrumentation](../../../../docs/validation/shipping-warm-requests-20261229/optimized-shipping-startup/method.md) to cover the admission path. Use the same native host recipe with [collector timing](gc-timing.patch).
2. Follow the [fixture build](README.md#reproduction). Run the loopback driver twice using `--policy demand --gc-sample`, once with `--runtime-profile time --log DIR/phase-time.log` and once with `--runtime-profile traffic --log DIR/phase-traffic.log`. Redirect the JSON output beside each log using the same basename. The allocation run also needs a fresh writable counters file. Keep both runs serial.
3. For the scheduling observation, layer [the wait probes](wait-profile.patch) onto the phase build and timed host. Run with `--runtime-profile time --gc-sample --policy demand` and use the basename `phase-waits`. The uninstrumented experimental runtime remains available for [acceptance and wall-time comparison](admission.md#local-http-results).
4. Run `python3 profile_report.py DIR` to reconcile inputs, phase coverage, allocation mode and per-method publication counts. The report retains individual phase boundaries, cumulative milestone data and the twelve most expensive native publications by worker CPU. Callable slot IDs belong to the selected image in that run.
