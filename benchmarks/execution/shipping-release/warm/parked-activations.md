# Parked activations and Shipping quote latency

The [accounting audit](array-accounting.md) found that one eight-client quote visited 13.40 million parked frames. The VM keeps one pair of live-array counts (elements and bytes) per suspended activation. Every quota check still adds that activation’s contribution to the current invocation total.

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

## macOS ARM64 and Windows x64 qualification

Both targets ran the same four-launch sequence against local PostgreSQL. All 356 quotes per target returned the expected SEK 120.00 response, including recovery after eight concurrent clients. Both targets passed 19 suspension tests and six payload-summary tests. With the deliberately restrictive 16 MiB ceiling both reproduced the failure at eight clients. The completed Windows comparison used the MSVC linker after an initial build selected Git Bash’s link utility. [Per-launch measurements and binary fingerprints](parked-activation-cross-target.csv) · [macOS job](https://github.com/marinasundstrom/neoCLR/actions/runs/53192471331/job/164720777415) · [Windows job](https://github.com/marinasundstrom/neoCLR/actions/runs/53192778264/job/164721758213)

| Target | Clients | CPU ms/quote, baseline → parked | Median request time, baseline → parked | End-of-window RSS, baseline → parked |
| --- | ---: | ---: | ---: | ---: |
| macOS ARM64 | 1 | 898 → 940 | 913 → 962 ms | 812 → 790 MiB |
| macOS ARM64 | 8 | 870 → 864 | 7.04 → 7.20 s | 826 → 757 MiB |
| Windows x64 | 1 | 904 → 887 | 905 → 888 ms | 508 → 510 MiB |
| Windows x64 | 8 | 933 → 882 | 7.50 → 7.10 s | 531 → 531 MiB |

Windows reproduced the eight-client saving in both launches. macOS performance remains inconclusive. At eight clients its baseline CPU ranged from 618 to 1,123 ms per quote. Both parked runs (848 and 879 ms) fell inside that range, as did their median and p95 request latencies. The sequential measurements showed similar baseline variation.

Include the change in the release candidate on all three targets. Live-array limits and recovery passed everywhere, and Linux and Windows show a repeatable CPU saving under concurrency. The [release checklist](../../../../docs/tracking/toolchain-release.md#next-sdk-after-preview-25) calls for a final comparison using each packaged SDK.
