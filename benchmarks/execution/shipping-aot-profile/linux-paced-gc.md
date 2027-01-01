# Linux x64 native HTTP collection policy

## Shipping workload

The two SDK publishers linked the same x86-64 ELF object from the full Shipping app. We compiled the frozen managed inputs once for `x86_64-unknown-linux-gnu`, then supplied that object and its selection report to both publishers after checking the compiler flags, ordered input digests and reflection roots. Each publisher compiled and linked its host with GCC 13 and the same packaged native archives. Packaged C sources and headers matched the checkout. The managed heap limit was 1 MiB.

We ran the native executable as uid 65534 in the sample's Ubuntu 24.04 Compose service. Its private PostgreSQL 17 database had a Swedish tariff of 48 SEK/kg. On each new HTTP connection the client posted `country=SE&weight=2.5` to `/quote` with `Accept-Language: en-US`. A successful observation required HTTP 200 and **SEK 120.00** in the HTML price element. We also compared full response digests.

The same Apple silicon machine hosted both runs, using Docker Desktop's Linux/amd64 execution support. Teams sizing a physical x64 deployment should measure there. Timings include opening the connection, querying PostgreSQL and reading the complete page. Each client waited for its response before sending another request. Process RSS and the kernel's lifetime RSS high-water mark came from the Shipping container's `/proc/1/status` after each window. They exclude the database and include the host's x64 execution overhead.

## Paired observations

| Outstanding clients | Stress verified | Stress median for verified quotes | Paced verified | Paced median for verified quotes |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 4/4 | 1,777 ms | 4/4 | 34 ms |
| 4 | 12/12 | 8,241 ms | 12/12 | 136 ms |
| 8 | 5/8 | 14,143 ms | 8/8 | 286 ms |
| 4 | 12/12 | 8,165 ms | 12/12 | 140 ms |

At eight clients the stress host returned three HTTP 503 responses. An earlier preflight of the previously qualified Linux executable also produced a 503 at four clients. The archived executable was only a setup check. All comparisons in the table used freshly linked hosts with the same object. The control peaked at 66.7 MiB across these windows and the paced host peaked at 66.5 MiB over the matched requests.

Three consecutive paced windows of 400 requests each at four clients sustained 26–27 verified quotes/s. Median latency was 149–150 ms and p95 was 155–162 ms. RSS ended at 66.56, 66.57 and 66.57 MiB respectively.

The following 400 requests at eight clients all succeeded, with a median of 386 ms and p95 of 420 ms. The final sequential window of 100 requests recovered to 30 ms median and 32 ms p95. Peak process RSS for the entire paced run was 67.84 MiB, and final RSS was 66.58 MiB. The stress run covered fewer requests in a similar duration. Peak RSS differed by about 1.1 MiB across the full runs.

A fresh-process repeat in reverse policy order verified all 12 quotes per policy. Its four-client medians were 133 ms paced and 7,538 ms under stress. Across both paced processes all 1,748 requests returned the same expected page.

The native pacing-budget and rooted-allocation pressure fixtures passed on Linux x64 with GCC's bounds and undefined-behavior sanitizers. The default applies to the development SDK's standard Linux HTTP profile when publishing a native application. The diagnostic source build can still produce a stress host.

| Artifact | SHA-256 |
| --- | --- |
| ShippingQuotes.dll | `4985c6ae7712d67036f38107ec5c42d6b6b8039bfc80f3c2c20e9142aaf66422` |
| x86-64 native object | `1e356dd0bd10a5f836b2d28d5b4ea0e6e7d609c5d0707b893e4987c72b88c949` |
| Stress executable | `a44870471de88de5fab58984c9a096f433d23b2d3edff2b1473ae55be00a08c8` |
| Paced executable | `f6e1cd3479eb9149808fb8fec86bd27c0d6a14238135614b01bb1f596c1d8097` |
| Complete verified quote | `20c23bd466c3973a013651d08be1f88cd14ddb86bc5e5a7b0a70c789e1adc185` |

[Per-window results](linux-paced-gc-windows.csv) include all-response latency, successful-response latency, counts and RSS. [Run Shipping with Docker Compose](../../../samples/web/shipping/README.md#run-the-native-linux-executable).
