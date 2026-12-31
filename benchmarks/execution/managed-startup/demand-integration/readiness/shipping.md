# Which execution policy should run Shipping?

This comparison uses the integration candidate at `c4d257be8` on an Apple M1, macOS 27.0.1, with rustc 1.100.1. The code generator was built in release mode without the allocation-profiler feature. The interpreter CLI was built separately from the same commit, with its normal Cargo features. Framework identity reuse is off in every policy. The [machine-readable runs](shipping-results.json) record executable, host, assembly, manifest and asset fingerprints.

## Matched workload

Each process uses the same frozen Shipping application and framework assemblies, serves the same static assets and queries the same local PostgreSQL rates. The home page must match its recorded SHA-256. A form POST for a 2.5 kg parcel to Sweden must produce the recorded HTML and **SEK 120.00**. Each process receives the first page and quote, repeats both, serves 16 alternating requests, serves another 12 consecutive quotes and handles four overlapping clients. All requests use loopback.

The first application log announces the listener. Launch-to-page includes the first GET. Launch-to-quote includes that GET and the subsequent POST. During the 16-request alternating sequence, each route's latency is its median of eight requests and throughput counts verified responses per second with one client. The homogeneous quote batch gives a second measurement of CPU per request. Whole-process CPU and maximum resident memory come from the child process at teardown. These CPU figures exclude the client and the database. The suite records cumulative publication counts at the same boundaries as the HTTP milestones.

The interpreter and mixed policies expose loaded reflection metadata. The closed-image JIT and AOT apply the frozen reflection manifest during linking. This difference is inherent to the policies being compared. The runs use a fresh server process and a running database, so they measure process startup with warm operating-system and database caches.

Publication counts are emitted only when a new native body is published. The demand and production milestones include a managed-entry witness when available. The standalone interpreter has no corresponding first-instruction probe in this comparison. The first log is the common observable milestone. No managed native bodies are compiled by the standalone interpreter.

## Shipping results

| Execution policy | First log / listener, s | First page, s | First quote, s | Warm home, ms | Warm quote, ms | Alternating requests/s | CPU per warm quote, ms | Total CPU, s | Peak RSS, MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Standalone interpreter | 7.43–7.60 | 7.65–7.83 | 8.36–8.46 | 225–238 | 579–618 | 2.32–2.46 | 587–596 | 24.5–24.6 | 801–804 |
| Demand-driven mixed | 5.52–5.73 | 5.78–5.98 | 6.43–6.64 | 248–261 | 654–704 | 2.04–2.22 | 656–726 | 24.3–25.6 | 739–740 |
| Demand-driven scalar | 6.28–6.86 | 6.95–7.62 | 8.01–8.80 | 263–269 | 699–761 | 1.93–2.03 | 707–747 | 27.1–28.8 | 791–798 |
| Production LazyJIT | 243.39 | 251.65 | 255.64 | 7 | 22 | 67.85 | 20 | 252.0 | 2672 |
| AOT, default HTTP host | 0.93–1.66 | 1.41–2.06 | 3.15–3.35 | 380–509 | 1427–2179 | 0.57–1.05 | 1405–1749 | 39.9–49.7 | 30–33 |
| AOT, paced GC | 0.06–0.88 | 0.08–0.90 | 0.11–0.94 | 8 | 25–26 | 59.50–59.72 | 22–28 | 0.70–0.75 | 38 |

Publishing took 465.36 s, including 457.66 s of native code generation. The initial host had a 64 MiB heap. We relinked the unchanged object with the standard 1 MiB heap for both measured hosts (2.35 s default, 2.07 s paced). Both executables are 90.7 MiB. Fresh processes ran serially in default, paced, paced, default order after the managed series. The first launch of each newly linked executable took longer to reach the listener. Two launches do not isolate the cause. All four passed the body-hash, price and overlapping-client checks. Neither AOT process compiles managed methods at run time.

## Native publication

| Execution policy | Listener | First page | First quote | Repeated quote | After alternating sequence | After 12 more quotes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Standalone interpreter | 0 | 0 | 0 | 0 | 0 | 0 |
| Demand-driven mixed | 23 | 37 | 67 | 67 | 67 | 67 |
| Demand-driven scalar | 1304 | 1870 | 2488 | 2489 | 2489 | 2489 |
| Production LazyJIT | 1526 | 2141 | 2805 | 2807 | 2807 | 2807 |

Among the managed launch policies, the mixed policy gives the fastest first verified quote and the smallest peak RSS. After publication stopped, the standalone interpreter used less CPU per quote and served more requests per second than the direct scalar path in both orders. The remaining warm gap includes runtime services and frame transitions. Changing the promotion threshold alone cannot account for this result. The closed-image LazyJIT delivered the highest warm throughput, with a much longer startup. Use these distinctions when choosing between interactive and long-running workloads.

## Reproduction

Use the [Shipping driver](../shipping.py) with the matching binaries, host, load set and assets. Set `--requests 16 --batch-size 12 --warm-route quote --publication-counts`. Select the policy as follows.

| Policy | Executable | Arguments |
| --- | --- | --- |
| Standalone interpreter | neoclr | `--mode interpreter` |
| Demand-driven mixed | neoclr-codegen | `--mode demand` |
| Demand-driven scalar | neoclr-codegen | `--mode demand --promote 1 --direct-scalar --nonleaf` |
| Production LazyJIT | neoclr-codegen | `--mode production` |

The serial order was interpreter, mixed, scalar, production, scalar, mixed, interpreter. The production process serves as a single reference. Local machine load can vary between launches. The repeated policies provide a range for interpreting small differences.

### Reproducing the native deployment comparison

On macOS ARM64, use the same release code generator as the managed comparison. The AOT build driver verifies the frozen assembly and reflection-root fingerprints before publishing. The native host accepts the private listener and database ports as application arguments. Each launch verifies that the executable and managed input hashes match the successful build report.

```sh
python3 readiness/build-shipping-aot.py --input-dir "$frozen" --bundle "$sdk" \
  --codegen "$codegen" --output "$results/native" --paced-output "$results/paced"
python3 shipping.py --mode aot --input-dir "$frozen" --assets "$assets" \
  --binary "$results/native/app" --native-build-report "$results/native/build.json" \
  --dest "$results/native-first" --requests 16 --batch-size 12 --warm-route quote --publication-counts
```

Repeat with the paced executable and its own build report. The native executables use the same object and differ in the collector setting of the linked host. The default source HTTP host collects at each complete root snapshot. The paced variant checks the collection budget there. Both measured hosts use a 1 MiB heap and a 65,536-byte byte-array limit.
