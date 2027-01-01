# Shipping quotes on the development JIT and the paced native HTTP host

On macOS ARM64, two fresh launches per engine used the [frozen Shipping assembly, quote and database tariff](paced-gc.md#workload-and-controls). The ordinary demand-driven JIT loaded the same assembly and module contents used to produce the paced native executable. Both ran from the same directory on private loopback ports. Every successful POST returned HTTP 200 and matched the full Hebrew response containing SEK 120.00.

| Measurement | Default JIT | Paced native |
| --- | ---: | ---: |
| Launch to listener | 9.19–9.26 s | 0.21–0.29 s |
| First verified quote after listener | 754–761 ms | 30–63 ms |
| Warm one-client median | 719–762 ms | 24 ms |
| Four-client median | 2,842–2,856 ms | 111–112 ms |
| Eight clients, verified per process | 0/24 | 24/24 |
| Eight-client median | No successful responses | 259 ms |
| Peak sampled process-group RSS | 748–755 MiB | 40 MiB |
| End of four-client window, RSS | 178–179 MiB | 38 MiB |

Runs were ordered JIT, native, native, JIT with the same POST sequence and 60 s client timeout. The client opened a fresh connection per request. Latency runs from connection initiation to the complete verified response. Readiness is the application's listening log. RSS sums the CLI and its child when applicable, sampled every quarter second plus sampling overhead. Shared pages may appear in multiple processes. The first JIT launch briefly overlapped a cross-compilation preflight. The reverse-order JIT repeat reproduced the result. These figures compare whole execution policies, including managed execution, allocation and I/O.

After 37 successful quotes in each default run, the process stopped in the eight-client window. The subsequent recovery window found the listener closed. Fresh diagnostic runs preserving the child's shutdown output reproduced exit status 1 and `ArrayLimitExceeded` in `neoCLR.Runtime.NewArray`, reached from `HttpFormReader.ReadBytes`. Raising the instruction budget from 100 million to one billion reproduced that array fault. The experiment leaves open whether simultaneous live buffers, accumulated array usage, or both triggered the limit. The fault is actionable separately from the native collector's pacing policy.

[Per-window timings, successful counts and transport errors](jit-quote-macos.csv).
