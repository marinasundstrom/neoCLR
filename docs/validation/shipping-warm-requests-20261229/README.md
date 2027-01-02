# Warm shipping requests

The shipping quote workload exercises HTML, JSON and XML responses and a form POST that reads a PostgreSQL rate. On an Apple M1, a native stack sample of the release interpreter showed it repeatedly resolving callees and validating type operands in method bodies. Its bounded call-target cache could fill during startup and permanently exclude later calls. The interpreter now reclaims both target maps when they reach their shared budget. Named and constructed type checks use the module’s existing name-and-arity index when available.

For the sequence of changes from Field Notes through shipping startup, see the [runtime optimization history](runtime-optimization-history.md).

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

Start a dedicated instance with the sample's seeded rates, then run `python3 samples/web/shipping/scripts/benchmark.py PORT --rounds 8 --clients 1 4`. The client checks status, media type and a payload marker. It reports successful requests per second, p50 and nearest-rank p95 for successful responses, and errors by route. At eight requests per route, p95 is the slowest observed success. Each client issues its next request after its previous one completes.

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

## PostgreSQL connection setup and scheduling

A private loopback proxy timestamped PostgreSQL startup, ReadyForQuery, Parse and Sync while four clients exercised the shipping app. It forwarded the protocol payloads unchanged. PostgreSQL typically acknowledged startup and the query within milliseconds. On the baseline interpreter, seconds could elapse between accepting the connection and the app sending startup, and again between ReadyForQuery and the app sending Parse. Some connections closed before any query reached PostgreSQL. Guest sampling also found byte-by-byte list construction in the frame and string readers.

The provider now reads complete frames directly from the receive buffer, assembles partial frames across reads, and writes the five extended-query messages into one output array. Each database instance reuses its validated startup bytes. The socket operations still use a single five-second budget per Open or Execute in this sample.

Packet changes alone left four failed POSTs in an eight-round interpreter run. The provider previously opted into the retained runtime-await bridge for every nested protocol operation. Building it with ordinary task state machines lets it return to its caller at a pending socket await and resume through the task queue. In an exploratory twenty-round run, the baseline returned 19 quote failures and the updated interpreter returned all 20 quotes. Successful responses could still take seconds while competing requests ran on the same owner.

In a second paired run (eight rounds, four clients, two warmup rounds excluded), the interpreter served 30/32 requests before and 32/32 after. The successful quote median went from 8.05 s to 5.31 s. The proxy saw the following stages, in milliseconds. Failed sessions that never reached a stage have no timing for that stage.

| Wire interval | Before median / max | After median / max |
| --- | ---: | ---: |
| Accepted to startup packet | 107 / 3571 | 99 / 576 |
| Startup packet to server ready | 4 / 33 | 4 / 5 |
| Server ready to query Parse | 3110 / 5398 | 3203 / 6505 |
| Query Sync to server ready | 2 / 4 | 2.5 / 3 |

The time between server ready and Parse includes application scheduling, decoding and command construction. It spans two provider operations and can exceed either individual deadline. Improving connection startup did not eliminate that delay.

A separate interpreter comparison connected directly to PostgreSQL, bypassing the wire observer. With four clients and twelve rounds, quote failures fell from 6/12 to 0/12. The median successful quote took 9.04 s before and 6.13 s after.

For an interactive comparison, a single local client submitted the same quote to private interpreter and JIT instances with the updated provider. Seven warmed POSTs per engine produced medians of 1092 ms and 25.8 ms respectively. The form returned 120.00 SEK on both. A separate path check alternated localhost and a public tunnel from the same machine, opening a fresh HTTP connection each time. Five warm POSTs per path gave medians of 1919 ms locally and 2228 ms through the tunnel for the previous interpreter build, then 25 ms locally and 98 ms through the same tunnel for the updated JIT build. Those public-instance figures include the provider change as well as the change of engine.

### Matched engine comparison

The final comparison used the repository shipping benchmark, four clients, twelve rounds, separate private listeners and the same database observer. Each run checked 12 responses per route. Medians below include successful quotes only. Both AOT hosts used the same 1 MiB heap and differ in collection policy.

| Engine / host | Successful quotes before → after | Median quote before → after | All successful requests/s before → after |
| --- | ---: | ---: | ---: |
| Interpreter | 10/12 → 12/12 | 6871 → 4761 ms | 1.76 → 1.79 |
| JIT | 12/12 → 12/12 | 177 → 117 ms | 52.80 → 67.80 |
| AOT, stress collection | 12/12 → 12/12 | 10171 → 6915 ms | 0.98 → 1.16 |
| AOT, paced collection | 12/12 → 12/12 | 171 → 134 ms | 55.99 → 51.49 |

