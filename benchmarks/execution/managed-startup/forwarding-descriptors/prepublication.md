# What happens before the async HTTP entry publishes?

The architectural milestone is commit `b11d92f7c`. The real application can log, register routes and serve both request branches without a closed execution image. The **next startup target is less than 1.00 second from fresh process launch to the application’s own first log** on this frozen local workload. Track listener readiness and the first complete, correct HTTP response separately. Record warm throughput only after both routes through the handler have executed. [Milestone implementation and qualification](executing-entry.md)

## Where the time goes

| Prepublication interval | Median elapsed (ms) | Median process CPU (ms) |
| --- | ---: | ---: |
| CLI and option processing | 0.08 | 0.08 |
| Read application and dependency image buffers | 6.40 | 6.39 |
| Decode application and dependencies | 177.46 | 177.45 |
| Select Object root, read/decode System seed, construct load context | 1.39 | 1.39 |
| Input bounds, source identity and manifests | 1.35 | 1.35 |
| Join inputs and resolve primitive references | 33.34 | 33.34 |
| Normalize scopes and bind local internal calls | 92.26 | 92.26 |
| Structural, metadata and access validation | 1,391.65 | 1,391.42 |
| Bind member references | 124.86 | 124.85 |
| Normalize and validate per-source reference uses | 813.94 | 813.88 |
| Release loader temporaries | 13.02 | 13.01 |
| Whole-load-set typed verification, including constructor analysis | 845.86 | 845.67 |
| Initialize JIT host, then set up first VM frame | 4.43 | 4.43 |
| Verify and admit entry and its bound calls | 0.12 | 0.12 |
| Lower, compile and finalize entry continuation | 0.29 | 0.29 |
| Total inside process | 3,516.71 | 3,513.45 |

External launch-to-observed-publication remainder by run was 429.9 ms, 6.1 ms, 6.2 ms. Group and total medians are calculated independently.

Three fresh macOS ARM64 release processes ran serially. The diagnostic patch records adjacent boundaries with a monotonic wall clock and process CPU (all threads), buffers them, and prints the intervals only after the first native continuation finalizes. Each interval is counted once. The native compilation interval includes building IR, defining the function and finalizing it. The observer separately timestamps process launch and the publication record. Process launch, dynamic loading before the first internal marker, printing and observer scheduling belong in the external remainder. The raw data keeps that remainder, including the slow first launch. Host setup includes two small intervals on opposite sides of verification. [Phase probes](prepublication.patch) · [Measurements and fingerprints](prepublication-results.json)

## Which work belongs before application effects?

| Operation | Required evidence | What could change |
| --- | --- | --- |
| Read and decode original modules | The input bytes must be well formed and within bounds. The root, declarations and signatures must correspond to this exact load set. | Validated immutable decoded framework metadata could be shared. A previous receipt skipped only the structural CBOR walk and spent more CPU computing its key than it saved on empty entry. [Receipt experiment](../framework-receipt/README.md) |
| Join, normalize and bind original scopes | Revisions, exact producer rows, object-root identity, unique members and access rights must agree. Missing or ambiguous references in unused code still fail before Main. | A previously bound framework edge is reusable only when its resolution inputs and possible competitors are unchanged. Recheck application imports, framework imports affected by application declarations and cross-module visibility at load. |
| Validate structure and reference uses | The loader checks layouts, inheritance, compositions, generic constraints, method operands and source-specific reference permissions in their existing error order. | Persist evidence for facts fixed by immutable dependencies. Keep a separate list of obligations on the current load set. Investigate redundant normalization of each source inside the reference-use loop. The measured interval includes normalization, checking and cleanup, so it is only an upper bound on the cost removable there. |
| Verify typed IL | Invalid bodies, including unused ones, must still be rejected before the first application effect. Constructor initialization can require an extra proof if the application constructs a framework value type. | A validated proof of body flow may be reusable given the same resolved operand contracts, layout, access context and verifier version. Any new construction obligation must be discharged before execution. Preserve first-error precedence across reused and fresh evidence. |
| Initialize host, admit and compile entry | The selected host must provide the frame, scheduler, ABI and root slots needed for this call. The entry and its directly bound operands need exact identities before native code runs. | The prototype already defers subsequent publication to actual demand. The measured entry compilation budget offers little leverage on the first-log target. |

