# Should application development default to lazy JIT?

The development goal is a short time from editing a handler to seeing its first correct response. An idle listener measures only part of that experience. The shipping sample exercises route registration, authentication, template loading, reflection, localization and a PostgreSQL query. AOT remains a separate deployment choice. Its build can perform native compilation in advance, while the deployed process still loads resources, builds routes and initializes application state.

**Recommendation.** Target lazy JIT for application development. Keep it opt-in until shared preparation is substantially faster and a cold handler allows unrelated ready requests to make progress. Keep eager available for predictable first calls and native qualification. The current data supports continuing the experiment. It does not qualify a default switch.

The [shipping compilation profile](jit-compilation.md) counts managed bodies and measures Cranelift compiler-thread CPU through listener readiness, the first page, the first PostgreSQL quote and 100 requests.

## Shipping app results

One fresh process per mode ran the same integrated assembly and native host, with a paced collector, local PostgreSQL and separate loopback ports on an Apple M1. Both started together. They competed for CPU and memory on an active development machine. This is a paired functional qualification and a timing observation, not an isolated performance estimate. The 20 quote measurements are sequential and use fresh HTTP connections. Each POST verifies the English 120.00 SEK quote for a 2.5 kg parcel. Times include a local curl subprocess. The startup clock starts at codegen launch with an already built app. It excludes the Raven build, debugger attachment and the public tunnel. [Raw timings, checks and binary fingerprints](jit-startup.json)

| Observation | Eager | Lazy |
| --- | ---: | ---: |
| Launch to listening message | 20 min 53.0 s | 19 min 2.0 s |
| Launch to first verified page | 20 min 53.2 s | 19 min 15.5 s |
| First home GET after listening | 40 ms | 13.37 s |
| First PostgreSQL quote POST | 46 ms | 7.26 s |
| Next 20 quote POSTs, median / p95 | 35.9 / 37.5 ms | 52.1 / 70.7 ms |
| First shipment JSON / second JSON | 26 / 24 ms | 5.25 s / 31 ms |

Lazy delivered a usable page 97.7 seconds sooner (7.8%) in this pair. It still took over nineteen minutes. In a separate eager run the same app reached its listener in 21 min 40 s. Native compilation and prep matter on this workload even when no framework rebuild is required.

After warming the home route, the client issued the first shipment JSON request and then another home GET about 25 ms later. With lazy, the JSON request was still outstanding. The home request took 5.23 s against five controls of 24–35 ms. With eager, JSON had already completed when the second client checked; home took 17 ms against 16–17 ms controls. Only the lazy trial demonstrated overlap. Together with the blocking receive in the resolver, this identifies a concrete continuity problem. The probe does not partition the five seconds between compilation, scheduling and handler execution.

Both modes passed the JavaScript-disabled sign-in, cookies, account isolation, sign-out and Swedish quote checks, plus shipment and mass JSON/XML, HTTP 406 and invalid-weight cases. The native account fixture needed explicit attribute retention for instance-handler parameters on both modes. None of these checks needed a lazy-specific language-feature workaround. They cover this application, not the whole SDK.

To reproduce on the original revision (where the compatibility launcher was named `run.sh`), use the seeded sample database and supply the sample sign-in environment variable. From the shipping sample directory, run the following separately on unused private ports. This reusable probe includes the sample build in its startup clock; pass the prepared native launch command to isolate startup as in the paired run. For promotion evidence, alternate fresh processes on a quiet host, report failures and measure compiler memory independently.

```sh
probe=../../../docs/validation/shipping-warm-requests-20261229/measure-jit-startup.py
python3 "$probe" eager 55081 -- ./run.sh jit 55081 5432
python3 "$probe" lazy  55082 -- ./run.sh jit 55082 5432
```

## Where the time goes

