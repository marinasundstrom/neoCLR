# Garbage collection

An allocation counter tells you how many objects a program has created. A heap
counter tells you how many objects the runtime still tracks. The GC sample
shows the difference by keeping one object reachable and letting two others
go out of scope.

## Inspect and collect

The sample stores `Item(42)` in a local variable. Its `MakeGarbage()` helper
creates two more items and returns without giving either one to its caller:

```raven
{{GC_SAMPLE}}
```

Read the checks in the order they run:

1. After the helper returns, the allocation count has risen by at least two.
2. After `GC.Collect()`, the collection count has risen by one. The heap has
   at least two fewer objects, and the reclaimed count has risen by at least two.
3. The sample reads `retained.Value` after collection and verifies it is still
   `42`. It finishes by printing `GC counters, collection and retained references passed`.

The checks compare changes within one execution. Other objects may already
be on the heap when the sample starts.
[Download the complete example](/samples/runtime-gc.rvn) · [Run a sample](/try/)

## Understand the counters

| Counter | Question it answers |
| --- | --- |
| `AllocatedObjectCount` | How many tracked objects has this execution allocated since it began? |
| `HeapObjectCount` | How many tracked objects are on the heap now, including ones awaiting collection? |
| `ReclaimedObjectCount` | How many objects have completed collections removed? |
| `CollectionCount` | How many collections have completed? |
| `PeakHeapObjectCount` | What is the highest tracked heap count observed? |
| `HeapObjectLimit` | How many objects does this host allow on the heap? |

Reading a counter does not trigger a collection or allocate a tracked object.
The unit is **objects**. Inline values, native allocations and untracked string
buffers are outside these counts. Isolated workers have separate heaps.
[Counter contracts](/docs/gc.html)

## Express reference lifetime

The tracing collector preserves reachable objects, including references in live
frames and suspended tasks. `GC.KeepAlive(value)` makes a reference reachable
through that call. A local can remain reachable until its interpreter frame
returns. Keep resource ownership explicit and dispose files and sockets when
the application finishes with them.

Automatic collection runs under allocation pressure. An explicit collection
cannot raise the heap limit or guarantee that the host returns pages to the
operating system. [GC API](xref:System.Runtime.GC)

<a id="development-select-the-collector"></a>

## Select the collector

`--gc mark-sweep` selects the synchronous, non-moving collector for interpreter
or JIT execution. This is the default and the only public collector choice.
Native compilation accepts the corresponding `--native-gc` setting.

## Native collection and suspended operations

> **Preview availability** — Native collection and diagnostics depend on the target and runtime profile.

The ARM64 runtime-async profile binds `GC.Collect()` and preserves roots from
suspended native stacks. Its other public GC counters are unbound. Conservative
scanning can retain extra objects, and collection of an abandoned frame does
not execute managed cleanup. [Native collector contract](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/aot-console/native-gc.md)

## Inspect the native runtime

On an instrumented macOS ARM64 host, the profiler can read copied GC snapshots.
A snapshot records its age and can remain stale until the next collection
boundary. [Profiling workflow](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/runtime-async/native-profiling.md)

<a id="development-diagnostic-sessions"></a>

## Diagnostic sessions

With the native diagnostics service enabled, export a session from its local
Unix socket:

```sh
python3 tools/profiler/neoclr-profiler.py --socket /private/path/neoclr-PID.sock \
  --count 100 --interval 0.1 --session capture.json
```

The session records metric units, source and snapshot age. Sampling does not
force a collection. [Enable the service and read the session format](https://github.com/marinasundstrom/neoCLR/blob/main/docs/diagnostic-session-format.md)

<a id="concurrent-collection-direction"></a>

## Experimental concurrent collection

> **Availability** — Concurrent collection is an experiment in an isolated AOT HTTP host.

The experiment traces a heap snapshot on a background worker. The owner thread
still captures and validates the snapshot and reclaims objects. If the result
is stale or the heap is under pressure, collection can fall back to synchronous
work. The [GC benchmark report](/benchmarks/gc/) compares throughput and pauses
across workloads and records the limits of each measurement.
