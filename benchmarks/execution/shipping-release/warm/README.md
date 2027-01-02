# Warm Shipping quote CPU profile

Shipping can have several requests in flight. Its Web application starts 16 HTTP lanes, each of which can await socket or handler work. Managed continuations in one ordinary Shipping invocation share a cooperative execution thread. Once the thread is busy computing the quote, accepting more requests lets them queue but adds no CPU capacity. [Application entry](../../../../samples/web/shipping/src/Main.rvn) · [HTTP serving lanes](../../../../runtime/System.Web/src/System.Web/System/Web/Http/HttpServer.rvn) · [Managed dispatch](../../../../src/vm.rs)

## Linux x64

The workload verified the complete English quote page for a 2.5 kg parcel to Sweden, including **SEK 120.00**. All processes used the [frozen inputs](../jit-qualification-x64.md) and a private PostgreSQL server on loopback. After eight warm-up requests, each process handled 24 quotes at one, eight, eight and one concurrent clients. The runner launched native, baseline JIT, candidate JIT, candidate JIT and baseline JIT serially. The table gives means of the individual window medians and rates. CPU per quote is server thread CPU divided by completed requests.

| Engine | Clients | Median latency | Quotes/s | Server CPU per quote |
| --- | ---: | ---: | ---: | ---: |
| Native | 1 | 26 ms | 37.62 | 26 ms |
| Native | 8 | 276 ms | 27.84 | 36 ms |
| Baseline JIT | 1 | 687 ms | 1.45 | 689 ms |
| Baseline JIT | 8 | 5.59 s | 1.44 | 694 ms |
| Candidate JIT | 1 | 629 ms | 1.59 | 630 ms |
| Candidate JIT | 8 | 5.13 s | 1.57 | 638 ms |

At eight clients one server thread accounted for essentially one CPU-second per elapsed second on both engines. All 24 requests per window opened PostgreSQL sessions. PostgreSQL reported under 1 ms of aggregate active SQL time per eight-client window. That statistic excludes connection establishment and client-side I/O. The server CPU measurement independently shows little idle time to recover by overlapping database waits. [Per-window measurements](linux-request-windows.jsonl)

## Work removed from JIT execution

Under the default framework policy, framework methods execute in the source tier. The previous JIT serialized their identity and ABI to look up a native body even when promotion was disabled. It also collected distinct materialized methods and dispatch relationships for a diagnostic report during ordinary execution. The candidate checks the declaring module and promotion policy before constructing a framework publication key. Materialization and dispatch reporting remain active under tracing or identity auditing. Application publication, bound-call identity checks and reflection adapter ownership use their existing paths.

The Linux candidate required about 8% less CPU per eight-client quote. In a separate warm eight-client batch, `perf record -F 199 -e cpu-clock:u` sampled the actual server process. Frame and heap array accounting together accounted for 14.5% of baseline JIT leaf samples and 14.1% of candidate samples. These are plausible next targets for reducing CPU per request while preserving the live-array limits. Native spent 69.5% of leaf samples in `block_valid` and 11.8% in `validated_bases`. These percentages describe different executables; they do not measure the effect of removing a function. [Top sampled symbols](linux-perf.txt) · [Linux runner](https://github.com/marinasundstrom/neoCLR/actions/runs/53185683144)

The [Linux array accounting audit](array-accounting.md) measures which frame and heap contributions can be reused across checks on the same workload.

## Scaling control

A separate Linux runner gave the candidate four logical CPUs. Two warmed Shipping processes shared the same PostgreSQL database. The harness assigned all eight clients to one process, then four clients to each, then repeated in reverse order. Every client sent six sequential requests. All 192 quotes verified.

| Active JIT processes | Quotes/s | Median response | CPU during the window |
| --- | ---: | ---: | --- |
| One | 1.64–1.67 | 4.83–4.88 s | One busy core |
| Two | 3.39–3.40 | 2.34–2.36 s | Two busy cores |

The same machine and database could sustain roughly twice the throughput when two invocations executed simultaneously. This makes managed request execution within a single invocation the next architectural question. Independent workers also have independent application state, startup and memory costs; the control did not measure load balancing or shared-state behavior. [Process measurements](linux-processes.jsonl) · [Scaling run](https://github.com/marinasundstrom/neoCLR/actions/runs/53187024857)

The [Linux dispatch trace](dispatch-waits.md) follows accepted connections and posted managed callbacks through the same quote workload.

## Cross-target checks

Windows and macOS used fresh, isolated x64 and ARM64 runners respectively, the same frozen application and assets, and their own loopback PostgreSQL instances. Each ran baseline, candidate, candidate and baseline. Each launch verified a first quote, 12 sequential quotes, 24 at four clients, 24 at eight clients and eight sequential recovery quotes. Both targets verified all 276 responses each, including every recovery quote.

| Target, eight clients | Baseline quotes/s | Candidate quotes/s | Baseline p50 | Candidate p50 | Baseline → candidate CPU/quote |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux x64 | 1.44 | 1.57 | 5.59 s | 5.13 s | 694 → 638 ms |
| Windows x64 | 0.99 | 1.08 | 8.11 s | 7.48 s | 1,010 → 930 ms |
| macOS ARM64 | 0.98 | 1.05 | 8.30 s | 7.46 s | 1,020 → 944 ms |

Compare each candidate to its own host's baseline. macOS showed the largest spread: the two baseline launches delivered 0.82 and 1.15 quotes/s; the intervening candidate launches delivered 0.93 and 1.16. An earlier trial on the shared Mac returned one HTTP 503 at four clients and stopped. The isolated runner completed both pairs; the local failure's cause was not established. [Windows and macOS per-window counters](cross-target-request-windows.csv) · [Windows run](https://github.com/marinasundstrom/neoCLR/actions/runs/53185856998) · [macOS run](https://github.com/marinasundstrom/neoCLR/actions/runs/53186634335)

Performance runs used baseline `eb8ba9c40`. The candidate also built on `a48ca643b`, including its native import change. On that base a fresh local JIT process verified the first quote, eight overlapping quotes and four recovery quotes. Collections produced 8128 on both revisions. Traced publication sequences matched, including with promotion and scalar lowering enabled. The malformed HTTP fixture returned the same first diagnostic before managed output in all three configurations. The bound-call identity regression passed.