| Phase | Eager JIT | Lazy JIT |
| --- | --- | --- |
| Load and select | Verify assemblies, specialize closed generics, find reachable methods, resolve dispatch and reflection roots | Same closed-world preparation |
| Prepare to run | Lower and compile selected bodies, validate frames and publish executable code | Analyze the selected graph, prepare GC maps, slots and typed entry trampolines, and start the compiler worker |
| First use | Enter the compiled body | On the first call, the invoking managed thread waits while the worker lowers, compiles, validates and publishes the body |
| Repeated calls | Use the prepared code | Reuse the published target through a stable entry point |
| Memory and errors | Pay for bodies on unused paths and detect native compilation errors there before entering the app | Retain compilation state so a later call can produce its body. A first-use compilation error can surface after the app has accepted traffic |

The shipping startup samples captured both modes in the same dispatch-selection loop before either listened. In a one-second sample per process, 141 samples in each were attributed to the same call site inside `select_validated_inventory`. These snapshots locate work; they do not measure its fraction of total launch time. Changing the body-compilation policy alone cannot remove this phase. The [selection loop](../../../runtime/codegen/src/selection.rs), [eager entry](../../../runtime/codegen/src/jit.rs) and [lazy worker](../../../runtime/codegen/src/jit_lazy.rs) show where the paths diverge.

A later one-second sample of the eager account-enabled launch found 129 of 150 samples under `Profile::cast_targets` while lowering selected bodies. This suggests two distinct improvements to test. Reuse discoveries about constructed and boxed types during each immutable selection pass, where the baseline scanned the reached bodies for each dispatch contract. Separately, cache the set of valid targets for repeated casts within a compilation profile. The earlier [boxed-character selection experiment](../selection-box-scan-20261028/README.md) shows why the set must be recomputed after newly reachable methods are discovered. Validate identical selection and fault behavior before timing an optimization.

In the matched runs below, both processes were still in dispatch selection at three minutes and both were in generic specialization at ten minutes. The ten-minute samples include `expand_validated → implements_interface → assignable`. [The specializer](../../../runtime/codegen/src/specialization.rs) builds a set of possible receivers for each contract and checks each owner against the declaring interface. Several methods on one interface can require the same conformance answer. Measure whether reusing those answers within the expansion pays off, keyed by the complete constructed owner and target, with an explicit memory bound. The selected-module cache in `DispatchRelations` uses type-row indices and cannot directly identify open or constructed owners at this earlier stage.

At eighteen minutes both processes sampled inside `object_upcasts::verify`. In the lazy sample, 145 of 153 verifier samples were in `bind_member_references` during relinking of the verification projection. The binder requests only the resolved definition identity. The resolver can clone and substitute an entire method body. A first shared optimization to benchmark is a validated identity-only lookup for this operation. It must preserve scoped overload resolution, generic instantiation and invalid-reference diagnostics. Skipping verification would change the contract.

### Reusing linked call identities

The binder now looks up candidate methods by name and remembers the resolved definition for each distinct call reference during one read-only pass. Its key includes the owner, generic arguments, parameters, import and any supplied definition ID. The first occurrence still uses the full resolver. Its substitution checks can inspect instruction operands, and boxed function adapters can reject an invalid body. Reusing the checked identity preserves those diagnostics. The table is released before writing identities into the module and never crosses a module or revision boundary. Each distinct call reference can occupy one entry during binding.

A temporary release probe ran the original and updated binders over identical inputs during shipping `verify`, alternating which implementation ran first. Each of four fresh processes bound a 9,764-function module twice. It compared serialized modules after each pair, outside the timers. All eight comparisons matched, and all four processes verified 9,045 IL functions with maximum stack depth 10. Times are the sum of both binding passes per process.

| First implementation measured | Original | Updated |
| --- | ---: | ---: |
| Original | 2.353 s | 0.476 s |
| Updated | 1.890 s | 0.386 s |
| Updated | 1.846 s | 0.333 s |
| Original | 1.867 s | 0.346 s |

Median binding time fell from 1.879 s to 0.366 s. These measurements cover the shipping input as loaded by the verifier. Native startup also works on transformed modules and includes compilation and application initialization.

