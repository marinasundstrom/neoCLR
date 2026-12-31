# Executing the async HTTP entry before whole-program selection

The forwarding HTTP app ran its actual async entry, registered both routes and answered local requests using a verified source load set. Its generated entry, authored Main, closure constructor, Invoke and Start<Int32> each ran through a Cranelift-compiled continuation. Framework methods continued on the existing source execution host. This experiment separates when execution can start from how much code eventually uses the production native ABI.

## Boundaries

| Boundary | Work performed |
| --- | --- |
| Load | The same inventory checks, original-scope linker, selected Object root and original typed verifier as the closed-image control run before application effects. The thread then enters the verified source snapshot. It never calls closed selection, dispatch fixed point, matrix construction or projected-module code generation. |
| Compile an application frame | Its body has already been resolved with the executing generic context. Recheck closed stack effects. Admit its direct calls, constructions and function bindings through the authoritative resolver. Pin the original producer row when one exists. A descriptor retains the complete bound operand and effective managed ABI, including generic arguments, owner, parameter and result types, receiver mode, readonly and out flags. Synthetic function contracts retain structural identity. |
| Publish and execute | Finalize native code before its continuation becomes available to the frame. Generated code resumes at the current IL offset, passes immutable operands to frame services and handles conditional branches using the actual popped condition. Ordinary direct calls and construction compare the resolved identity and ABI to the descriptor. Bind uses the pinned target and the ordinary checked binding service. The identity test rejects a different definition with an identical signature. |
| Allocate, call or suspend | Existing frame services establish field layout, type initialization, receiver validity and scheduler state at the operation that requires them. Managed references stay in traced VM slots. The native continuation holds an opaque callback context during one instruction. GC, cancellation, instruction budgets and initialization retries remain at their ordinary frame boundaries. Published code and operands share a lifetime on the execution thread. |
| Cross a dynamic boundary | Framework IL, virtual calls and reflection use the source runtime. The experiment neither prepares a native dispatch table nor implements a native reflection projection. Native imports are disabled. The HTTP transport is the local source host. |

The full verified **open** load set remains resident. Source verification can build temporary method copies, and admitting an outgoing reference can transiently substitute a callee body to obtain its signature. An unexecuted branch can therefore incur resolution work. Publication and persistent native code are separate counters. The tier applies to application methods identified by their producer assembly, including its generated async support. No log literal, route name or forwarding-method name selects a lowering.

## Frozen local HTTP results

Three fresh release processes ran serially on macOS ARM64 after the test build completed. The machine was shared. Elapsed time starts immediately before process launch.

| Milestone | Median elapsed | Range | Descriptors | Materialized | Dispatch | Compiled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First log | 3.57 s | 3.56–3.58 s | 52 | 62 | 0 | 10 |
| Route registration complete | 4.43 s | 4.43–4.45 s | 54 | 1,147 | 142 | 14 |
| Listener announced | 4.51 s | 4.51–4.53 s | 54 | 1,308 | 144 | 14 |
| First Ada response | 4.79 s | 4.78–4.80 s | 70 | 2,040 | 209 | 21 |
| First Lin response | 5.01 s | 4.99–5.01 s | 70 | 2,078 | 210 | 22 |
| Repeated Lin response | 5.20 s | 5.19–5.21 s | 70 | 2,078 | 210 | 22 |
| Repeated Ada response | 5.40 s | 5.38–5.40 s | 70 | 2,078 | 210 | 22 |

The bridge first published at 3.55–3.57 s. Its first application log followed 8–9 ms later. The six repeated requests took 193–198 ms each, measured between consecutive verified responses. That remains a substantial cost for a small route.

Each client consumed the complete response and verified status 200 and the exact body. Ada returned `Hello, Ada!`. Lin returned `Hello, other!`. The first Ada response preceded publication of ChooseLast<string>. The first Lin request published that implementation. The repeated Lin and Ada requests published nothing. Forward<int> never acquired native code. These observations concern the HTTP benchmark rather than the larger PostgreSQL Shipping application.

The columns count unique admitted native call operands, body identities materialized, managed contract-to-implementation edges observed when a virtual call installed a frame, and published application continuations. Materializations include successful source resolver results with IL and frame bodies, including temporary verifier resolutions after preflight. They exclude preflight, unselected overload candidates and repeated clones of the same identity. Intrinsic virtual calls completed without a managed frame do not contribute a dispatch edge. The data also records distinct entered body identities separately. Counts describe the execution thread of this sample.

The [previous entry audit](entry-obligations.md) used the same application and framework fingerprints. Its closed-image lazy backend logged at 150.27 s, announced the listener at 159.59 s and served Ada at 166.81 s. That was a separate run with a different execution host. The mixed-tier experiment changes framework execution and the managed ABI as well as linker policy. The comparison establishes feasibility of starting from source declarations. It cannot attribute the elapsed difference to a production JIT change.

## Qualification and next boundary

The four malformed application fixtures each exited with status 1 before native publication or application output. Their sole diagnostics matched the closed-image control byte for byte, including first-error precedence for the image with two defects. The controls cover an untaken target, an unused substitution, a transitive invalid body and competing errors. The experiment does not establish parity for arbitrary AOT-only lowering, native import binding or reflection-root manifest failures. Production adoption would require an explicit load-time contract for those cases.

The first publication timestamp includes source loading and verification, native tier setup, entering the host and compiling the bridge. It is an upper bound on the time spent in the loader alone. The following interval to the first real log shows how little execution the application itself needs to become observable. For the sub-second log goal, split the measured prepublication interval into decoding, original-scope binding, typed verification and host setup. For native execution, the next useful comparison is to carry one common framework operation across this same descriptor boundary into the production native ABI, retaining a traced frame at the transition. A longer warm request batch would then determine whether that change recovers throughput. Native virtual dispatch and reflection remain separate experiments.

Rebuild the release `neoclr-codegen` on this branch. Use the [frozen fixture and matching SDK](admission.md#reproduction), then run the following command. The script chooses a loopback port, captures real application output, checks both handler branches and terminates only its child process. The experimental host grants a 100-million-instruction lifetime budget for this short qualification. The initial default-budget run printed the first log and exhausted the smaller budget during environment-map construction.

```sh
python3 benchmarks/execution/managed-startup/forwarding-descriptors/measure-entry.py \
  --out "$SUITE" --sdk "$SDK" --codegen "$CODEGEN" --host "$HOST" --log /tmp/entry.log
```

For each malformed suite, pass its directory as `--out` and its case name as `--invalid`. Full input fingerprints, stage counts, publication identities and diagnostic controls accompany the [recorded runs](executing-entry-results.json).
