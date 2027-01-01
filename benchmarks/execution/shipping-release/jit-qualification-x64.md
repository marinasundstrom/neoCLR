# Shipping JIT concurrency qualification on x64

The workload posts a 2.5 kg parcel to Sweden through the HTTP form and PostgreSQL. Every verified response returned HTTP 200, contained **SEK 120.00**, and matched the full English page SHA-256 `20c23bd466c3973a013651d08be1f88cd14ddb86bc5e5a7b0a70c789e1adc185`.

Both x64 hosts used JIT revision `3701d4825`, the same managed executable (`4985c6ae7712d67036f38107ec5c42d6b6b8039bfc80f3c2c20e9142aaf66422`), ordered module inputs, asset bytes and database seed. Each host ran paced native, default JIT, default JIT and paced native serially with a fresh process for each launch. Each launch verified the first quote, 12 sequential quotes, 24 at four clients, 24 at eight clients, and eight sequential quotes for recovery. A fifth launch set only `--array-bytes 16777216` to reproduce the old ceiling with the same JIT binary.

Latency covers the complete response. RSS is the largest 100 ms sample of the server process tree across an entire launch, including JIT preparation. It excludes the database and client. The JIT total includes the CLI and its server child and can count shared pages twice. Ranges give the two individual launch results. The short qualification sequence measures concurrency and recovery. The longer release protocol is documented in the [benchmark guide](README.md).

| Target and engine | Listener | Launch to first quote | Sequential p50 | Eight-client p50 | Eight-client p95 | Quotes/s at eight | Peak sampled RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Linux x64 JIT | 10.54–10.64 s | 11.24–11.34 s | 661–671 ms | 5.49–5.53 s | 5.54–5.56 s | 1.46 | 703–704 MiB |
| Linux x64 native | 0.24 s | 0.27 s | 26 ms | 284–307 ms | 339–348 ms | 26.6–27.7 | 41 MiB |
| Windows x64 JIT | 17.53–17.58 s | 18.49–18.56 s | 901–925 ms | 7.48–7.57 s | 7.53–7.59 s | 1.07 | 697–698 MiB |
| Windows x64 native | 1.32 s | 1.41–1.42 s | 88–94 ms | 682–709 ms | 781–816 ms | 11.3–11.8 | 23 MiB |

Each target and engine verified 48/48 eight-client quotes and 16/16 recovery quotes. On both targets the previous-limit control passed the first quote and all one- and four-client requests, then lost all 24 eight-client connections. Windows reported `ArrayLimitExceeded` in `HttpFormReader.ReadBytes`. The Linux control captured connection failures without a managed fault trace. The harness stops the control at its first failing window. The fixed default restores reliable service at this concurrency. Increasing concurrent clients from one to eight gave the JIT roughly the same aggregate throughput while individual requests took longer.

The earlier macOS ARM64 JIT runs reached the listener in 11.30–13.50 s, served sequential quotes in 796–833 ms (p50), and served eight-client quotes in 7.52–9.08 s (p50), with 646–756 MiB peak sampled process-group RSS. They used a localized Hebrew page, a different Shipping build and a shared development Mac. The two x64 runners used identical English input bytes but different machines, so the results compare observed deployments without isolating an operating-system effect. [macOS measurements](../shipping-aot-profile/jit-quote-macos.md)

The per-launch records include binary fingerprints, asset hashes, CPU, throughput and end-of-window RSS. Linux reused its qualified paced executable. Windows published the frozen assembly with the paced HTTP SDK. [Linux measurements](jit-qualification-linux-x64.json) · [Windows measurements](jit-qualification-win-x64.json) · [Linux run](https://github.com/marinasundstrom/neoCLR/actions/runs/53181313624) · [Windows run](https://github.com/marinasundstrom/neoCLR/actions/runs/53181657845)
