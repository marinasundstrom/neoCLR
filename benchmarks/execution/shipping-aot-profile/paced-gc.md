# Paced GC on native macOS ARM64 Shipping

On 2027-01-01 we qualified paced collection for the development SDK's macOS ARM64 HTTP publisher. The host still publishes roots at generated boundaries. It can reuse that root information without tracing the heap at every boundary. The existing allocation and publication budgets trigger collection, as do heap pressure and explicit idle collection. The 1 MiB managed heap setting is independent of total process memory.

## Workload and controls

The server used the full native Shipping application on loopback with the seeded PostgreSQL tariff of 48 SEK/kg. Each client opened a fresh connection, posted 2.5 kg to Sweden and read the complete response before issuing its next request. We required HTTP 200 and a byte-identical Hebrew HTML page showing SEK 120.00 and the per-pound breakdown. The connection timeout was 20 seconds. Eight clients means up to eight outstanding requests to the ordinary single-host server.

To reproduce the request against the frozen app, set `PORT` to its private listener and run:

```sh
curl -fsS -H 'Accept-Language: he-IL' -H 'Connection: close' \
  --data 'country=SE&weight=2.5&priceUnit=lb' \
  "http://127.0.0.1:$PORT/quote" | shasum -a 256
```

| Input | SHA-256 |
| --- | --- |
| ShippingQuotes.dll | `4985c6ae7712d67036f38107ec5c42d6b6b8039bfc80f3c2c20e9142aaf66422` |
| Native Shipping object | `4d984baebe1924180f6008ddccb0ef3b7bbfff5f1687383053bd65b4333d0ed8` |
| Expected response | `3f7f85e2e75a9d45ba2ee954a507e1a52f0c483e9ae0b42b07df76623d787cef` |

Both hosts linked the same object and used the same assets, PostgreSQL service, host adapters and default heap size. The controlled link recipes differed only in collection policy and output path. We also exercised the modified publisher, replaying the saved compiler output after matching compiler arguments and input contents, and running the host compilation, link and dependency checks. This measures serving performance. It does not measure fresh publish time.

## Observations

In matched fresh processes, the first window comprised eight sequential requests and the second comprised twelve requests across four clients. These short windows quantify the former stress policy's cost. The longer paced runs exercise latency tails and memory residency.

| Clients | Requests per policy | Stress median / p95 | Paced SDK median / p95 |
| ---: | ---: | ---: | ---: |
| 1 | 8 | 1,313 / 1,726 ms | 27 / 63 ms |
| 4 | 12 | 6,514 / 8,330 ms | 113 / 155 ms |

In a separate 4,300-quote process at the 1 MiB heap setting, three consecutive four-client windows of 1,200 requests sustained 31–33 quotes/s. Median latency was 116–122 ms and p95 was 142–157 ms. The next 500 quotes at eight clients had a median of 292 ms and p95 of 354 ms. The final sequential window returned to a median of 27 ms.

Process RSS was sampled every half-second with macOS `ps`. The peak during the first 1,200-request window was 33 MiB. All three four-client windows ended at about 19 MiB, and the final sequential window ended at 18.5 MiB. RSS includes native code and host allocations. Sampling can miss transient peaks, and the run establishes behavior over this workload and duration only.

The publisher-produced executable served 2,620 verified quotes. At four clients its two 1,000-request windows had p95 latencies of 145 and 124 ms. At eight clients p95 was 303 ms. Peak sampled RSS was 36 MiB, and the final one-client window ended at 19 MiB.

Across four paced processes, all 9,720 quotes matched the expected response, including 1,400 with a 16 MiB heap. The initial 1 MiB and 16 MiB runs overlapped briefly and are correctness checks only for comparing heap sizes. The sustained and SDK runs were serial. The short stress control also produced 20 correct quotes and peaked at 30 MiB sampled RSS. See the [per-window timings, throughput inputs and RSS](paced-gc-windows.csv). Empty RSS fields indicate a window shorter than the sampling interval with no observation.

The existing paced-boundary and rooted-allocation admission fixtures passed with undefined-behavior and bounds sanitizers. The development publisher selects paced collection for ordinary macOS ARM64 HTTP executables. Source stress recipes remain available for collector diagnostics. The qualification covers the standard host with concurrent clients. Worker-process and HTTPS-server experiments and Windows x64 Shipping require separate qualification.
