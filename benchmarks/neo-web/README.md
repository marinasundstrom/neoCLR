# Experimental Neo.Web HTTP overhead

Run `scripts/benchmark-neo-web.py --bundle <qualified-bundle> --codegen <matching-codegen> --output <new-directory>`
with the matching .NET compiler host on PATH. The harness builds one executable
and compares direct HttpServer, a Neo.Web context handler and a generic handler
in interpreter, JIT and AOT (`native`) modes. Every response must be 200 with `42`.

The workload uses sequential fresh loopback connections, identical UTF-8 payloads
and no logging providers or middleware. Readiness and the first request are timed
separately; five warm-up requests precede thirty measured requests by default.
The external Python client's connection/HTTP overhead is included. This is a
focused initial comparison, not a concurrency, keep-alive or production capacity
claim. Report raw latencies and run order; repeat on an idle machine before using
it as a regression threshold. The harness terminates benchmark processes after
completed exchanges; lifecycle correctness is covered by the framework suite.

All three handler choices live in the same executable and load set. Startup figures
therefore describe this shared comparison program, not separately minimized direct
and framework deployments. No allocation counters or concurrency claims are implied.

The `uncached` and `cached` cases reuse WebDemo's actual response-cache middleware
and deterministic 5000-step computation. Both request `/cached` and return the same
computed text; only the cached case installs middleware. Counters must show one
execution for caching and one per request without caching. These cases have a
different payload/workload from the constant-body baseline and should only be
compared with each other. The cache holds one immutable response without expiry.

[Recorded 2026-10-31 qualification and timings](../../docs/validation/neo-web-bindings-20261031/README.md)
include all three modes. The cache avoided computation but did not improve native/JIT
throughput in this short run; JIT startup remains a separate performance gap.

## Collector-policy and layer profiling

The original native host uses stress GC (full collection at frequent generated
boundaries). Its low throughput is not a measurement of the existing paced policy.
The interpreter uses its own collection policy. Do not compare those results to
production .NET capacity or present a stress host as a production configuration.

Build the expanded benchmark with the normal native-project tool and a qualified
bundle. Then compare both C hosts using the **same app.o**, heap budget and compiler
output, changing only `NEOCLR_GC_PACED`:

```sh
python3 scripts/profile-neo-web.py --build /path/to/benchmark-build \
  --output target/web-policy-check --requests 30 --repetitions 3
python3 scripts/profile-neo-web.py --build /path/to/benchmark-build \
  --output target/web-paced-long --policy paced --requests 1000 --warmup 20 \
  --repetitions 3 --sample-seconds 0
```

This macOS-only profiling harness relinks both hosts before timing, alternates
policy order, rotates case order and validates every response. Optional `sample`
runs are separate from timed comparisons. It changes no runtime defaults. Current
pacing budgets come from runtime/native/gc/execution-state.h; scheduler idle/pending
collection still applies. Promotion requires the platform's broader lifetime,
pressure, pause and platform qualification.

Cases distinguish request/context HttpServer callbacks, an empty scope, Neo.Web
context/middleware, generic invocation, scoped service activation, integer query
binding and a cancellable request token. Direct variants retain the same empty
provider/handler to compare scope creation against the same live setup. Query
binding includes integer formatting; these are incremental workloads, not additive
per-component cost counters. Fresh connections and the external client remain part
of the measurement. The larger shared image also affects startup, so historical
startup figures are not interchangeable.

[Collector-policy results and profiles](../../docs/validation/neo-web-performance-20261031/README.md)
record the bounded evidence and open work.

## Warm Field Notes requests

Start two [Field Notes](../../samples/web/html) instances with the same pages and
stylesheet on different loopback ports. Run the comparison after both listeners
report readiness.

```sh
python3 benchmarks/neo-web/field-notes.py 5084 5085
```

The client opens a new connection per request, checks HTTP 200, and compares
the media type and body bytes. It discards two warm-up rounds, rotates the four
cases, and alternates which listener goes first. The second CSS case supplies
representative Chromium headers. Both CSS cases request the same 668-byte file.

### macOS ARM64 development SDK, December 28

Ten measured requests per case compared the original sample runtime with the
same metadata lookup changes applied to its interpreter and code generator.
The app, class libraries, and JIT host were identical across this pair.
The table gives median elapsed milliseconds from request start through the final byte.

| Request | Interpreter before | Interpreter after | JIT before | JIT after |
| --- | ---: | ---: | ---: | ---: |
| Home | 215 | 204 | 243 | 234 |
| Post | 229 | 209 | 347 | 359 |
| CSS | 209 | 195 | 245 | 221 |
| CSS with browser-like headers | 430 | 360 | 654 | 709 |

