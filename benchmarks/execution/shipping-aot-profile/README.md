# Shipping AOT publish and request costs

This experiment profiles the Israeli Hebrew Shipping build on an Apple M1 with macOS ARM64. It compares three operations: compiling the deployed application to native code, repeating that publish with a saved object, and serving a quote. The compiler and runtime identities, ordered input digests, code generation flags, artifact hashes and phase timings are in [publish.json](publish.json).

For the host-policy comparison under sustained quote traffic, see [macOS ARM64](paced-gc.md), [Linux x64 with PostgreSQL in Compose](linux-paced-gc.md) and [Windows x64](windows-paced-gc.md).

For default JIT latency, memory and the eight-client array-limit result, see the [matched macOS quote comparison](jit-quote-macos.md).

For a smaller workload with matching HTTP and database behavior, see the [two-route neoCLR and .NET native publish comparison](two-route/README.md).

## Where compilation spent its time

The original publish recorded 419.10 s inside the closed-world native compiler. Repeating that command with per-body timing took 455.85 s. The rerun wrote the same selection report and produced an object of the same size, although its object hash differed. Per-method numbers below are measurements of the rerun. They cannot retroactively apportion the original 419.10 s.

The sequential lowering loop processed 13,549 bodies in 174.06 s (38.2% of compiler wall time). The other 281.79 s fell outside the body timers. The first body finished about 280 s after launch and took 0.005 s itself. Two one-second CPU samples during preparation encountered dispatch target selection inside `select_validated_inventory` and type assignability inside reflection metadata `bind_queries`. The samples identify work to time separately in a subsequent cold-build profile.

| Individual body | Seconds |
| --- | ---: |
| `System.Web.Dom.HtmlElementFactory.Typed` | 6.57 |
| `neoCLR.Runtime.InvokeFunction` | 2.95 |
| `System.Globalization.CalendarNames` static initializer | 2.73 |
| `neoCLR.Runtime.InvokeFunctionCheck` | 1.31 |
| `System.Globalization.CalendarNames.Month` | 1.08 |

The ten slowest bodies totaled 19.09 s. It took 299 bodies to account for half the measured method time. Shipping itself accounted for 3.69 s across 221 bodies, including specializations. Grouping by original definition makes the cost of repeatedly lowering generic methods visible.

| Source definition or generated family | Bodies | Seconds |
| --- | ---: | ---: |
| Runtime-generated function metadata snapshots | 255 | 36.94 |
| `Array<T>.GetIterator` | 95 | 8.27 |
| `ArrayList<T>.GetIterator` | 84 | 7.11 |
| `CollectionAdapters.SequenceGet` | 64 | 4.63 |
| `CollectionAdapters.SequenceCount` | 64 | 3.96 |

To replay the method probe, apply [the timing patch](method-timer.patch) with `git apply --unidiff-zero` at commit `c817cd863`, build `neoclr-codegen` in release mode and rerun the recorded native-compilation command with a separate output object. Each stderr row beginning with `METHOD` gives the compiled index, linked instruction count, elapsed nanoseconds, and linked name. The timer begins before allocating the method context and ends after lowering and backend definition, including early exits for replacement bodies. Use the compiled index to join the compiler's JSON function inventory, and the original definition's module and index to group specializations. Additional generated bodies retain their linked names. [All method timings, sorted by elapsed time (CSV, gzip)](methods.csv.gz)

## Before the first method body

Two fresh release-compiler processes replayed the original Shipping invocation on the same Mac, with the same ordered inputs, target and reflection roots recorded in [the publish manifest](publish.json). They stopped immediately before allocating the first method’s lowering context. The first run took 298.69 s and the second took 277.40 s inside the compiler, compared with about 280 s to the first completed body in the earlier method profile. Timing starts at compiler entry, after OS launch. The two runs were sequential with warm filesystem caches.

| Non-overlapping phase | Run 1 (s) | Run 2 (s) | Share of combined time |
| --- | ---: | ---: | ---: |
| Generic specialization | 90.01 | 80.82 | 29.7% |
| Reflection query binding | 59.77 | 57.95 | 20.4% |
| Dispatch-target selection | 47.19 | 42.31 | 15.5% |
| Backend setup before lowering the first body | 57.31 | 58.75 | 20.1% |
| Remaining inventory selection, including validation | 18.44 | 17.16 | 6.2% |
| Retention and reflection snapshot preparation | 16.87 | 12.43 | 5.1% |
| Input verification | 5.47 | 4.20 | 1.7% |
| Remaining compiler and linker setup | 3.64 | 3.79 | 1.3% |

