# Shipping startup memory and conformance cost

The receiver lists themselves peaked at **1,930,910 bytes before and 1,032,487 bytes after**, a 46.5% reduction in both passes on both engines. All four processes returned the expected shipping page and PostgreSQL quote. Every process reached its highest one-second RSS sample after specialization. The earlier paired-run increases did not recur. The change in directly owned capacity was under 1 MiB, so it cannot by itself explain the much larger differences in process RSS.

The highest sample fell during final link preparation on updated lazy and baseline eager, and after link completion on baseline lazy and updated eager. These single serial runs do not identify which temporary allocations, allocator-retained pages or changes in host memory pressure produced those peaks. A follow-up should measure allocated bytes around linker disposal and JIT preparation.

## Matched memory milestones

All RSS figures are MiB. Wave peaks in this table are the largest wave-end RSS observations in that pass. The last row is the maximum of the one-second samples across the entire process lifetime through the quote.

| Milestone | Lazy before | Lazy after | Eager before | Eager after |
| --- | ---: | ---: | ---: | ---: |
| Initial roots — entry | 887.3 | 786.9 | 525.5 | 526.8 |
| Initial roots — largest wave end | 862.0 | 656.5 | 280.7 | 470.2 |
| Initial roots — return | 480.8 | 427.5 | 514.1 | 427.7 |
| Task-queue root — entry | 359.6 | 539.0 | 495.3 | 386.9 |
| Task-queue root — largest wave end | 246.0 | 485.5 | 448.2 | 381.8 |
| Task-queue root — return | 464.0 | 476.5 | 448.8 | 540.9 |
| Link complete | 504.1 | 305.1 | 516.0 | 432.8 |
| Listener ready | 414.7 | 109.8 | 1,004.8 | 513.0 |
| First verified page | 597.4 | 274.0 | 1,005.0 | 499.0 |
| First verified quote | 510.6 | 222.8 | 1,010.0 | 413.7 |
| Maximum sampled RSS | 2,544.3 | 951.8 | 2,516.0 | 1,521.0 |

### Receiver allocation capacity

| Maximum live receiver storage (KiB) | Lazy before | Lazy after | Eager before | Eager after |
| --- | ---: | ---: | ---: | ---: |
| Pass 1 | 1,885.7 | 1,008.3 | 1,885.7 | 1,008.3 |
| Pass 2 | 1,885.7 | 1,008.3 | 1,885.7 | 1,008.3 |

## Time inside conformance checks

Totals combine both specialization passes. “First” starts over at each pass. Counts are identical for the eager and lazy launch. The mean is elapsed nanoseconds per check.

| Outcome | Checks | Lazy seconds | Lazy mean (ns) | Eager seconds | Eager mean (ns) |
| --- | ---: | ---: | ---: | ---: | ---: |
| First positive | 4,594 | 0.019 | 4,041 | 0.017 | 3,633 |
| Repeat positive | 70,994 | 0.289 | 4,073 | 0.265 | 3,726 |
| First negative | 1,769,446 | 4.811 | 2,719 | 4.182 | 2,363 |
| Repeat negative | 26,543,952 | 78.434 | 2,955 | 69.293 | 2,610 |

Repeated negatives consumed about 94% of all measured check time on both engines. A positive check cost more per call, yet even eliminating every repeated positive would recover less than 0.3 seconds in these runs. A bounded pass-local negative cache is the next experiment with the clearest time budget. Measure its direct storage, hit rate and net specialization time. The second pass spent only 2.53 seconds (lazy) or 1.99 seconds (eager) answering its first negative checks, which bounds the additional opportunity for carrying a complete negative cache between passes on this input.

Timings include the two clock reads. Five independent batches of one million empty intervals averaged 23–28 ns per interval. The table reports the observed durations without subtraction. The [machine-readable results](results.json) include per-pass bins, wave-level receiver capacities and RSS, the phase of each sampled peak, clock calibration and binary hashes.

## What the probes measure

The before build is `983d9fe93`. The after build is `7f9f6f693`, which retains an ordered receiver list within each specialization wave. Both use the same release profile, ARM64 host, prebuilt shipping assemblies, reflection roots, local PostgreSQL database and HTTP requests. Four fresh processes run one at a time: lazy before, lazy after, eager after, eager before. Reversing the build order on eager reduces a simple order bias. Each cell has one observation. The shared app and tunnel remain separate.

Receiver storage is the capacity in bytes of live receiver vectors and their owned metadata: enum slots, nested generic arguments, strings, boxes, callable signatures and tuples. The before build counts both the constructed prefix and each live working copy. The after build counts the single ordered vector. The probe records the largest such total seen in each wave. These are allocation capacities, excluding allocator rounding, stack headers, intermediate scratch values and the shape table itself. The vector goes out of scope at the end of its wave.

At each specialization pass entry and exit, wave end and link completion, the process reads its current RSS from macOS `ps`. The client reads RSS at listener readiness and after validating the first page and quote. A separate one-second sampler groups observations by phase. A sample can miss a transient peak. The link-complete reading is taken just before returning the selected module and report to the caller. RSS includes all resident process pages, and does not distinguish live Rust objects, allocator-retained pages, JIT code or shared pages.

Two further fresh processes run the updated linker with the timing probe, once under each JIT policy. Each pass starts with an empty set of complete receiver–target pairs. A monotonic timer brackets the existing Boolean decision. After stopping the timer, the probe interns the types, classifies the pair as first or repeated, and adds the duration to the corresponding positive or negative bin. Each run stops when both passes have reported their four bins, before managed execution. The memory trials never load this pair table. The timing captures elapsed time, including clock overhead and possible descheduling. Classification can influence processor caches even though its own instructions are outside the timed interval.

## Reproduction on macOS

Use a private checkout and a separate Cargo target directory for each probe build. The target directories avoid reusing artifacts from an adjacent checkout. With `profile` set to this directory and the three paths set to checkouts of the revisions above, run:

```sh
python3 "$profile/instrument.py" "$before" before
python3 "$profile/instrument.py" "$after" after
python3 "$profile/instrument.py" "$timing" timing
(cd "$before" && cargo build --release -p neoclr-codegen --target-dir target/probe)
(cd "$after" && cargo build --release -p neoclr-codegen --target-dir target/probe)
(cd "$timing" && cargo build --release -p neoclr-codegen --target-dir target/probe)
```

From the prepared shipping working directory, invoke the private `neoclr-codegen` process directly with the SDK’s normal `--jit-run` arguments, bindings, reflection roots and entry arguments. The last two entry arguments select the HTTP and PostgreSQL ports. Give the sampler the same HTTP port and a fresh log path. It observes the PID it launches, so a wrapping SDK process would measure the wrong RSS. For example, with the direct launch arguments in a shell array:

```sh
python3 "$profile/measure.py" lazy 55541 before.log -- \
  "$before/target/probe/release/neoclr-codegen" "${shipping_args[@]}"
```

Repeat serially in the order above. Each memory trial must return the English home page and the expected 120.00 quote for 2.5 kg to Sweden. For the timing binary, verify the eight counts against the [previous exact-pair measurement](../receiver-reuse.json). [Shipping setup](../../../../samples/web/shipping/README.md)