Two private lazy JIT processes started together on the same development machine with the same shipping assembly, host, retention roots and PostgreSQL database. Each served the home page and returned the expected 120.00 SEK quote. The processes competed with each other and other build work.

| Observation | Original binder | Updated binder |
| --- | ---: | ---: |
| Launch to listening message | 1,070.50 s | 1,069.25 s |
| Launch to first verified page | 1,078.97 s | 1,077.88 s |
| First home GET after listening | 8.47 s | 8.64 s |
| First quote POST | 4.01 s | 4.09 s |

The first page arrived 1.09 s earlier in this pair. One pair on a busy host cannot establish an end-to-end speedup. Both processes still spent nearly eighteen minutes reaching that page.

At roughly five, ten and fifteen minutes into the paired lazy launches, stack samples from both processes showed `dispatch_targets_with_array`. In that implementation each dynamic contract scanned the reached methods and their instructions to discover possible receivers.

### Scanning receivers once per reachability wave

A dispatch wave starts after the selector has followed all pending direct calls. Its set of reachable methods stays fixed until the selector follows the new targets it discovers. The selector now walks those bodies once to collect constructors, array backings, explicit boxes, dynamic invocation result boxes and boxed primitives. Every contract queries the same snapshot. A subsequent wave builds a fresh snapshot, and final table emission reuses the last one. Types retained solely to verify conformance can contribute targets during discovery. They are excluded when emitting executable dispatch tables.

Two instrumented release binaries ran the shipping app with lazy JIT on private loopback ports, using the same assembly, retention roots, PostgreSQL database and native host. The baseline was `b83cf0171`. Both captured ordered receiver/method pairs for each nonempty contract in each wave, followed by the complete selection report including empty dispatch tables, selected methods and selected types. The selection timer covered receiver discovery and generation of the report in memory. Startup timing also included writing the evidence to disk, application initialization and the first request. The processes overlapped on a busy Apple M1, with the baseline started first and native tests running during part of the comparison. Treat the results as one observation per binary.

| Shipping app, lazy JIT | Baseline | Shared receiver scan |
| --- | ---: | ---: |
| Selection time, summed across three passes | 908.50 s | 205.74 s |
| Launch to listener | 24 min 4.4 s | 14 min 2.6 s |
| Launch to first verified page | 24 min 14.7 s | 14 min 11.7 s |
| First home GET after listening | 10.27 s | 9.09 s |
| First PostgreSQL quote POST | 7.08 s | 4.30 s |

The ordered wave targets and final reports matched byte for byte across 24,556,671 bytes. Each pass took 14 waves. Across the three passes the baseline performed at least 24,393 body scans for contracts with nonempty targets alone. The updated selector built 42 receiver snapshots. The last pass selected 11,397 methods and 3,554 types. Both apps returned the English home page and the expected 120.00 SEK quote. [Counts, timings and fingerprints](dispatch-discovery.json)

The second pass adds the host task-queue drain root. The third adds the reflection array execution-handle getter as a host root. For this workload the second and third passes have identical wave targets, functions, types and dispatch tables. Only the reported host roots change. This gives a concrete test for avoiding repeated specialization and selection when an additional host root is already reachable. Any shortcut must still preserve its source identity, root report and verification. [Host root discovery](../../../runtime/codegen/src/linking.rs)

### Separating runtime preparation from application readiness

A third, separately timed run of the updated shipping app timestamped the native entry, handoff to the managed host, publication of each newly compiled method body, listener and HTTP replies. The first body publication is a close proxy for managed entry, just before the resolver hands control back to the caller. The listener was observed by polling at 200 ms intervals. Compilation counts include all activity in the process. This run logged each body publication and experienced a different host load from the paired comparison.

| Milestone | Seconds from launch | Newly published bodies, cumulative |
| --- | ---: | ---: |
| Native program entry | 0.72 | 0 |
| Managed host invocation | 504.10 | 0 |
| First managed body published | 504.11 | 1 |
| Listener observed | 527.15 | 1,602 |
| First verified home page | 535.86 | 2,222 |
| Second verified home page | 536.02 | 2,273 |

