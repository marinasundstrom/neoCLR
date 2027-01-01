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

## Eight-client JIT fix

Two fresh baseline processes each completed the first quote, 12 serial quotes and 24 at four clients. Neither completed an eight-client quote. A run that waited for the backend to exit captured `ArrayLimitExceeded` in `HttpFormReader.ReadBytes`. The client verified HTTP 200 and the complete Hebrew page digest for every successful request. All runs used private loopback ports, the frozen application, the same database tariff and the same framework DLLs for the final comparison.

The JIT inherited two independent invocation-wide limits from the interpreter. At 528 bytes per VM value slot on this build, the 16 MiB byte ceiling admits at most 31,775 flat slots, despite an element ceiling of 65,536. Eight 4,096-element arrays alone require 16.5 MiB. Increasing only the element ceiling reproduced the original fault. Increasing only the byte limit to 64 MiB allowed all 69 quotes, including eight serial requests after the concurrent window. This isolates live payload pressure from instruction exhaustion. Trial library changes that reduced scratch space moved the fault to PostgreSQL connection setup and then to response encoding. The final change is confined to the JIT host's budget policy and CLI controls.

The JIT now allows enough bytes for its default 65,536 flat slots (33 MiB on this Mac). It allocates them on demand and enforces both limits after collection. The interpreter retains its existing default. Explicit `--array-bytes` and `--array-elements` overrides can still produce the expected fault in the JIT. A focused regression keeps two arrays live and checks the success and both failure paths.

| Metric across two fresh launches | Corrected JIT | Paced native |
| --- | ---: | ---: |
| Listener ready | 11.30–13.50 s | 0.29 s |
| First verified quote after readiness | 816–1,124 ms | 68–72 ms |
| Warm quote, one client, median | 796–833 ms | 29–30 ms |
| Four clients, median | 3.45–3.91 s | 118–131 ms |
| Eight clients, median | 7.52–9.08 s | 267–285 ms |
| Eight-client throughput | 0.89–1.07 quotes/s | 27–29 quotes/s |
| Peak sampled process-group RSS | 646–756 MiB | 38–40 MiB |

Runs alternated JIT, native, JIT, native on a shared Mac. Each engine served 138/138 verified quotes, including 48 at eight clients and 16 serial recovery requests. The pre-fix JIT served 0/48 at eight clients. Peak RSS includes startup. The short native windows sometimes ended between RSS samples. Timing varied with other activity on the Mac. A separate diagnostic run with both ceilings raised overlapped a compiler build and returned two HTTP 503 responses at four clients. Both final default runs finished with HTTP 200 throughout.

The demonstrated benefit is completing concurrent requests under the default JIT policy. Warmed JIT throughput remains well below native on this workload. Linux x64 and Windows x64 need the [same-host baseline and candidate protocol](../shipping-release/README.md#comparing-the-jit-across-targets) to quantify their behavior. The [window results](jit-array-budget-macos.csv) record outcomes and latency spread. The local release CLI SHA-256 was `64c197a4685b4caabc463a4818b7aff92a260d97ef00047e0bf26e6196c40259`, the JIT backend was `43556e1cb9c9a5196e41ab243bd916283deeb7c2d03485326ce7b2dfb9330daa`, and the paced native executable was `84f07617a16423d388400b04bcfb45c63bc26445a77fa1dedf0cffc80a078650`.
