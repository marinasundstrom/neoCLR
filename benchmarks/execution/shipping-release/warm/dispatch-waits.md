# Where concurrent Shipping quotes wait

One Linux x64 JIT invocation served 64 measured PostgreSQL quotes after eight warm-up requests. Four batches of 16 requests used 1, 8, 8 and 1 clients. Each response matched the SEK 120.00 body digest. The server recorded the peer port and time at successful socket acceptance. The client recorded connect start, receipt of response headers and completion of the body. All 64 ports matched. Clocks were on the same host. [Diagnostic windows](parked-dispatch-linux.csv) · [Linux diagnostic run](https://github.com/marinasundstrom/neoCLR/actions/runs/53192617840)

| Clients | Connect start to accept, median | Accept to response headers, median | Full quote, median |
| --- | ---: | ---: | ---: |
| 1 | 1.7–1.8 ms | 438–477 ms | 440–478 ms |
| 8 | 271–376 ms | 3.01–3.20 s | 3.37–3.58 s |

Each range spans two batches. Medians of the parts can differ from the median of the whole. At eight clients most of the delay accrued after acceptance. This interval includes application execution, I/O and waits for other requests to make progress.

## Managed execution

One backend thread accounted for all measured thread CPU to the 10 ms resolution of the sample. In each batch its CPU time was within 0.02 s of wall time. The instrumented VM attempted about 7,600 instruction slices per batch. No slice blocked acquiring the dispatch mutex, no cancellable heap entry retried a busy graph gate and dispatch ownership was never denied. Almost the entire wall interval was inside managed slices holding graph access and dispatch. A slice crossing a measurement boundary can put the accumulated slice duration slightly above the batch elapsed time.

After the scheduler observed a ready source, staging through installation took 0.11–0.18 ms **in total** for 143–144 completions per batch. The explicit scheduler submission queue received no measured installations. These counters start when the VM polls and observes completion. A socket may have been readable for longer, and posting to a managed task queue adds another scheduling boundary.

The web server starts 16 logical request lanes. Each lane attaches a continuation to its outstanding exchange. The default task queue drains callbacks serially; a callback can yield while it waits on asynchronous I/O. Starting more lanes permits more outstanding requests, but creates no additional managed executor. [Server lanes](../../../../runtime/System.Web/src/System.Web/System/Web/Http/HttpServer.rvn) · [Managed task queue](../../../../runtime/System.Runtime/src/System.Runtime/System/Concurrency/Tasks/Tasks.rvn)

## Time in the managed callback queue

A second diagnostic correlated entry to managed `TaskQueue.Post` with the invocation of that same function object by `TaskQueue.Drain`. Repeated postings of one binding were matched in FIFO order. All 2,984 drain events matched a post, including warm-up and between-window activity. One post was still pending at shutdown. The table counts only callbacks invoked during the verified request windows. [Callback windows](parked-callbacks-linux.csv) · [Callback trace run](https://github.com/marinasundstrom/neoCLR/actions/runs/53192959147)

| Clients | Matched callback invocations per batch | Median time to invocation | p95 time to invocation |
| --- | ---: | ---: | ---: |
| 1 | 669–689 | 0.54–0.57 ms | 5.4–12.0 ms |
| 8 | 600–655 | 23.2–28.6 ms | 174.9–175.1 ms |

Managed callbacks were ready and waiting while one executor ran other managed work. Durations overlap across callbacks and requests, so summing them would overstate elapsed request time. This trace adds event logging and runs separately from the release timing comparison.

The earlier [two-process control](README.md#scaling-control) showed that two independent invocations could consume two cores. A useful next experiment is to trace CPU spent inside callback bodies and exercise one bounded, isolated unit of request work on a second executor. Measure overlap, handoff cost and throughput while checking cancellation, mutable service lifetimes, live-array limits and GC ownership. The present workload supplies no evidence that simply shortening a mutex wait would increase throughput.
