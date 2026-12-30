# Shipping startup with pass-local implementation lookup

**Keep direct implementation lookup on main.** The cached configuration lost fixed-point CPU in the first pair and saved it in the reverse pair on each JIT. The hit rate and per-pass memory release were identical throughout. This shipping qualification does not reproduce the consistent dispatch savings seen in the earlier [link-only comparison](../README.md).

## Measurements

| Run | JIT | Lookup | Dispatch CPU (s) | Whole-link CPU / elapsed (s) | Listener / page / quote elapsed (s) | Peak RSS (MiB) |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 1 | lazy | direct | 60.94 | 226.73 / 250.13 | 346.87 / 356.79 / 361.24 | 2268 |
| 2 | lazy | cached | 68.85 | 233.49 / 266.34 | 381.00 / 390.42 / 394.98 | 1338 |
| 3 | eager | cached | 62.57 | 238.90 / 267.56 | 542.43 / 542.46 / 542.51 | 1335 |
| 4 | eager | direct | 56.36 | 227.01 / 261.40 | 461.01 / 461.03 / 461.08 | 2740 |
| 5 | eager | direct | 39.01 | 167.90 / 169.79 | 352.75 / 352.77 / 352.81 | 2817 |
| 6 | eager | cached | 33.75 | 171.90 / 183.97 | 415.77 / 415.80 / 415.85 | 2195 |
| 7 | lazy | cached | 44.11 | 202.04 / 216.81 | 321.02 / 332.58 / 337.44 | 1972 |
| 8 | lazy | direct | 55.20 | 214.68 / 225.01 | 355.89 / 366.61 / 371.48 | 1639 |

Each pair below gives **direct minus cached**, in seconds. A positive value means the cached run used less CPU or reached the milestone sooner. Runs 1–4 and 5–8 reverse order. Raw measurements include cumulative process CPU and resident memory at the listener, page and quote.

| Pair | Dispatch CPU | Whole-link CPU | Listener elapsed | First page elapsed | First quote elapsed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Lazy 1 | -7.90 | -6.76 | -34.12 | -33.63 | -33.74 |
| Lazy 2 | +11.09 | +12.64 | +34.87 | +34.03 | +34.04 |
| Eager 1 | -6.21 | -11.88 | -81.43 | -81.43 | -81.43 |
| Eager 2 | +5.26 | -4.01 | -63.02 | -63.03 | -63.04 |

## Cold launch compared with earlier shipping measurements

With the production direct selector, launch to the first verified page took 5m 57s and 6m 07s on LazyJIT, and 5m 53s and 7m 41s on EagerJIT. An early authenticated shipping run took 19m 16s on lazy and 20m 53s on eager. Those historical observations use the same user-visible milestone, across different revisions and machine conditions. The paired comparisons above isolate the current candidate more closely. [Optimization history](../../runtime-optimization-history.md)

### Fresh production LazyJIT check, December 30

A local release build of `786bddd45` reached the listener at **10m 29.5s**, returned the first English parcel quote page at **10m 45.7s**, and returned the first PostgreSQL quote at **10m 54.4s**. A POST of 2.5 kg to Sweden produced SEK 120.00. All three times start at process launch. This single fresh-process run used a private loopback port and the production verifier. Of the 26 fingerprinted inputs, only `Neo.Units.dll` differed from the earlier qualification. Earlier production LazyJIT pages took 5m 57s and 6m 07s on the same workload. The runs span different builds and host conditions; this comparison does not isolate a cause for the longer launch. [Measurements and fingerprints](production-lazy-20261230.json)

The [matched-input follow-up](../../startup-consolidation/README.md) compares the graphs and separates elapsed time from process CPU.

## Memory and correctness

Every cached pass returned 45,317 previously resolved methods and 28,274 missing Object overrides from 80,160 searches (91.8% hits). The map retained 6,569 entries and reported capacity for 7,168. Dropping it at the end of selection freed exactly one allocation of 270,344 requested bytes in every pass. The keys and values contain only inline row indices. This measures the table’s final allocation, excluding temporary overlap while it grows and allocator rounding. The direct configuration freed zero table bytes. Process peak RSS ranged from 1639 to 2817 MiB in direct trials and 1335 to 2195 MiB in cached trials.

All eight processes returned the English parcel quote form over loopback and an HTTP 200 HTML quote of SEK 120.00 for 2.5 kg to Sweden. The local PostgreSQL rate was SEK 48.00/kg. Four separate serialization checks, one per JIT and lookup policy, reproduced the historical 119,800,075-byte linked module and report. The output files compared byte for byte, including ordered dispatch arrays. The SHA-256 of the six ordered dispatch tables, serialized with sorted object keys, was `5cec0afae45e7f54152a325d823daa1f795f0429927b1d544f3ecd130736ce37`. [Measurements, binary and assembly fingerprints](results.json)

## Method

