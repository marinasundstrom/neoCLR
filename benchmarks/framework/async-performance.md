# Asynchronous benchmark qualification

On 2027-01-02, the six discovered benchmarks ran on the interpreter, JIT and native macOS host. Each case completed three fresh-process steady-state samples per engine, for 54 samples. Scheduler operations check 32 sequential awaits. The two PostgreSQL operations query one row and 32 rows respectively and check the materialized values.

## Fixed-batch JIT control

The original workers at `af4c7ab44` and the migrated workers used the same staged SDK and live database. For each case, three pairs ran serially on an otherwise unreserved host, alternating which worker ran first. Every process warmed up once, then executed four operations. The external runner clocked the interval from BEGIN to END. Times below are milliseconds per operation, with all three paired samples shown in run order.

| Case | Original samples (ms/op) | Framework samples (ms/op) | Change in median time |
| --- | ---: | ---: | ---: |
| `await.completed` | 11.24, 11.15, 10.82 | 12.27, 12.18, 17.24 | +10.0% |
| `await.pending` | 36.67, 38.92, 37.85 | 39.60, 136.57, 38.82 | +4.6% |
| `registration.captured` | 36.79, 36.27, 36.92 | 34.91, 34.58, 34.72 | -5.6% |
| `registration.direct` | 35.62, 35.32, 35.85 | 33.81, 34.08, 37.81 | -4.3% |
| `postgres.named-32` | 597.58, 700.45, 600.28 | 595.68, 726.08, 600.23 | <0.1% |
| `postgres.positional-1` | 81.86, 109.11, 88.76 | 80.70, 88.07, 81.97 | -7.7% |

The completed-await operation increased from 11.15 to 12.27 ms at the median. The pending-await series included one 136.57 ms framework sample. Three pairs on one host do not establish a general async dispatch cost.

The [async runner follow-up](../scheduler/runner-cost/README.md) repeats these two comparisons, measures the runner around the shared scheduler workload, and checks the revised external timing boundary.

## Calibrated guest measurements

The values are median milliseconds per operation, before any overhead subtraction. Each column comes from three independent worker processes. These qualification runs shared the machine with other builds and benchmarks. Use the paired external comparison above to assess migration cost on JIT.

| Case | Interpreter (ms/op) | JIT (ms/op) | Native (ms/op) |
| --- | ---: | ---: | ---: |
| `await.completed` | 14.61 | 26.98 | 0.93 |
| `await.pending` | 80.60 | 94.09 | 5.07 |
| `registration.captured` | 126.12 | 112.86 | 5.20 |
| `registration.direct` | 49.06 | 60.58 | 5.61 |
| `postgres.named-32` | 1023.91 | 2237.57 | 208.61 |
| `postgres.positional-1` | 110.04 | 136.06 | 17.09 |

## Environment

- Apple M1, macOS 27.0.1, arm64.
- PostgreSQL 16.14 in a disposable loopback Docker container. Image ID `sha256:16bc17c64a573ef34162af9298258d1aec548232985b33ed7b1eac33ba35c229`.
- The controls used the same query bodies, scheduler lowering and correctness checks. Native PostgreSQL retained mapper properties and constructors. The benchmark dispatcher used generated calls for every engine.
- Reproduction commands are in the [scheduler guide](../scheduler/README.md), [continuation registration guide](../scheduler/registrations.md) and [PostgreSQL guide](../postgresql/README.md).
