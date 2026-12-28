# Benchmarks

neoCLR benchmarks cover application request processing and general runtime execution.
Each report identifies the measured build, workload, machine and execution mode.

| Report | What it measures |
| --- | --- |
| [Neo.Web and response caching](/benchmarks/neo-web/) | Experimental framework overhead and the same computation with caching enabled/disabled |
| [HTTP request processing](/benchmarks/http/) | Plain text and typed JSON across interpreter, JIT and AOT |
| [Lazy JIT and application load](/benchmarks/lazy-jit/) | Development startup, complex handlers, I/O pressure and sync/concurrent GC tradeoffs |
| [Garbage collection](/benchmarks/gc/) | Matched collector-path HTTP comparisons, allocation/reclamation diagnostics and correctness evidence |
| [General execution](/benchmarks/execution/) | CPU work, JSON serialization/deserialization and startup across interpreter, JIT and AOT |

For a request that feels slow, start with the HTTP report. Use the lazy JIT
report to separate time spent starting the server from time spent on its
first request. For a change to the collector, use the GC report to compare
the same workload under each policy. [Dated results and raw evidence](/benchmarks/history/)

## Reading the results

Startup and steady-state work are reported separately. Request reports include
throughput, latency distributions and errors; execution reports state exactly what
one operation includes. AOT build time and deployment size are separate from run time.
Compare modes within the same recorded experiment, using equivalent inputs and
validated outputs. Different revisions, machines or workloads are separate series.

A missing result means the workload was unmeasured. Use the linked raw data
for sample counts and variability before treating a difference as a regression.

## Measurement tools

The [Raven benchmark framework](https://github.com/marinasundstrom/neoCLR/tree/main/tools/benchmarking)
and [external runner](https://github.com/marinasundstrom/neoCLR/tree/main/benchmarks/framework)
support selectable cases and separate process startup and operation batches.
Reports distinguish internal operation timing from external timings that include
validation, protocol and scheduling costs.

Preview 19 five-round measurements and host conditions are retained in the
[release qualification record](https://github.com/marinasundstrom/neoCLR/tree/main/docs/validation/release-preparation-20261030#final-runtime-payload-qualification).
The loaded macOS development host does not establish a controlled speedup.