Before the first body, generic specialization took **250.06 s**, inventory selection **88.90 s**, and the rest of closed-world link preparation **94.01 s**. These are disjoint portions of the **432.97 s** link phase. Other measured costs included loading metadata (0.63 s), preparing the lazy compilation module (68.69 s) and emitting trampolines (0.64 s). The third specialization and selection alone took 127.66 s. Its dispatch inventory matched the second pass.

The first home request took 8.71 s. Its immediate repeat took 0.16 s. By the first response the lazy worker had spent 21.02 s lowering managed bodies and 10.25 s generating, validating and publishing native bodies, accumulated across application startup and the request. The latter includes finalization. It does not isolate time inside Cranelift. The remaining selected methods still had callable entries for future use.

For a minimal control, a native IL `Main` returning zero ran against the shipping host, system seed and an empty dependency module with managed lazy JIT, native GC and stack budgeting. All five fresh processes returned zero and compiled exactly one body. Median process launch through exit was **96 ms** (84–522 ms). The shipping workload exercises much more framework preparation before entering its first body. [All timings and per-milestone compiler counters](dispatch-discovery.json)

### Adding a host root to an already selected program

Task-queue pumping and reflection-array construction can require additional host entry points after the first selection. The linker keeps the method rows visited by its most recent successful specialization. For each requested host root it checks that the original declaration is closed and nongeneric and that the exact source row appears in both the processed set and the current selection. The compiled row, name and adapter reason then populate the host-root report in the requested order. A miss takes the existing full expansion and selection path. No state is shared between compilations.

These checks run in the common linker before the JIT chooses eager or lazy body compilation. Private release probes of both versions serialized the final executable module and complete linker report at the same point in preparation. This covers the host roots, restored source identities, all dispatch tables and reflection metadata. HTTP timings include writing this diagnostic output. All probes used the same shipping assembly, retention file, native host and local PostgreSQL database. Each fetched the home page twice and submitted the same English quote for a 2.5 kg parcel bound for Sweden.

For the comparison, “linked inventory ready” is the interval from creating the private launch log immediately before process spawn to creating the report file at the end of link preparation, before serializing it. A separate observer sampled cumulative process CPU time at that boundary. The first-page clock includes report serialization and the HTTP client. Lazy launches overlapped with build and test work. The eager pair started together after both lazy processes had finished. Each configuration has one observation. Compare each engine with its own baseline.

The task-queue root introduced three selected methods, so both versions ran discovery again. The subsequent reflection-array getter already had an entry. Reuse eliminated the third pass in both engines. All four runs produced the same linked module, 273 ordered host-root entries, 11,397 selected methods and six dispatch tables. The only report difference was the discovery order of 2,447 specialized types. Comparing those rows by their unique expanded index preserved every field, including the original definition and type arguments. This comparison establishes equivalence within this build. It makes no cross-build stability guarantee for row numbers.

| Engine | CPU to linked inventory, before → after | Launch to linked inventory, before → after | Launch to first verified page, before → after |
| --- | ---: | ---: | ---: |
| Lazy JIT | 416.66 → 295.97 s | 590.01 → 374.19 s | 704.76 → 489.48 s (30.5% shorter) |
| Eager JIT | 401.50 → 304.20 s | 446.98 → 347.05 s | 637.77 → 545.78 s (14.4% shorter) |

Both engines returned the expected page and the 120.00 quote before and after the change. The earlier 24-minute observation came from a different comparison. [Inputs, hashes, pass counts and HTTP timings](host-root-reuse.json)

### Restoring specialized source identities

The linker restores original declarations in its report for both selected and excluded rows. On the shipping app, 17,115 method rows and 3,963 type rows needed a lookup. Replaying the original first-match search against the recorded expansion order gives 89,348,154 method comparisons and 6,704,780 type comparisons. The new path builds two temporary indexes over 6,427 specialized methods and 2,447 specialized types. It looks up each row once and preserves the report order.

