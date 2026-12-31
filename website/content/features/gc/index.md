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

The default collector, `mark-sweep`, pauses execution while it reclaims
unreachable objects. It keeps live objects in place. This is the only public
choice for `--gc` and its native compilation counterpart, `--native-gc`.

<a id="native-collection-and-suspended-operations"></a>

## What happens while a task waits?

> **Preview availability** — Native collection and diagnostics depend on the target and runtime profile.

On the ARM64 runtime-async profile, a task can suspend while a collection
runs. The task can still use the objects it needs when it resumes. You can
call `GC.Collect()` on this profile. The other public GC counters are unavailable.

<a id="inspect-the-native-runtime"></a>

<a id="development-diagnostic-sessions"></a>

## Diagnostic sessions

> **Development only** — Attaching the profiler requires an instrumented
> macOS ARM64 host. Installed bundles omit the attachment tools.

Enable the native diagnostics service on that host.
Use its local socket to record a session. Replace the socket path with your
process’s path.

```sh
python3 tools/profiler/neoclr-profiler.py --socket /private/path/neoclr-PID.sock \
  --count 100 --interval 0.1 --session capture.json
```

<a id="concurrent-collection-direction"></a>
<a id="experimental-concurrent-collection"></a>

Check the snapshot age in `capture.json`. Reading a sample does not force a
collection. Several samples can show the same heap count because the host
has yet to refresh the snapshot. See the [attachment instructions](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/runtime-diagnostics/README.md)
for setup and the [GC benchmarks](/benchmarks/gc/) for pause measurements.
