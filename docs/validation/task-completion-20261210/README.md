# Erased task completion — 2026-12-10

Task<T> implements the new TaskCompletion interface for infrastructure that
cannot statically name T. The interface extends the unchanged TaskAwaiter callback
contract, exposes IsCancelled, and reads an already successfully completed boxed
value through GetResultValue. Typed application code continues to use await.
Reference identity and null are preserved. Reading pending/cancelled tasks retains
Promise.Read/GetResult's terminal contract; adapters observe completion and check
cancellation first.

Compared with [.NET's typed awaiter result](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.compilerservices.taskawaiter-1.getresult),
this adds an explicit erased-value infrastructure contract. It avoids requiring
native reflective method invocation or enumerating closed Task<T> variants. Costs
include the public infrastructure interface and boxing value results. Adapter
promises/callbacks have their own allocation costs; no performance gain is claimed.
Custom TaskAwaiter implementations do not acquire any new members. No compiler
source, Runtime Contract option or CLI encoding changes are needed.

[Main.rvn](Main.rvn) is an independent consumer without Neo.Web types. It checks
scalar boxing, reference identity, null, unit completion, cancelled-state
observation and pending asynchronous callback-to-await transfer. The native
executable [returns 42](native.json) with the matching source core and stable
Raven-main compiler 544e0ed8a. [Build inputs](build.json.gz) include artifact and
toolchain hashes. This slice depends on the separately qualified native value-array
fix; it does not claim full HTTP pipeline qualification.

The API snapshot for this slice uses the new System.Runtime image and a rebuilt
Neo.Web from committed source, preserving its old API until the later Web slice.
TaskCompletion and Task<T>.GetResultValue are included in native RavenDoc selection.