Only 50 of the 9,282 loaded method rows and 770 of the 281,102 original instructions belong to the application. This counts input volume. It does not assign that fraction of verification CPU to the application. Three expensive validation intervals together occupy roughly three seconds. Getting below one second will require avoiding most of that repeated work on a valid proof hit, or finding comparably large reductions in the validators. The arithmetic does not establish that enough of the work is reusable.

**Recommended next startup experiment.** In a diagnostic loader, label the operands used by structural and typed checks as framework-local or dependent on the current application. Start with one unchanged dependency. Compare the same app, an application-only body edit and an edit that adds a constructor or competes for a binding. Record proof eligibility, CPU charge and residual load-time obligations before implementing a persistent artifact. A valid hit must give the same ordered diagnostics as a fresh run, including for malformed unused bodies. A changed dependency, Object root, host contract or verifier must invalidate affected evidence. The existing [CoreCLR comparison](../README.md) supplies the broader reference for startup policy.

## Crossing one framework boundary

The separate pilot admits exactly the frozen System.Runtime definition of `String.Concat(string, string)` (row 2931, revision 1.0.0.0). The HTTP handler calls this overload twice per greeting. Its four IL instructions load the two arguments, call the runtime string service and return. This tests a real framework-to-runtime transition without adding a code path to the descriptor machinery. The other overloads remain on source frames. The native wrapper still runs on traced source-host slots. [Isolated selector change](framework-concat.patch)

| Configuration | First log | Routes registered | Listener | First correct response | Warm responses/s (range) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Preserved mixed tier | 3.529 s | 4.416 s | 4.495 s | 4.766 s | 5.15 (5.13–5.16) |
| One extra framework wrapper | 3.540 s | 4.419 s | 4.498 s | 4.767 s | 5.20 (5.17–5.20) |

The wrapper published once. Every application publication occurred in the same order as the control. After both branches the pilot had 23 compiled methods versus 22, with the same 2,078 materialized identities and 210 observed dispatch relationships. All eight negative launches (four fixtures per diagnostic/pilot binary) matched their control exit status and first diagnostic before publication. The small warm-rate difference across three pairs is insufficient evidence of a throughput gain. This qualifies the transition for this overload and host, not a framework-wide compilation policy.

The client opened a fresh loopback connection for each request and checked status 200 and the complete expected body. Each warm batch alternated 24 Ada/Lin requests with one client after both paths and their first repeats. Startup includes no warm requests. The two configurations used separate executables, identical managed input fingerprints, and alternating serial order AB, BA, AB. Rates include the local client, connection and server costs. The historical closed-image host remains a useful separate reference: the entry audit first logged at 150.27 s and first responded at 166.81 s. Its earlier warm timing profile measured a 3.75 ms median across 40 requests. These historical measurements used a different execution host and instrumentation. [Closed-image entry audit](entry-obligations.md) · [Warm timing profile](runtime-profile-results.json)

## Reproduction

Build the release code generator on the milestone branch for the control. Apply each linked patch separately to that same revision and save each resulting executable under its own name. The diagnostic patch uses the macOS process CPU clock. Use the same frozen application and SDK as the [entry experiment](executing-entry.md). Run the diagnostic three times with the ordinary measurement command. For independent throughput trials add `--warm-requests 24` to the control and framework-pilot commands. Run the four negative fixtures using `--invalid` on each patched binary. References in the raw results identify the managed inputs, supplied host file and actual code-generator executable separately.
