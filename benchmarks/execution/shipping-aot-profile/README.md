# Shipping AOT publish and request costs

This experiment profiles the Israeli Hebrew Shipping build on an Apple M1 with macOS ARM64. It compares three operations: compiling the deployed application to native code, repeating that publish with a saved object, and serving a quote. The compiler and runtime identities, ordered input digests, code generation flags, artifact hashes and phase timings are in [publish.json](publish.json).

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
