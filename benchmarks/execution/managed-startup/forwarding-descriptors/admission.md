# Admitting a callable before preparing its body

Historical experiment at `1f2335949`. To run its original switches and fixtures, check out that revision. The [integration qualification](../demand-integration/README.md) describes the current baseline.

The conditional HTTP handler calls `Forward<string>`. Compiling that caller requires a stable address and the effective signature of `ChooseLast<string>` even when the first request takes the other branch. This experiment separates those requirements from owning the callee’s closed instructions. Enable the isolated policy with `NEOCLR_DEMAND_METHODS=1` on the closed-load-set LazyJIT host.

## What happens before Main

1. The ordinary loader verifies the application and its dependencies in their original scopes. Both branches of the open forwarding definition are visible here, including invalid code on an unused route. The experiment retains the original load order.
2. After relocation, the JIT linker detaches eligible open recipes from the projection used by specialization. A recipe retains the original definition identity, open instructions and the bound definition at each symbolic call site. Source-scope binding can inspect a target while establishing those facts.
3. Two directly selected `Forward` declarations establish the concrete argument contexts in this application. The experiment reserves an ABI slot for each supported template in each context. A slot supplies a closed signature and a stable trampoline. The selector can finish without walking the outgoing instructions of a closed forwarding method. Ordinary functions continue through the existing pipeline.
4. The value backend accepts a declaration without stack analysis only when the live publication plan owns its slot. Serialized inputs cannot issue the declaration marker. The private implementation entry, closed instructions, stack analysis and per-body root map can now wait until a call reaches the slot.

## First use

On the serial compilation worker, the plan materializes one body and binds its outgoing calls to admitted slots. Typed verification and native stack-flow analysis run against the actual closed body. The backend builds its GC storage and safepoint maps, lowers the body, checks native stores and imports, and finalizes executable code before publishing its address with a release store. Subsequent callers reuse the published entry. Binding an outgoing call while compiling a caller does not ask the worker to compile its target.

## Scope of the evidence

This is a bounded capability for same-assembly, ownerless static generic methods using arguments, Boolean constants, branches, direct calls preserving the type parameter, and returns. The tested ABI contexts are string and Int32. Unsupported publication obligations fail closed. There is no new assembly encoding. AOT retains its existing preparation policy.

The experiment still reserves the cross product of templates and observed argument contexts. This costs a signature, slot and trampoline even for an unused instantiation. It does not establish dynamic table growth, general constrained dispatch, arbitrary substitutions, reflection over late-added rows, source-line fidelity for synthetic rows, or concurrent unloading. The rest of the framework still blocks entry on ordinary selection and preparation.

## Local HTTP results

One fresh process per policy, run serially against the same executable, host and assemblies. Times are elapsed seconds from process launch. Native counts include all managed application and framework bodies. The last three columns count only the eight experimental helper slots and are cumulative.

| Milestone | Control seconds | Admission seconds | Native bodies, control / admission | Closed helper bodies | Helper stack analyses | Outgoing helper edges bound |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First native publication | 151.22 | 151.58 | 1 / 1 | 0 | 0 | 0 |
| First application log | 151.27 | 151.64 | 29 / 29 | 0 | 0 | 0 |
| Routes ready | 160.19 | 160.56 | 1,067 / 1,067 | 0 | 0 | 0 |
| Listener | 160.64 | 161.01 | 1,219 / 1,219 | 0 | 0 | 0 |
| First Ada response | 168.34 | 168.28 | 1,999 / 1,999 | 3 | 3 | 3 |
| Repeated Ada | 168.47 | 168.41 | 2,045 / 2,045 | 3 | 3 | 3 |
| First Lin response | 168.48 | 168.42 | 2,046 / 2,046 | 4 | 4 | 4 |
| Repeated Lin | 168.49 | 168.42 | 2,046 / 2,046 | 4 | 4 | 4 |