| Engine | Restoration, scan → index | Launch to first verified page, scan → index |
| --- | ---: | ---: |
| Eager JIT | 6.78 s → 26.9 ms | 587.38 → 583.03 s |
| Lazy JIT | 6.90 s → 39.8 ms | 522.84 → 517.53 s |

A private release binary contained both lookup implementations. Each pair used the same shipping assembly, host, PostgreSQL service and loopback request. Scan and index processes started together, first in lazy mode and then in eager mode. Restoration timing includes index construction, updates and disposal. First-page timing also includes serializing the final module and report in each process. Each process verified the English home page and the 120.00 quote for 2.5 kg to Sweden. The complete serialized outputs matched byte for byte in all four runs, including specialization discovery order. Each configuration ran once on a shared machine, so the restoration timings give a more direct measure of the change than the first-page timings. [Output hashes, lookup counts and timing samples](source-identity-restoration.json)

### Looking up existing method instances

After resolving the source method and checking its constraints, the specializer looks for an existing instance with the same owner type arguments and method arguments. The linker now keeps instance positions grouped by source method for the lifetime of one expansion. It compares argument vectors within that group, keeps the original discovery order and uses the existing vectors for reporting. Explicit host roots enter the same index.

Over the shipping app’s two specialization passes, each run observed 170,374 hits and 22,246 misses. The original scan compared 956,900,595 candidate instances. The indexed lookup compared 4,242,120. At the end of the larger pass, the index reserved 504,096 bytes in its vectors, excluding allocator overhead. The largest group contained 258 instances.

| Engine | Existing-instance lookup, scan → index | Specialization passes, scan → index | Launch to first verified page, scan → index |
| --- | ---: | ---: | ---: |
| Lazy JIT | 1.414 → 0.237 s | 217.67 → 215.09 s | 503.95 → 501.10 s |
| Eager JIT | 1.008 → 0.132 s | 153.33 → 152.88 s | 572.51 → 572.93 s |

A private release probe timed exact-instance searches in method resolution, after overload resolution and constraint checks and before cloning the result. It derived comparisons from the first match position or the length searched on a miss. The specialization timer includes the lookup, index maintenance and worklist processing from context construction through final report creation. Entry and host-root admissions are included in the instance totals and have their own admission path. A miss assigns an instance row. Body rewriting and discovery occur when the worklist processes that row.

Each engine ran one simultaneous scan/index pair on private loopback ports. Both paths served the English home page and the expected 120.00 PostgreSQL quote. All four final linked modules and reports matched the previous shipping output byte for byte. The report file creation and launch log creation timestamps give an approximate link-completion boundary. The interval from that boundary to listening includes report serialization, JIT preparation and managed initialization. The timing record also gives the first request interval from observation of the listener. These runs measured one home request per process and did not instrument Cranelift or count compiled bodies. Startup is subject to host load. The isolated lookup timing and comparison counts support using the index. Lookup accounted for less than 1% of the original specialization time in this workload. [Per-pass counts, timings, index capacity and hashes](method-instance-lookup.json)

The [exclusive specialization profile](specialization-phases.md) measures where the two expansion passes spend their time, including body rewriting, substitution, constraints and discovery of dependencies.

### CoreCLR reference workload

A .NET 11.0.0 ASP.NET Core app serves a small English HTML form and handles the same Swedish-destination quote through a parameterized Npgsql query against the same local PostgreSQL rates table. It registers the data source with dependency injection and disables connection pooling. It omits the shipping app’s accounts, localization, serialization and other endpoints. This measures a common request path and illustrates the effects of CoreCLR settings. It cannot measure a framework-to-framework speed ratio. [Reference app](coreclr-quote/Program.cs)

Three fresh sequential launches per configuration ran on loopback with different configuration orders. Each launch verified two home requests and the 120.00 SEK quote. Process-to-first-page time excludes building the app. Quote and second GET times measure the individual requests. Values are medians.