The stress AOT baseline timed out on 4/12 quotes in an earlier run. The updated provider completed all 48 checked responses in each engine configuration in the final run. Paced AOT had a lower quote median but a lower overall throughput and higher quote p95 (199 → 271 ms). These short runs establish behavior under the sample workload and give approximate latency. They do not establish a general throughput gain.

## Four simultaneous quote POSTs with direct frame decoding

This comparison isolates the [five-byte PostgreSQL header change](../../../benchmarks/postgresql/README.md#direct-five-byte-header). Each client submitted `country=SE&weight=2.5` to `POST /quote` with English formatting and a fresh loopback HTTP connection. A successful response had to contain the rendered **SEK 120.00** quote and have the HTML media type. Every POST opened a database session, queried the seeded rate on local PostgreSQL and rendered the response. Both versions used the same five-second database operation deadlines. The client timeout was 60 seconds.

The two providers came from `633756682` and `73e851c51`. They served the same private application assembly, which logged the transport cause on failure. Four clients started each wave at a barrier. Each block contained two waves after two excluded sequential warmup POSTs. Four blocks per version alternated the measurement order, giving 32 measured POSTs per engine and decoder. Latency runs excluded compilation and used a direct database connection. The shared app and public tunnel took no benchmark traffic.

| Engine | Median before → after | p95 before → after | Timeouts before → after |
| --- | ---: | ---: | ---: |
| Interpreter | 1879.80 → 1792.81 ms | 4159.42 → 2635.90 ms | 0/32 → 0/32 |
| JIT | 72.15 → 74.20 ms | 84.32 → 86.26 ms | 0/32 → 0/32 |
| AOT, paced collection | 71.13 → 71.76 ms | 81.38 → 87.56 ms | 0/32 → 0/32 |

All 192 measured POSTs returned HTTP 200 and the expected quote. There were no database deadline failures, client timeouts or other request errors. The p95 is the nearest-rank percentile across 32 individual requests per cell. Each AOT executable used the same paced collector and 1 MiB heap. The JIT instances stayed warm across blocks. Interpreter and AOT blocks started fresh processes. Background load on this development machine was uncontrolled.

The interpreter median fell 4.6%, but each provider won two of four paired blocks. The slowest baseline block had a median of 3117 ms, compared with 1684–1906 ms for the other three. Treat the interpreter tail difference cautiously. Native medians stayed within 3% of their baselines. This run confirms the allocation saving can coexist with essentially unchanged end-to-end native latency. It does not establish a repeatable quote speedup or a change in timeout rate. The [individual requests](quote-header-runs.json) include block order, warmups, statuses, transport errors and binary fingerprints.

## Where a four-client quote POST spends its time

The private interpreter instance served the instrumented shipping assembly and direct-header PostgreSQL provider on loopback. The matching JIT run was paused during compilation, before any stage measurements. The [profiling patch](quote-stage-probes.patch) can be applied to a separate checkout to reproduce the stage boundaries. Each successful quote returned seven timestamps in one diagnostic header. A request-local `Stopwatch` started on entry to `Calculate`. It recorded the call and return of the awaited `database.Open()` and `connection.Execute(statement)`, the start of `views.Quote`, the start of template substitution in `Page`, and the return of the finished page. Header construction followed the last timestamp. The sample and public instance were unchanged.

After two sequential warmups and a four-client warmup, the interpreter served four sequential control POSTs and eight measured waves of four simultaneous POSTs. Timing started at the client immediately before sending the request and ended after reading the complete HTML body. The checks required HTML, HTTP 200 and the rendered SEK 120.00 quote. The sample used the seeded PostgreSQL rate and five-second operation deadlines. The server and client used monotonic clocks for elapsed time.

Connection and query times include the wait to resume the request on the runtime. HTML time includes currency formatting, localization, escaping and template substitution. Other handler time includes reading the form, validating inputs, creating parameters, mapping the row and disposing the session. Subtracting elapsed handler time from client latency gives the time outside the handler, including request dispatch, response preparation, the diagnostic header and transport.

All 32 concurrent POSTs returned the expected quote. Mean client latency was 1768 ms. Of that, 565 ms was inside Open, 171 ms inside Execute, 15 ms in HTML rendering, 104 ms in other handler work and 912 ms outside the timed handler. With one client the mean Open, Execute and HTML times were 62, 43 and 15 ms. Awaited intervals include time waiting for the runtime to resume each request.

An independent interpreter run measured a mean of 633 ms before handler entry and 384 ms after rendering. A loopback PostgreSQL observer recorded 12 sessions: median startup packet to first ReadyForQuery was 3.3 ms and query Sync to ReadyForQuery was 2.5 ms. In a separate diagnostic run, 2,053 of 9,066 guest instruction samples included HTTP request decoding and 1,623 included response encoding. The timing header adds work to response encoding. The [raw observations](quote-stage-profile.json) preserve the interpreter measurements. Resume with the same stage probes on the JIT to quantify the per-stage engine gap.
