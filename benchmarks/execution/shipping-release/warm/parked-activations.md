# Parked activations and Shipping quote latency

The [accounting audit](array-accounting.md) found that one eight-client quote visited 13.40 million parked frames. This prototype keeps one pair of live-array counts (elements and bytes) per suspended activation. Every quota check still adds that activation’s contribution to the current invocation total.

## What changes during suspension

A parked frame cannot run instructions, so its evaluation stack stays fixed. Its argument and local cells can still be written through references. Parking redirects those cells’ existing invalidation flags to the activation. The first check after parking or a payload-changing write measures the frames. Subsequent checks can reuse the numeric contribution with the caller’s current limits. A failed measurement leaves the summary empty. Both resume paths restore frame-level invalidation and discard the old summaries before the frames can execute again.

An activation with separate construction storage uses the full walk because its constructor receiver may still be shared. Dropping an activation removes its contribution. The summary contains no managed references. The heap, other participants and pending host results keep their existing accounting and collection behavior.

## Linux x64 comparison

A single Ubuntu x64 runner built release executables from main at `d6552e36d` and the prototype at `7074feef0`. Each fresh process used the same hashed Shipping binaries, assets and loopback PostgreSQL instance. The order was baseline, prototype, prototype, baseline. After the first quote and eight warm-up quotes, each launch served 24 sequential quotes, 48 at eight clients, then eight sequential recovery quotes. Process CPU includes the host and its child processes. Request latency covers the client POST through reading the response. [Measurements by window](parked-activation-linux.csv) · [Qualification job](https://github.com/marinasundstrom/neoCLR/actions/runs/53190729773)

| Clients | CPU ms/quote, baseline → prototype | Median latency, baseline → prototype | p95 latency, baseline → prototype | Quotes/s, baseline → prototype |
| --- | ---: | ---: | ---: | ---: |
| 1 | 748 → 738 | 749 → 738 ms | 758 → 751 ms | 1.34 → 1.36 |
| 8 | 786 → 725 | 6.32 → 5.83 s | 6.39 → 5.91 s | 1.27 → 1.38 |

Values are means of the two launch windows per configuration, including the per-window latency percentiles. At eight clients the two baseline CPU measurements were 786 and 787 ms/quote, compared with 724 and 725 ms/quote for the prototype. Both pairs reproduced the saving. Sequential CPU differed by only 1.3%. Mean end-of-window process-tree RSS at eight clients was about 695 MiB for both.

All 356 quotes matched the expected response, including the sequential recovery windows. With a separate 16 MiB control, the prototype verified the first quote and the one- and four-client batches, then disconnected at eight clients, reproducing the earlier restrictive-limit control. The local quota regressions check the exact fault code. These results qualify the prototype on this Linux workload; the common VM accounting code also serves other engines and targets.

## Correctness checks

The regression tests change the payload of an array element through an alias on another thread while its owner is parked. They also tighten an element limit after a successful check, combine a parked array with an invocation result, resume and write through the same alias, change the evaluation stack and park again. A separate case changes construction storage during suspension. The suspension (19), payload-summary (6) and array (27) test selections all passed. Some selections overlap.