On the interpreter, 1,893 of 1,916 main-thread samples during repeated CSS GETs
were in instruction execution. Private access checks and interface dispatch
searched module-wide metadata. Reusing the scope-local indexes reduced median
server CPU for the four cases from 201/209/194/388 ms to 181/195/178/342 ms.
Server CPU was measured separately from the external client using macOS task
CPU counters. JIT elapsed results varied in both directions. Its warm native
code uses the same collector host in both runs.

This machine was also running development workloads. In a separate busy-host
observation, a CSS request with browser-like headers took 5.22 s elapsed and
1.07 s of server CPU. The timings above exclude JIT compilation and do not
establish a latency bound. Field Notes reuses rendered HTML bytes on a Markdown
cache hit. Static-file requests bypass the page renderer entirely.

On the same Apple ARM64 machine, the original Field Notes application and HTTP
decoder were also run against two builds of the same JIT host. Only the collector
policy changed. Warm paired median total times (milliseconds) were:

| Request | Stress collection | Paced collection |
| --- | ---: | ---: |
| Home | 167.68 | 6.56 |
| Post | 202.81 | 7.34 |
| Stylesheet | 156.55 | 5.49 |
| Stylesheet with browser headers | 375.30 | 9.11 |

The browser-header request consumed 364.75 ms and 7.23 ms of server CPU,
respectively. Both hosts returned identical bodies. The stress host collects at
eligible generated-code boundaries. Keep it for lifetime checks and select
paced collection for application timing. An AOT HTTP control using the same
compiled object measured 112.23 to 2.32 ms for direct dispatch and 219.36 to
3.46 ms through middleware. At the time of this control, Field Notes stopped at
`neoCLR.Runtime.FileOpenRead`. The macOS ARM64 HTTP profile now links the file
and path services; the [sample](../../samples/web/html/README.md) includes the native build and validation commands.
A separate decoder experiment gave mixed interpreter results and was dropped.

With file metadata and conditional requests enabled, the 668-byte stylesheet
produced the following warm loopback medians. Each request used a fresh
connection. Two warm-up rounds preceded five measured rounds per engine.

| Request | Body bytes | Interpreter (ms) | Paced JIT (ms) |
| --- | ---: | ---: | ---: |
| GET, 200 | 668 | 574.55 | 5.84 |
| GET with matching ETag, 304 | 0 | 461.12 | 5.76 |
| HEAD, 200 | 0 | 537.60 | 5.34 |

These timings use the rebuilt development libraries on a machine also building
the SDK. They measure complete request latency. The unchanged-code comparison
above isolates the effect of JIT collector policy. A conditional hit avoids
reading or transferring file bytes. Interpreter request cost remains substantial
even when the reply contains only headers.

### Profiling bodyless stylesheet requests

On macOS ARM64, separate eight-second sampling runs on a warmed interpreter
captured 4,411 main-thread samples for HEAD and 3,569 for conditional GET.
Shared heap array-budget checks appeared in 19% of each profile and frame array
accounting in another 4%. Type-definition lookup accounted for 11% on each,
and allocator routines outside those paths accounted for another 12% and 10%.
These are samples of the request-serving thread, not elapsed times for individual
middleware stages. The response checks stat the open file and transfer zero
body bytes.

The interpreter now retains proof of zero external array charges for the
duration of a heap guard. New service or child payloads invalidate that proof.
Adding or updating slots known to carry zero inline array payload also preserves
the cached aggregate. Array backing lookup uses the existing type identity
index. Bounds, allocation limits, collection on pressure and assignment epochs
keep their existing semantics.

Two fresh servers ran identical libraries and the same 668-byte asset on
loopback. After two warm-up rounds, 40 paired rounds alternated request and
server order. Times below are medians in milliseconds.

| Request | Baseline elapsed | Updated elapsed | Baseline server CPU | Updated server CPU |
| --- | ---: | ---: | ---: | ---: |
| HEAD, 200 | 212.72 | 168.90 | 195.61 | 155.45 |
| Matching ETag, 304 | 195.19 | 175.55 | 177.79 | 166.09 |

Use `field-notes.py BASELINE_PORT CANDIDATE_PORT --validators --rounds 40`
to compare complete request and time-to-header medians. Each instance supplies
its own ETag. Every timed request checks the status and empty body.

The paced JIT control ran 14 paired rounds with the same managed application
and host. Baseline and updated elapsed medians were 5.19 and 5.24 ms for HEAD,
and 5.06 and 5.29 ms for 304. Server CPU was 4.66 and 4.64 ms for HEAD and
4.70 and 4.75 ms for 304. The quota changes target the interpreter.
