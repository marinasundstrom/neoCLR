# Warm shipping requests

The shipping quote workload exercises HTML, JSON and XML responses and a form POST that reads a PostgreSQL rate. On an Apple M1, a native stack sample of the release interpreter showed it repeatedly resolving callees and validating type operands in method bodies. Its bounded call-target cache could fill during startup and permanently exclude later calls. The interpreter now reclaims both target maps when they reach their shared budget. Named and constructed type checks use the module’s existing name-and-arity index when available.

## Request profile

A separate instrumented baseline interpreter recorded the Raven call stack every 509 guest instructions. On a warm form GET, 118 of 331 samples included request decoding and 101 included response encoding. On a shipment XML GET, 139 of 549 included request decoding and 125 included decimal division during conversion from grams. The quote POST also paid for PostgreSQL connection setup on each submission. These are instruction samples. They identify what the application executes, while the native profile identifies where interpreter CPU time goes.

A separate three-second native profile of the warmed development JIT host sampled its main thread 1,190 times. The most frequent top frames were native GC allocation (428 samples) and the GC's `validated_bases` pointer check (399). The four-route run completed all 400 requests. Measure allocation volume per route and the native heap lookup counters before choosing between reducing framework allocations and tuning the GC. These measurements apply to the JIT host used by the shipping sample.

## Paired interpreter measurements

Both processes served the same compiled shipping sample and used the same local PostgreSQL database. The baseline runtime was built from `10c4b2565`. Each round requested the form, JSON weight, XML shipment and a Swedish-destination quote for 2.5 kg, using new loopback connections. Two rounds warmed the servers. Nine measured rounds alternated which server ran first and checked for identical media types and response bytes. Timings are medians in milliseconds. Process CPU excludes the client and database. Wall time includes host contention.

| Route | Wall before | Wall after | Server CPU before | Server CPU after |
| --- | ---: | ---: | ---: | ---: |
| GET / | 423 | 374 | 380 | 360 |
| GET /api/weight?grams=1250 (JSON) | 678 | 568 | 560 | 510 |
| GET /api/shipment?grams=1250 (XML) | 664 | 679 | 610 | 580 |
| POST /quote | 1485 | 1268 | 1300 | 1000 |

The quote POST showed the largest CPU reduction. XML used less interpreter CPU but had a slightly higher median wall time. Request decoding and response encoding remain candidates for separate profiling.

## Paired JIT measurements

The original and refactored apps ran in separate processes with the same JIT compiler, native host and framework libraries. Each used a reflection manifest generated from its own assembly. The call-target cache is interpreter-specific. The paired test checked the response bytes and media type for every request and measured 15 warm rounds.

| Route | Original median (ms) | Refactored median (ms) |
| --- | ---: | ---: |
| Form GET | 6.76 | 6.99 |
| Weight JSON | 9.99 | 10.15 |
| Shipment XML | 12.13 | 12.27 |
| Quote POST | 24.38 | 25.07 |

A separate comparison on both engines checked English and Swedish responses, including invalid weights and unknown destinations. Status, content type and body matched in all twelve cases per engine.

## Concurrency

Start a dedicated instance with the sample's seeded rates, then run `python3 samples/web/shipping/benchmark.py PORT --rounds 8 --clients 1 4`. The client checks status, media type and a payload marker. It reports successful requests per second, p50 and nearest-rank p95 for successful responses, and errors by route. At eight requests per route, p95 is the slowest observed success. Each client issues its next request after its previous one completes.

| Engine | One client, successes | Successful req/s | Four clients, successes | Successful req/s |
| --- | ---: | ---: | ---: | ---: |
| Baseline interpreter | 32/32 | 1.54 | 28/32 | 1.18 |
| Updated interpreter | 32/32 | 1.70 | 30/32 | 1.52 |
| JIT, refactored sample | 32/32 | 66.37 | 32/32 | 61.01 |

Every failed response in these runs was a quote POST returning 503. With four clients, the updated interpreter’s median successful POST took 6.81 s. A separate diagnostic instance recorded both a PostgreSQL send timeout and a PostgreSQL startup timeout. To distinguish socket readiness, scheduling delays and connection setup costs, instrument those boundaries before changing the database timeout or introducing pooling.

In a separate progress check on each engine, one connection sent all but the final header terminator. A second connection completed a form GET before the first finished sending its headers. Both received the complete 200 response. This establishes progress across connections. It does not measure simultaneous execution of CPU-bound handlers.

## AOT and native host policy

The standalone macOS ARM64 executable used the refactored shipping assembly, the same library modules and its generated reflection roots. Closed-world compilation used the HTTP bindings and took about 18 minutes to emit the object. All three builds below linked **that same object** to the source HTTP host. The HTTP build recipe uses stress collection by default. The development JIT bundle used paced collection. Record these settings alongside the engine name when comparing results.

| AOT host | One client, successes | Successful req/s | Four clients, successes | Successful req/s |
| --- | ---: | ---: | ---: | ---: |
| Stress collection, 1 MiB heap | 32/32 | 0.99 | 27/32 | 0.48 |
| Stress collection, 8 MiB heap | 32/32 | 0.98 | 32/32 | 0.96 |
| Paced collection, 1 MiB heap | 32/32 | 25.91 | 32/32 | 33.30 |

The five failures were quote POSTs returning HTTP 503. On the 1 MiB stress build, the collector and its conditional collection entry point accounted for 1,056 of 1,143 main-thread samples. The stress host runs a collection at each complete root snapshot. For the paced row we added `-DNEOCLR_GC_PACED` to the host compile/link command from `scripts/build-native-project.py`, keeping its 1 MiB heap and 65,536-byte array limit. The existing paced path checks the collection budget at those boundaries. Increasing the heap alone left sequential throughput near one request per second.

With one client, the paced AOT medians were 13.93 ms for the form, 17.77 ms for weight JSON, 26.07 ms for shipment XML and 56.65 ms for the quote POST. Warm-process results exclude compilation and launch. In three fresh launches per executable, median time from process creation to the listening message was 809 ms with the 1 MiB stress host and 67 ms with the 1 MiB paced host. These launches used warm filesystem caches.

The 1 MiB stress and paced executables each matched the JIT in the twelve English and Swedish response checks. The stress executable also served a complete request while another connection was sending its headers. Use matched collection policies in a published engine comparison and retain stress runs for correctness testing.

## Comparing frameworks

The repository already has [matched lower-level HTTP workloads](../../../benchmarks/http-server/compare-platforms.py) and a [description of the Kestrel, Go and Node comparison](../../../website/content/benchmarks/http-comparison/index.md). For a website update, rerun the same payloads, connection policy, hardware and client for every implementation, rotating the order over several rounds on a quiet machine. Record runtime versions, response checks, throughput, latency distributions and startup separately. Add a concurrency sweep as a new series and retain the single-client series for historical comparison.

For a standard external scenario, start with JSON serialization and then the single database query. The [TechEmpower workload specifications](https://github.com/TechEmpower/FrameworkBenchmarks/wiki/Project-Information-Framework-Tests-Overview) define payloads and transport expectations. Their plaintext test uses pipelining, and their JSON test exercises keep-alive. The shipping benchmark opens a fresh connection per request. A future shipping comparison also needs the same database, connection-pooling policy, localization, serialization and response validation in both applications.