Both policies prepared 9,210 callable entries. The control transformed eight closed forwarding bodies and followed eight outgoing edges in each linker pass. Admission inspected four open symbolic call sites and followed zero closed helper edges during specialization. Across the two passes, resolution requests fell from 64,076 / 64,088 to 64,068 / 64,080, and visited rows from 8,049 / 8,052 to 8,043 / 8,046. Two visited rows per pass carried only the closed Forward signatures. The backend received 9,202 ordinary stack-flow requests plus eight ABI-only entries, against 9,210 stack-flow requests in the control.

On first use the backend recorded two string argument root lanes for each published helper. The first request prepared Forward, ChooseFirst and Pick. The alternative request added ChooseLast. Neither repeat prepared a helper again. The matched pair establishes the change in preparation work. More runs and a larger admitted family would be needed to estimate a startup gain. [Fingerprints, phase counts, root maps and first errors](admission-results.json)

## Reproduction

Use the fixture, matching native host and SDK in the [forwarding experiment](README.md#reproduction). Run `measure.py` with `--policy observe` and `--policy demand` on the same local build. The driver checks two requests on each branch and records cumulative events. Use `--invalid` on each damaged fixture to check load-time error precedence.

## What the regression checks cover

The specialization and LazyJIT suites and the new descriptor test passed 41 checks. One existing opt-in timing probe was skipped. The new test exercises an out-of-range argument, release of the recipe’s instruction storage, materialization without mutating its descriptor, and rejection of an input that attempts to serialize the admission flag. Native tests exercise the managed calling convention, unpublished callee relocations and trampoline failure status.

Each malformed application was also run under both policies. An invalid target on the alternative branch and an invalid substitution on the unused route failed overload resolution. An invalid argument in the transitive helper and an image that combined that error with an invalid alternative target both failed with the argument diagnostic first. All eight exited with status 1 before admission or managed entry.

The entry marker is publication of the first native managed body. The first log is the first observable application action. Request markers are recorded after checking HTTP status and the complete response body. The global publication count can include asynchronous server cleanup. The focused helper counts are exact for the exercised calls.

## Time in the managed collector

A separate macOS ARM64 run used the same application and code generator with a timed, paced host. The [collector probe](gc-timing.patch) measures elapsed and calling-thread CPU around the shared conditional collection implementation, including validation, tracing, sweeping and cleanup. It logs after stopping both clocks. It observes successful and failed calls across threads. Apply the patch to an isolated host source tree and rebuild the native host with the paced host recipe. Use the same driver with the timed host, `--policy demand --gc-sample`. The client checks 40 additional warm responses. [Host fingerprint, CPU, reclaimed bytes and milestones](gc-results.json)

| Boundary | Cumulative collections | Cumulative collection elapsed | Longest collection |
| --- | ---: | ---: | ---: |
| First native managed body | 0 | 0 ms | 0 ms |
| First application log | 1 | 0.003 ms | 0.003 ms |
| Listener | 34 | 0.427 ms | 0.041 ms |
| First correct response | 36 | 0.568 ms | 0.085 ms |
| After 40 additional warm requests | 176 | 7.276 ms | 0.085 ms |

During the 40-request interval alone, 122 collections consumed 5.785 ms elapsed and 5.675 ms of thread CPU across about 172 ms of client-observed time. This measures time inside collection. Allocation, write barriers, root publication, safepoint checks, compiler GC-map preparation and diagnostic writes have separate costs. The timings apply to this HTTP fixture and heap policy.

A two-second native stack sample during the control launch, starting about 96 seconds after launch, caught 303 main-thread samples inside the reflection metadata binder. The assignability evaluator appeared below it in 111 samples. This is a point observation in pre-entry preparation.

The [whole-runtime profile](runtime-costs.md) separates the preparation and execution costs on the same conditional application.

The [real entry audit](entry-obligations.md) tests which validation facts survive removing every callee body from the verified source snapshot.