Dispatch-target selection averaged **44.75 s** across 288,948 calls to `selection::dispatch_targets` per run. All observed calls occurred inside the two inventory selections. The count includes calls that return immediately. Inventory selection as a whole averaged 62.55 s.

Reflection query binding averaged **58.86 s** in one call to `reflection_metadata::bind_queries` per run. Its ordered source/target loop tested 3,753 × 3,753 type pairs for `ReflectionAssignable`. That loop averaged 56.02 s (95.2% of binding). Shipping did not enter the separate subclass-pair loop. Reflection binding and dispatch-target selection together accounted for 103.61 s, or 36.0% of preparation.

Generic specialization ran twice per process. Its measured time exceeds either of the two originally sampled routines. Backend setup includes constructing the value profile and preparing control-flow and GC information before the per-method loop.

The probe uses nested monotonic wall-clock timers on the compiler thread. Inclusive time contains instrumented descendants. Exclusive time subtracts them, and all exclusive rows sum to the compiler-entry-to-first-body interval. To reproduce, apply [the preparation timer patch](preparation-timer.patch) with `git apply --unidiff-zero` at `c817cd863`, build the release compiler, and repeat the recorded native-compilation command in a fresh process. The probe prints call counts and nanoseconds and exits before emitting an object. [Raw scope timings for both runs](preparation-scopes.csv)

## What an unchanged publish can reuse

A one-run replay supplied the original object and selection report to the normal publish driver for the **same managed inputs**. It checked the compiler digest, ordered arguments, assembly and dependency digests, runtime seed, reflection roots, and cached output digests on this machine. It redirected the object into a fresh output directory and returned the saved report. The driver still rebuilt or checked the native libraries, compiled and linked the host, and verified the executable. The timer began with the managed assembly and resolved reflection roots already available.

| Measurement | Original | Repeat with object reuse |
| --- | ---: | ---: |
| Native compiler invocation or cache-hit substitute | 419.10 s | 2.52 s |
| Host compilation and linking | 1.80 s | 2.43 s |

The repeat publish took **11.38 s end to end**. Replaying both compiler outputs saved **416.58 s (99.4%)** in that phase. Its object and executable were byte-identical to the original artifacts. The republished executable served the Hebrew form and a 120.00 SEK quote on a private listener. This experiment measured an exact-input cache hit. The production publisher still recompiles. Reuse across changed assemblies or reflection roots needs a separate invalidation experiment.

## AOT and JIT request latency

Four fresh processes per engine used the deployed AOT image (standard HTTP host, 16 MiB heap) or the deployed SDK’s default JIT. Each used the same managed application, HTML files, local PostgreSQL rates and loopback HTTP request. Each POST submitted 2.5 kg to Sweden with the pound price unit and `Accept-Language: he-IL`. All 80 responses had the same body digest and contained the expected Hebrew markup and price. These measurements cover the complete request including database access.

| Median elapsed time | AOT | Default JIT |
| --- | ---: | ---: |
| Launch to listening | 3,249.6 ms | 9,282.4 ms |
| First quote POST | 1,379.3 ms | 757.0 ms |
| Warm quote POST | 1,315.3 ms | 749.3 ms |

The sequence was AOT, JIT, JIT, AOT, JIT, AOT, AOT, JIT, with one active benchmark process at a time after the publish finished. Each launch measured time to the listener announcement (polled every 5 ms), the first POST, two warm-up requests, and seven timed warm requests on fresh connections. The warm median pools 28 measurements per engine. Processes started with warm filesystem and database caches. The host and GC configurations are part of the measured deployments. These runs do not isolate the effect of code generation on request throughput. [Individual launch and request timings](requests.csv)

## Reusing the metadata index for reflection queries

At `003e69587`, the native compiler enumerated closed type pairs with ordinary metadata lookups. The specialization and dispatch phases already used the runtime’s scoped metadata index. In the proposed change, reflection relationship binding enters the same read-only scope for the duration of a relationship query. The index narrows type lookups by name and can reuse successful interface closures. The pair order, semantic predicates and emitted row order stay the same.

