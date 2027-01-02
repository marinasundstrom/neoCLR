# Shipping test execution profile

For the full development loop, see [time from `neo test` to a useful result](developer-workflow.md), covering a generated project, localization and Shipping across clean, unchanged, edited and prebuilt runs. The [build reuse and live reporting comparison](test-feedback.md) measures the subsequent changes on the same workloads.

The current `shipping.forms` case sends **23 POSTs** through the in-process client with a fake rate service. Three responses are parsed as HTML documents to check the selected options. Each engine passed every assertion. The largest measured request cost was buffering the rendered response on its way back to the client.

For the cost before the first test dispatch, see the [prebuilt worker startup profile](startup.md).

## Prebuilt worker control

From `samples/web/shipping`, run the installed SDK host against the existing worker. Substitute `interpreter` for `jit` to compare the same DLL. Keep the Shipping folder as the working directory for its templates and translations.

```sh
/usr/bin/time -p neoclr run test/bin/neoclr/ShippingQuoteTests.dll \
  --execution jit --instructions 2000000000 -- --id shipping.forms
```

Local macOS ARM64, 2027-01-02. Four fresh processes ran serially in the order shown. Process CPU is user plus system, including the JIT child. The suite timer includes factory setup, requests and teardown. No project build, PostgreSQL, TCP listener or tunnel participates in this case.

| Engine | Suite seconds | Process elapsed seconds | Process CPU seconds |
| --- | ---: | ---: | ---: |
| JIT | 16.396 | 21.03 | 20.93 |
| Interpreter | 17.028 | 23.88 | 23.86 |
| Interpreter | 16.304 | 23.22 | 23.19 |
| JIT | 16.423 | 21.14 | 21.03 |

Worker SHA-256 `55d8a6c9925343f5c6e2e00218ea99ad200d3ec88af81b924f3ad8a605d5bd60`. SDK host `0acadd985ed9991233a90aaa8423ffdd356a99f88679d2d2e2d8785531952e6e`. JIT code generator `3e2455414c69123bd617743db0dbb5be0b88ab61d41f95cd125cc2bb78885e3f`.

## Where the case spends its time

One separate marker run per engine measured the following non-overlapping wall-clock intervals. Markers were timestamped in the parent process as each console line arrived. They include scheduling and marker overhead and are rounded. The table covers factory and request execution through the last assertion; it excludes shutdown.

| Work | JIT seconds | Interpreter seconds |
| --- | ---: | ---: |
| Load views, configure factory, create client | 3.32 | 3.26 |
| Enter the POST through entry to the bound handler | 2.53 | 2.49 |
| Read the form | 0.51 | 0.50 |
| Finish handling and enter view rendering | 1.32 | 1.30 |
| Render the localized HTML | 0.95 | 0.94 |
| Return the rendered response to the client | **6.86** | **6.87** |
| Client assertions, DOM checks and work between POSTs | 0.94 | 0.90 |

A finer trace split the return path. Inside `InProcessClientHandler.Snapshot`, creating the response memory stream and copying content into it took **3.90 s JIT / 3.61 s interpreter** across 23 responses. Reading it back into the new byte array took **2.69 / 2.40 s**. The corresponding two operations on the smaller request bodies took **0.30 / 0.27 s** combined. These totals come from a different run and include its instrumentation. The snapshot creates an independently owned response body before the server disposes the original. The underlying memory stream reads and writes through byte-by-byte loops.

## Runtime attribution

* **Loading.** The detailed trace reached its first managed entry marker at 4.71 s on JIT and 6.76 s on the interpreter. In separate three-second startup samples beginning around 0.35 s, 552/567 JIT and 553/568 interpreter main-thread stacks contained `link_modules_with_object_root`. This includes binding and verification. The suite starts timing after entry.
* **JIT.** At the end of the traced request loop 143 application bodies had been published. The complete run published 156. Native definition and finalization took 71 ms cumulatively. This timer excludes verification and continuation IR construction. The trace adds calls of its own.
* **Execution.** Ten-second request-window samples on the original DLL found the VM instruction loop on 1,813/1,885 JIT and 1,814/1,897 interpreter main-thread stacks. Effective method resolution (`resolve_view`) appeared on 308/307 samples respectively, interface selection on 271/287 and frame array accounting on 176/155. These inclusive counts may overlap. The sample windows started eight and ten seconds after launch respectively.
* **GC.** Both engines recorded 22 completed collections during factory setup and 16 during the requests. Both allocated 12,029 tracked managed objects between client readiness and the final assertion. Collector and root-tracing symbols occurred on 37/1,885 JIT and 35/1,897 interpreter request-window stacks (about 2%). These samples do not measure individual pauses or native allocator traffic.

The first focused experiment should exercise a bulk copy of a rendered UTF-8 response into independently owned content, comparing the snapshot boundaries on both engines. Preserve disposal, cancellation, content type and valid length. Compare the full case after the transport test. A separate cold-start experiment can investigate linking and validation against time to first managed entry.

## Reproducing the detailed trace

Apply [the diagnostic patch](phases.patch) with `git apply --unidiff-zero` in a disposable checkout of `c489cdfc0`. Set `NeoClrBundleRoot` to the selected SDK and run `dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr --project test/ShippingQuoteTests.rvnproj` from Shipping so the authored runner entry is included. Run the prebuilt-worker command above with `NEOCLR_DEMAND_TRACE=1 NEOCLR_QUALIFY=1`. Record a monotonic timestamp for each stdout and stderr line through one pipe. [Recorded events](phase-events.csv) contain the detailed phase markers and GC counters (completed collections, allocated objects, reclaimed objects). Use the original worker for uninstrumented control timings and OS stack sampling. On macOS sample the JIT's `neoclr-codegen` child and the interpreter's `neoclr` process.

The [response copy experiment](response-copy.md) measures the proposed transport change on the same case.