One macOS ARM64 release executable toggled only lookup reuse. The probe counted attempts and positive and negative hits and timed both selection loops with the macOS process CPU clock and a monotonic elapsed clock. Whole-link time starts at CLI entry and ends when the final linked module and report exist in memory, before native code generation. The parent timestamps launch, observes the listener line, then checks the page and POST on fresh local HTTP connections. Each subprocess exits after its first verified quote. The macOS child resource record supplies peak RSS. Serialization checks run separately from timed HTTP launches.

The table is scoped to the immutable expanded module in a single fixed-point pass. The selector checks current eligibility before consulting it. The suite covers a receiver arriving after another receiver has been cached, original declaration order, missing overrides and propagation of a newly encountered invalid implementation. The [preceding link audit](../README.md) independently repeated every reused lookup.

## Candidates for a shorter launch

An unchanged development restart offers the largest measured opportunity. The production selector’s four runs spent 168–227 CPU seconds from process entry through linking. A private, versioned cache of the verified linked module and execution-relevant binding and dispatch data could benefit both engines. Key the entry by all assembly contents, runtime and linker version, target, retention roots and host bindings. Test an empty cache, an unchanged restart and a restart after an assembly or binding changes. Compare restore cost and disk use with a fresh link. The combined 114 MiB verification artifact includes diagnostic report data; it is a comparison format, not a prescribed cache layout. Java’s class-data sharing archives illustrate how runtimes reuse prepared metadata across launches. [Java class-data sharing](https://docs.oracle.com/en/java/javase/24/vm/class-data-sharing.html)

There is also a concrete JIT-only measurement to make. On the two production LazyJIT controls, the interval from link completion to the first page was 107–142 seconds. It includes managed initialization. On a first call the resolver waits for a compiler worker; the worker lowers the method, validates imports, generates machine code, checks the frame and finalizes definitions before publishing the entry. Measure exclusive worker CPU and caller wait separately, avoiding double counting. Count import declarations visited and host symbol resolutions. The current validator walks declared functions on each cold compilation. Preserve validation before any dependent method can execute. [Lazy publication path](../../../../../runtime/codegen/src/jit_lazy.rs) · [Import validation](../../../../../runtime/codegen/src/jit.rs)

For a first launch with no saved profile, compare LazyJIT’s current Cranelift speed setting with a quick initial compilation setting. Measure compiler CPU and warmed quote throughput. An earlier shipping run spent 9.45 seconds of Cranelift CPU through listener readiness. That gives the compiler-only experiment a much smaller budget than linking. .NET uses a quick first tier and can promote frequently executed methods in the background. Replacing already-published neoCLR bodies would require separate qualification of call targets, active frames and GC maps. [Shipping compilation milestones](../../jit-compilation.md) · [.NET tiered compilation](https://learn.microsoft.com/en-us/dotnet/core/runtime-config/compilation)

A narrower heuristic for first-request latency is to record the methods demanded between listener readiness and the first page. On a subsequent launch, a single low-priority worker could prepare a small prefix of that profile once the listener opens, yielding to foreground demand. Compare immediate requests with requests arriving after idle time. Count methods compiled but never called and check CPU contention. Earlier measurements reached only 2,901 compiled methods after 100 requests from a selected set of 12,867. That favors measured first-use order over speculation across every reachable callee. These are proposed experiments. [.NET profile-guided startup compilation](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.profileoptimization)

The author proposed roughly a second for a shipping-sized application. Use process launch to the first correct HTTP page as the target and report the first database quote separately. Track unchanged restart, a handler-only edit and clean first launch independently. Our smaller ASP.NET Core reference reached a median first page in 178 ms with ReadyToRun and tiering enabled and 916 ms with both disabled. Also report build-to-page time when moving preparation into a build. A persistent whole-app result can improve the unchanged restart. Fast edits and clean launches also need reusable framework preparation or more demand-driven linking, with correct invalidation of affected dispatch relationships. [CoreCLR workload and measurements](../../jit-default.md#coreclr-reference-workload)

## Regression suites

The uninstrumented candidate passed 11 selector and 34 specialization tests. Two manual timing probes were ignored. The native linking suite passed 230 of 233 tests. Three grapheme fixtures failed at the host Clang link step because the native text archive referenced the unresolved Rust symbol `_rust_eh_personality`. Running those same three fixtures with the unmodified direct binary reproduced all three failures. The new [late-receiver regression](late-receiver.patch) checks the selected order when an earlier-declared receiver becomes eligible later, then compares the exact error with direct lookup on two attempts to resolve a missing implementation.

## Reproduction

At [the measured revision](https://github.com/marinasundstrom/neoCLR/commit/c5e569b35355870778c454e9717b19b658e9e857), apply [the candidate](../candidate.patch), [the late-receiver regression](late-receiver.patch) and [the qualification-only probe](measure.patch) in order with `git apply --unidiff-zero`, build `neoclr-codegen` in release mode, and provision the [local shipping app and database](../../../../../samples/web/shipping/README.md). Run [the harness](qualify.py) from a shell with the sample’s demo configuration:

```sh
python3 qualify.py --binary /path/to/neoclr-codegen --arguments /path/to/shipping-arguments \
  --cwd /path/to/prepared/shipping --out /path/to/new/results \
  --reference ../../fixed-point-dispatch/results.json
```