A release-mode macOS ARM64 probe replayed the compiler arguments above after checking the fingerprints of the managed inputs and reflection roots. In one process it constructed the complete ordered relationship rows four times against the same immutable source module. Each indexed pass created and dropped its own index inside the timed interval. Each pass after the first compared its entire result with the first pass.

| Pass in execution order | Metadata lookup | Elapsed seconds |
| --- | --- | ---: |
| 1 | Ordinary | 68.61 |
| 2 | Scoped index | 22.36 |
| 3 | Scoped index | 24.41 |
| 4 | Ordinary | 129.39 |

Each pass evaluated 14,085,009 pairs across 3,753 types. All sets of ordered rows agreed, with 10,944 retained nonidentity edges. Shipping exercised the assignability query. The separate subclass query is covered by the binder tests. The wide spread between the two controls limits the precision of the estimated saving. The probe stopped after comparing rows, before native code emission. A complete publish comparison is still needed to quantify end-to-end benefit.

## Full macOS ARM64 publish qualification

Four fresh publishes on an Apple M1 used the same prebuilt Shipping assembly, ordered dependencies, reflection roots, 16 MiB HTTP heap and macOS HTTP profile. The release compilers differed in reflection lookup policy. The timer covered the publish driver from staging the managed assembly to installing the final native executable, including native method compilation, host compilation and linking, dependency checks and report writing. Each run used a new output directory and generated a fresh object. Installed native support libraries could be reused by the normal build. Building the compilers and testing the resulting servers were outside the interval.

| Order | Lookup | Full publish elapsed | Process-tree CPU | Native compiler elapsed |
| --- | --- | ---: | ---: | ---: |
| 1 | Control | 1,178.81 s | 737.74 s | 1,161.58 s |
| 2 | Indexed | 847.42 s | 609.58 s | 836.28 s |
| 3 | Indexed | 620.89 s | 516.96 s | 614.47 s |
| 4 | Control | 526.53 s | 473.19 s | 519.16 s |

The first pair saved 331.39 seconds elapsed and 128.16 seconds of CPU. The reverse-order comparison cost an additional 94.36 seconds elapsed and 43.78 seconds of CPU with indexing. The mean favored indexing by 118.51 seconds elapsed (13.9%), but all four publishes got faster in run order on the shared machine. These results establish a repeatable saving inside relationship binding only. Keep the candidate separate pending a consistent full-publish result under more stable conditions.

All 159 other recorded publish inputs matched. All four compilers emitted identical selection reports. Every executable was 100,414,744 bytes and returned the same complete Hebrew quote response (HTTP 200, 120.00 SEK for 2.5 kg to Sweden) from its own loopback listener against PostgreSQL. [Per-run phases, compiler fingerprints and response digests](full-publish.json)

### ASP.NET Core reference point

After the four neoCLR runs, a clean copy of the repository’s [ASP.NET Core quote handler](../../../docs/validation/shipping-warm-requests-20261229/coreclr-quote/Program.cs) was published on the same Mac with SDK 11.0.100, runtime 11.0.0 and Npgsql 10.0.3. The only application edit let the benchmark supply an unused loopback address at launch. Restore was timed separately. The following publish started with restored packages and no application build output:

```sh
dotnet publish Quote.csproj --no-restore -c Release -r osx-arm64 \
  -p:PublishAot=true -p:RuntimeFrameworkVersion=11.0.0 --disable-build-servers
```

Restore took 29.85 s and the managed build plus native publish took **27.92 s**. The resulting ARM64 executable was 19,134,552 bytes, excluding debug symbols. The native tools reported debug-information warnings. The executable queried the same local PostgreSQL database for the same destination and weight and returned HTTP 200 with `<p>120.00 SEK</p>`.

This is a two-route form and database application. Shipping additionally includes its localized HTML, application services and other endpoints. The comparison gives an observed publish time for a working native web and database app. It does not isolate a compiler speed ratio. A comparison of the compiler architectures would also need matched feature sets, repeated clean publishes and measurements of dependency analysis, code generation and linking on both sides. [ASP.NET Core native publishing](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/native-aot?view=aspnetcore-11.0)