| ReadyToRun | Tiered compilation | Launch to first page | Second GET | First quote |
| --- | --- | ---: | ---: | ---: |
| On | On | 178 ms | 1.6 ms | 111 ms |
| Off | On | 514 ms | 1.1 ms | 144 ms |
| On | Off | 189 ms | 1.2 ms | 290 ms |
| Off | Off | 916 ms | 2.3 ms | 367 ms |

CoreCLR distinguishes a method’s identity, callable entry point and current native implementation. That distinction also matters in neoCLR, where a stable entry can exist well before its method body is lowered. The shipping measurements give a way to evaluate how much work is necessary just to establish those entries. Use `DOTNET_ReadyToRun` and `DOTNET_TieredCompilation` independently when repeating the reference measurements. [CoreCLR method descriptors](https://github.com/dotnet/runtime/blob/main/docs/design/coreclr/botr/method-descriptor.md) and [.NET compilation settings](https://learn.microsoft.com/en-us/dotnet/core/runtime-config/compilation)

## What existing measurements support

The October production-codegen cohort ran three launches per configuration on macOS ARM64. For JSON with synchronous GC, median ready time improved from 12.800 s to 9.954 s. First-response latency after readiness increased from 3 ms to 1.697 s. Warm throughput improved from 1,936 to 2,123 responses/s while warm p99 increased from 33.4 to 54.2 ms. Lazy compiled 870 of 1,599 selected methods on this JSON workload. On the small compute fixture with the same collector, readiness was essentially tied at 2.489 s eager and 2.465 s lazy. These different workloads and the placement policy used by each mode matter when applying the results to the SDK. [Evidence, configuration and raw data](../lazy-jit-optimization-20261026/README.md)

The archived per-launch `readyThroughFirstResponseSeconds` metric measures a useful first reply. It includes both preparation and the first call. Values below are medians of the measured totals for each configuration.

| Payload and GC | Eager launch to first response | Lazy launch to first response | Time saved |
| --- | ---: | ---: | ---: |
| Plain, synchronous | 13.438 s | 12.339 s | 1.099 s |
| JSON, synchronous | 12.802 s | 11.662 s | 1.140 s |
| Plain, concurrent | 15.591 s | 12.317 s | 3.274 s |
| JSON, concurrent | 15.520 s | 13.404 s | 2.116 s |

All four medians favor lazy for a developer waiting on one initial response. The cost of the same policy under a burst of arriving clients is visible in the separate traffic cohort. [Per-launch HTTP measurements](../lazy-jit-optimization-20261026/default-http-results.json.gz)

Under cold traffic at 150 offered requests/s for 15 seconds, both eager configurations completed every arrival eventually. Lazy with synchronous GC completed 88.40%, and lazy with concurrent GC completed 78.42%. The concurrent-lazy runs each timed out their first 32 clients at a three-second deadline. Those requests are absent from successful-response latency percentiles. Collectors and code placement influence these results independently of compilation policy. In the retained two-app awaited-I/O case, concurrent lazy improved tails over synchronous lazy at higher CPU cost, while synchronous eager also met that target. [Cold traffic and awaited-I/O results](../lazy-jit-optimization-20261026/README.md#processing-continuity-and-next-boundaries)

## Feature parity audit

Both modes use the same managed instruction lowering. New Raven features that reach that lowering through ordinary calls do not require a separate implementation in each JIT. The risk concentrates at the boundaries where the paths diverge.

| Boundary | What to exercise |
| --- | --- |
| Dynamic calls and metadata | Register an instance handler with parameters, resolve it through DI, and execute JSON/XML converters with retained attributes. Under-retention may be visible only when the handler is registered or invoked. |
| Lazy entry and host callbacks | First-call the same method through a direct call, a stored callable and an async completion. The native trampoline requires the status/out-buffer ABI. The resolver is associated with the invoking managed thread. |
| Stack and GC | A cold call adds a trampoline frame. Check correct fault and unwinding near the stack limit. Under live GC, lazy keeps checked stores where eager can establish whole-graph proofs. Preserve root and barrier behavior in any optimization. |
| Native code storage | On Apple ARM64 lazy reserves a bounded 64 MiB arena with fallback. Eager ordinarily uses system placement. Executable publication and address stability must hold after fallback. Windows lazy qualification remains open. |

The lazy path also scans the entire selected function slice to find a single requested index on each compiler miss in `lower_methods`. Directly indexing the requested function is a small, measurable candidate once the dominant shared stages are timed. This observation alone does not establish a material share of the shipping delay.

## What neoCLR can reuse

- **From eager execution:** Keep a full compilation option for qualification and for workloads requiring predictable first-use latency. Share validated dispatch inventories, signature resolution and safe local summaries between modes. A cached inventory would need keys for the exact assemblies, retention roots, target and compiler/host contracts. An edit that changes an interface implementation can change the reachable methods of an unchanged caller.
- **From lazy execution:** Use measured method demand to locate preparation that could move off the launch path. Stable entry identities already support recursion and stored function values. Keep their GC, stack-limit, unwind and publication invariants if the warm path is shortened.
- **From CoreCLR:** Treat the timing of first compilation and the quality of generated code as separate choices. CoreCLR can start with quick JIT or ReadyToRun and optimize later. For neoCLR, caching compatible framework preparation is an independent experiment from introducing multiple machine-code versions. [Microsoft compilation settings](https://learn.microsoft.com/en-us/dotnet/core/runtime-config/compilation)
- **From HotSpot:** A baseline that already runs gives a compiler queue freedom to prioritize hot code. Moving a blocking compilation to a worker alone gives the faulting request no way to proceed. Letting unrelated ready requests run first would require preserving their roots, resumption state and cancellation when compilation finishes. [Oracle HotSpot performance guide](https://docs.oracle.com/en/java/javase/24/vm/java-hotspot-virtual-machine-performance-enhancements.html)
- **From V8:** Sparkplug deliberately trades optimization opportunities for a low compilation cost and uses interpreter-compatible frames. A fast initial representation could reduce route warm-up, but mixing neoCLR interpreter and native frames first needs an explicit calling, heap and stack-walking contract. [V8 Sparkplug design](https://v8.dev/blog/sparkplug)

## Sequence of experiments

1. **Time shared preparation.** Split launch into load/verification, generic specialization, dispatch closure, flow/GC-map preparation, body compilation and application initialization. The first low-risk candidate is reusing results of repeated dispatch and cast-target queries inside one immutable compilation. Compare selected method identities and faults against eager mode, and measure retained memory. This can benefit lazy, eager and AOT build time.
2. **Measure progress during a first call.** Warm one route, enter a different cold route and issue a request to the warm route while compilation is outstanding. Repeat with both requests needing the same cold callee. Only the first case can benefit from letting independent work run. Neither a native worker thread nor a faster listener guarantees it.
3. **Choose the cheapest improvement that addresses the measured wait.** If scratch startup is dominant, evaluate reusable preparation for unmodified framework assemblies. If the first body on a request dominates, investigate cheaper lowering or a measured set of framework methods prepared in advance. If compiler waits repeatedly stall unrelated work, test suspending the caller with its roots published. Re-run the same workloads after each change. The earlier direct-call experiment already found small, inconsistent gains after accounting for code placement.

## Decision criteria

Keep eager selectable even if lazy becomes the development default. Qualify on at least a short CLI program, a real web app, and a concurrent cold-route workload. Measure process launch to first verified response, the first invocation of a previously unused route, warm latency distributions and retained memory with the same collector and host. Include a warm request issued while another route encounters a compiler miss. Repeat alternating fresh processes after a handler-only edit and a dependency change. Check stable function identity, stack limits, GC roots, panic/failure cleanup and parity on each shipping JIT host before a default change. A separate tiering or interpreter-to-native transition project is not a prerequisite for testing a useful on-demand default.
