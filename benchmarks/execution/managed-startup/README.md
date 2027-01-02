# Managed application startup

Current source builds use `--policies jit closed-jit` for the two neoCLR launch policies. The published eager/lazy comparison below can be reproduced with its runner and backend from [the eager archive](https://github.com/marinasundstrom/neoCLR/tree/archive/eager-jit-20261231). The [Shipping comparison](demand-integration/readiness/shipping.md) includes the standalone interpreter and measures warm execution after publication stabilizes.

These pairs measure what it costs a fresh process to do one observable job. For a server, the first useful result is a verified response. Binding the port is an earlier milestone. For a console app the harness validates output and exit status, so its elapsed time includes process teardown.

| Case | Work in both applications | Checked result |
| --- | --- | --- |
| Entry | Run the same Raven entry function returning zero | Empty stdout and exit 0 |
| Hello | Run the same Raven application and write one line | `Hello, World!` |
| Collections | Append 128 ascending integers to a growable generic list, then sum by index | `8128` |
| Reflection | Enumerate the properties of a declared parcel type and find its weight | `Weight` |
| DI | Register one singleton instance, build a provider and resolve the instance by type | `Hello from DI` |
| HTTP | Start the web framework, bind a route parameter and serve two sequential requests | `GET /hello/Ada` returns `Hello, Ada!` twice |
| Database | Start the web framework, bind a form, open a local PostgreSQL connection, read the SE rate and multiply by 2.5 kg | `POST /quote` returns `120.00 SEK` twice |

Each case has its own entry assembly. Entry and Hello compile identical source to different metadata formats. The other cases use each platform's library for the same operation. The neoCLR DI source comes from the [existing introduction](../../../samples/extensions/src/DependencyInjectionIntro/Examples/Extensions/Introductions/DependencyInjection/Main.rvn). The database sample reuses the [shipping rate service](../../../samples/web/shipping/src/ShippingRates.rvn). On CoreCLR, Npgsql reads a decimal column. The neoCLR provider parses the returned text and constructs a currency value. Both use a parameterized query and a fresh connection per request. These are happy-path startup comparisons. The full shipping application exercises additional routes and services.

## What the measurements show

On this M1, the median time to the first verified PostgreSQL quote was **0.259 s on CoreCLR default, 217.3 s on neoCLR lazy and 275.8 s on neoCLR eager**. After listener readiness, the first quote took 0.151 s, 10.845 s and 0.046 s respectively. Eager compilation moved work ahead of the listener. Both requests returned exactly `120.00 SEK` in every trial. The native HTTP greeting took longer to launch than the database sample in these runs. Each sample has its own graph and ran at a different time on a shared machine. Use within-sample comparisons when evaluating a policy. [Timings and peak memory](results/measurements.md)

**An empty entry already exposes the cost of the SDK launch path.** CoreCLR default reached exit in 31 ms, neoCLR lazy in 1.52 s and eager in 1.48 s. The separate lazy profile measured 80 ms loading metadata and 1.279 s selecting and verifying the loaded program, including 28 ms in specialization. Compiling its one managed body used 0.36 ms of Cranelift thread CPU. The Rust allocator recorded 12.4 million allocation calls requesting 4.05 GB by managed entry. This includes new sizes requested by reallocations. Peak process RSS in the timing runs was about 514 MiB. A smaller host or a prelinked input would be a different benchmark. [Phase data](results/profiles.jsonl)

**On CoreCLR the installed framework's compiled code changes the amount of work at launch.** Disabling ReadyToRun moved first response from 0.215 to 0.672 s for HTTP and from 0.259 to 0.650 s for the database. In the default database trace, 5 of 2,381 JIT method-load events belonged to the application assembly and 1,301 belonged to Npgsql. The trace saw 270 JIT bodies by listener readiness and 2,275 by the first completed response. With ReadyToRun disabled it saw 6,031 and 11,408 at those boundaries. Under the quick configuration it observed quick-jitted bodies; disabling tiering produced optimized bodies. These are counts of generated versions. Methods already available as native code can execute without a JIT event. [EventPipe counts, tiers and module attribution](results/profiles.jsonl)

A separate native Time Profiler capture of each database policy attributed 150 of 348 sampled on-CPU milliseconds to stacks containing the CoreCLR JIT under defaults, and 582 of 695 ms with ReadyToRun disabled. Each capture had 7 ms with no backtrace. In the counter-only default database run the runtime reported 2,368 compilations, 123 ms cumulative JIT duration and 1.86 MB allocated on the managed heap. On the empty app the hook alone reported five compilations, while the verbose default trace observed 18 method-load events. Instrumentation has a measurable footprint, particularly near empty entry. [Native stack weights](results/native-cpu.jsonl) · [Counter-only controls](results/counter-only.jsonl)

**On neoCLR the largest elapsed phase precedes managed execution on both engines.** For the database, the lazy diagnostic spent 157.0 s in linking and verification, including 55.3 s in two specialization passes. JIT preparation then took 49.5 s, and the interval from managed host entry to the listener was 12.0 s. The eager profile spent 198.8 s linking and 139.1 s in JIT preparation. During the measured policy runs, the database process used a median of 214 CPU seconds and 2,135 MiB peak RSS on lazy, or 272 CPU seconds and 2,319 MiB on eager. The diagnostic and timing runs are separate observations. [Phase, CPU and RSS tables](results/measurements.md)

Lazy compiled 1,230 managed bodies by listener readiness, 2,545 by the first quote and 2,590 by the second. Eager compiled all 9,999 ahead of managed execution. Across the two requests and startup, lazy used 8.57 s of Cranelift CPU including trampolines, compared with 29.18 s on eager. Its caller waited 26.66 s for first-use compilation. The measured IL lowering inside that interval took 16.69 s elapsed, finalization and publication took 27 ms, and the two channel handoffs summed to 54 ms. Counts include framework, runtime-library and application bodies. [Cumulative compilation by milestone](results/profiles.jsonl)

### Experiments these results justify

1. **Reuse verified framework preparation.** Start with empty entry using the installed runtime library. Compare the full verification path against loading a preverified artifact keyed by the exact library, runtime contract and host bindings. Include a changed assembly and require the fresh verification path to reject the same invalid programs. A successful experiment should reduce selection CPU, allocation traffic and time to entry with identical dispatch and reflection behavior.
2. **Defer preparation of selected bodies on lazy JIT.** The database prepared 9,999 callable entries and exercised 1,230 by listener readiness. Profile the 49.5-second preparation boundary by subphase before choosing what to defer. Preserve GC and stack checks, initialization ordering and first-call error propagation. Measure the first and second quote so a faster listener cannot conceal a slower request.
3. **Test faster first-use lowering independently.** Use the 16.69 seconds of database lowering as the measured target. Compare fast lowering with the same verified graph and keep code bytes, compiler CPU, first-call latency and steady execution visible. The 54 ms of measured channel handoff sets a small ceiling on what eliminating that handoff alone could recover for this workload.

This baseline uses one machine, two measured launches per policy and a single detailed trace per pair. Filesystem caches were warm. The largest elapsed-time spread was material even within one policy: eager HTTP first response ranged from 311 to 418 seconds. These results establish workload and phase boundaries for subsequent experiments.

## Running the suite

Use a macOS ARM64 host, .NET SDK 11 with the matching ASP.NET Core runtime, Raven with its native backend, a compatible neoCLR development SDK, the release code generator and its matching host library. Supply an existing local PostgreSQL shipping database on port 5432, accessible as postgres, with the SE tariff of 48.00 SEK/kg. The suite reads the tariff. The web processes use separate loopback client connections and temporary server ports. Reserve the host for serial measurement where possible.

From this directory, set `work` to an empty scratch directory, `sdk` to the neoCLR bundle, `codegen` to the release code generator and `host` to its native host dylib. Use absolute paths and set `NEOCLR` to the neoCLR CLI path before building. The CLI disassembles the web images to identify the module metadata required for handler registration.

```sh
python3 build.py "$work" "$sdk"
python3 provenance.py --out "$work" --sdk "$sdk" --codegen "$codegen" --host "$host" --results "$work/inputs.json"
python3 run.py --out "$work" --sdk "$sdk" --codegen "$codegen" --host "$host" --results "$work/timing.jsonl"
```

The timing runner discards inherited runtime switches, leaves the first process per policy as a labelled warm-up, then runs two fresh processes per policy in reverse and forward order. Use `--rounds` for more repetitions. Elapsed time uses the parent's monotonic clock. CPU and maximum RSS at exit come from macOS wait4. Web readiness follows the framework's listener message. Response markers follow validation of HTTP status and the complete UTF-8 body. Web runs sample process CPU and RSS at those boundaries and include shutdown in the final wait4 totals. Timing processes run without profiling hooks. Filesystem caches, PostgreSQL and the operating system stay warm.

The CoreCLR policies are runtime defaults, ReadyToRun disabled, tiering disabled, tiering with quick JIT including loops, and tiering with quick JIT disabled. These switches apply to the same IL and shared framework installation. Some methods can use existing native code under several settings. The suite keeps each switch independent of neoCLR's eager/lazy policy. [CoreCLR compilation settings](https://learn.microsoft.com/en-us/dotnet/core/runtime-config/compilation)

## Profiling

The diagnostic build uses this checkout's code plus [measurement probes](native-probe.patch) and the existing [Cranelift thread CPU and emitted-byte probe](../../../docs/validation/shipping-warm-requests-20261229/cranelift-compile-cpu.patch). Apply them in a private checkout and a private copy of cranelift-jit 0.121.2. The production selector and both JIT policies stay at baseline.


```sh
git -C "$probe_tree" apply --unidiff-zero "$PWD/native-probe.patch"
(cd "$jit_source" && git apply --unidiff-zero "$cranelift_patch")
(cd "$probe_tree" && cargo --config "patch.crates-io.cranelift-jit.path='$jit_source'" build --release -p neoclr-codegen)
dotnet build eventpipe -c Release
dotnet build counters -c Release
python3 profile.py --out "$work" --sdk "$sdk" --codegen "$probe_tree/target/release/neoclr-codegen" --host "$host" --results "$work/profiles.jsonl"
python3 time-profiler.py --out "$work" --sdk "$sdk" --codegen "$codegen" --host "$host" --results "$work/native.jsonl"
```

CoreCLR uses a suspended startup trace via dotnet-trace, verbose loader/JIT events, managed stack sampling and the System.Runtime provider. A diagnostic-only startup hook reads allocation and JIT counters before formatting its exit line. The EventPipe reader counts emitted JIT bodies and native bytes from method-load events, excluding precompiled code and rundown. Tier promotions can emit a method more than once. Runtime JIT time is cumulative compilation duration. Native Time Profiler estimates CPU from running-stack sample weights; samples containing libclrjit include its runtime callees. Short traces can produce very few samples. The managed sampling provider alone cannot attribute native compiler CPU. [dotnet-trace collection and profiling scopes](https://learn.microsoft.com/en-us/dotnet/core/diagnostics/dotnet-trace)

neoCLR measures metadata loading, selection and verification, each specialization pass, native compilation and the call into the managed host. Specialization is inside selection. The lazy worker reports requests, lowering, queue delay, reply handoff, finalization/publication and total caller wait. The eager probe times its managed lowering loop apart from backend definition calls. Cranelift CPU uses the compiling thread's clock. Body, trampoline and helper counts and code sizes are separate. Allocation counts at managed entry cover requested Rust allocation and reallocation sizes, including temporary compiler data. CoreCLR's allocated-byte counter measures managed heap traffic through shutdown. These allocation counters cover different lifetimes and heaps. Compare maximum RSS across processes for their overall memory demand.

For the CoreCLR counter-only control, run `profile.py` with `--counters-only --policies default no-r2r` and a fresh results path. It reads the same startup-hook counters with EventPipe disabled.

The [timing and phase tables](results/measurements.md) retain the separate units and scopes. The [input manifest](results/inputs.json) identifies the executables, application images, runtime configuration files and libraries. Raw [console trials](results/console.jsonl), [web trials](results/web.jsonl) and [diagnostic summaries](results/profiles.jsonl) support further comparisons.

The [framework validation receipt experiment](framework-receipt/README.md) measures which native metadata checks can be reused across fresh JIT processes.

The [combined-program verification and linking profile](combined-link/README.md) separates original-scope validation, typed verification and native selection on empty entry and compares framework verification reports across four applications.

The [read-only traversal experiment](read-only-validation/README.md) tests how borrowing type operands affects validation costs on empty entry, reflection and HTTP.

The [linked signature comparison](linked-signatures/README.md) measures the additional cost of building and discarding a function while checking its return projections, after the access and reference validators switched to borrowing.

The [dynamic-access comparison](dynamic-access/README.md) measures the reachable type-argument walk and total preparation with two JIT policies.

The [whole-preparation allocation profile](allocation-sites/README.md) attributes requested bytes and calls to release-binary sites, measures repeated resolution and compares framework growth with application demand.

The [stack-effect resolution experiment](signature-resolution/README.md) measures the cost of constructing a complete function for a verifier query that consumes one signature flag.

The [effective-signature experiment](argument-flow-signatures/README.md) compares borrowing with materializing the verifier’s argument-flow contract, using the stack-effect projection in both configurations.
