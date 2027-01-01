# Native execution after publishing

A smaller GET-only executable and a faster full Shipping quote are separate questions. The first comparison uses the [filter preparation experiment](get-retention.md). The second uses Shipping and its PostgreSQL provider, full views and public assets.

## Does the smaller GET executable run faster?

Each rebuilt variant ran twice in control–prototype–prototype–control order on independent loopback ports. After the first GET and three warm-ups, each process served 20 consecutive requests for the same HTML. Both control launches had lower warm latency and process CPU than the smaller prototype.

| Launch | Listener | First GET | Median warm GET | Server CPU per warm GET |
| --- | ---: | ---: | ---: | ---: |
| Control 1 | 807 ms | 247 ms | 150 ms | 147 ms |
| Prototype 1 | 796 ms | 216 ms | 188 ms | 174 ms |
| Prototype 2 | 820 ms | 303 ms | 218 ms | 168 ms |
| Control 2 | 743 ms | 199 ms | 157 ms | 155 ms |

The 19 MB size reduction removes code outside the home handler. There is no measured request-speed benefit in this pair. Server CPU is the change in macOS process CPU across the whole warm batch, divided by 20.

## Where the Shipping button waits

Headless Microsoft Edge clicked the actual Swedish form with page JavaScript disabled on loopback. Each isolated native server used the existing database, assets and 16 MiB managed heap. Every click submitted a 2.5 kg parcel to Sweden with the per-pound price display and verified the visible `120,00 SEK` result. The browser cache stayed enabled. Four processes each served a first click and four repeated clicks. The binaries came from the earlier control/indexed/indexed/control full native publishes; that index changes reflection lookup during compilation.

Across the 16 repeated clicks, median time waiting for the first byte was **3,323 ms** and median navigation-to-load was **3,349 ms**. The only recorded subresource was the cached `/shipping.css` (median 0.7 ms, zero transferred bytes). No image request was recorded. Median server CPU during a click was 2,655 ms. The two control launches had median warm load times of 2.62 and 3.35 s; the two indexed launches had medians of 3.76 and 3.80 s. This comparison provides no evidence of an execution speedup from indexing compiler lookups. The native execution policy and machine load matter when interpreting those timings.

For the stack sample, a separate indexed server handled repeated verified warm Swedish quote POSTs for eight seconds. Sampling at 5 ms yielded 1,286 main-thread observations. The exclusive top frames were `collect_indexed` (859), `neoclr_gc_collect_conditional_v1` (190), `collect_dense` (135) and `mark_frames` (69). Together they account for 97.4% of observations. This measures the default native HTTP host used for these publishes. It collects at each instrumented boundary in this configuration. [Root handling](../../../../runtime/native/gc/root-probe.c)

## Change the native host policy on the same object

Both hosts were freshly linked from the third full Shipping publish's exact native object. The recorded input fingerprints matched. The only build setting change was the existing `-DNEOCLR_GC_PACED` flag. Both executables are 100,414,744 bytes and use the same 16 MiB heap. The stress host collects on every instrumented boundary. The paced host retains root publication and uses the collector's existing pressure and budget triggers. [Existing host comparison procedure](../../../../scripts/profile-neo-web.py)

| Swedish browser submissions | Stress collection | Paced collection |
| --- | ---: | ---: |
| Warm POST, median time to first byte | 3,044 ms | 46 ms |
| Warm navigation, median time to load | 3,060 ms | 59 ms |
| Server process CPU during warm click, median | 2,455 ms | 40 ms |
| First click after loading home, by launch | 6,059 / 3,181 ms | 80 / 68 ms |
| Warm median load, by launch | 7,168 / 2,629 ms | 60 / 54 ms |

The server ran once at a time in stress–paced–paced–stress order. Each policy had two first clicks and eight subsequent clicks. All 20 returned the expected Swedish price. The large spread between stress launches makes the exact speedup uncertain. Both paced launches finished every first click in under 100 ms. This result warrants qualifying paced collection as a deployment default for the native HTTP host, including long-lived processes, allocation pressure, cancellation and concurrent requests. Stress collection remains useful for finding root-lifetime errors.

## First request after launch

Four fresh server processes received a quote POST as their first HTTP request, without loading the form. After the loopback socket became available, the harness posted the Hebrew 2.5 kg form and verified the entire response against the prior Shipping SHA-256. Three further requests per process reproduced the same digest. The following times are individual launches on a shared machine.

| Native host | Listener ready | First POST | Launch through first quote (approximately) |
| --- | ---: | ---: | ---: |
| Stress, launch 1 | 4,902 ms | 2,679 ms | 7,581 ms |
| Paced, launch 1 | 680 ms | 116 ms | 796 ms |
| Paced, launch 2 | 255 ms | 50 ms | 305 ms |
| Stress, launch 2 | 3,863 ms | 1,704 ms | 5,567 ms |

The [earlier matched native/JIT measurements](../README.md) recorded median listener readiness of 3.25 s for the native stress host and 9.28 s for JIT; first POSTs took 1.38 s and 0.76 s respectively. The new paced numbers were measured separately. A fresh JIT comparison belongs in the subsequent JIT investigation.

For reproduction, run `python3 measure-native-web.py APP --count 20` for the HTML fixture. For full Shipping, install Playwright and use `python3 measure-native-web.py ShippingQuotes --cwd SHIPPING_ASSETS --browser CHROMIUM_EXECUTABLE --db-port 5432 --count 5`. Browser initialization is outside the navigation timing. Response timing uses Navigation Timing and Resource Timing; process CPU uses macOS `ps` across each automated click. This includes server work during browser actionability and loading. [Raw launch and request measurements](native-execution-results.json)
