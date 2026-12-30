# Task callback methods

Use `Post` to queue work, `OnCompleted` to react to a task finishing,
and `Task.Run` to start work and receive a task. A callback with the
type `Func<System.Void>` returns the unit value.

See [Tasks](/features/tasks/) for examples of waiting for a result.

## TaskQueue.Post

`func Post(callback: Func<System.Void>)`

Append a callback to the queue without executing it. A queue pump processes work
in FIFO batches. Work posted by a running callback joins the next batch. This does
not start a thread or make blocking work nonblocking.

## TaskQueue.Run

`func Run(callback: Func<System.Void>)`

Run the supplied callback, then drain this queue until it is empty. Recursive
pumping is a runtime fault. A fault stops execution; this API is not an exception
recovery boundary. While `Run` or `Drain` is active, new promises and async methods use the nearest
active queue. `Promise<T>(queue)` instead uses the queue supplied explicitly.

## Task&lt;T&gt;.OnCompleted

`func OnCompleted(callback: Func<System.Void>)`

Register a callback for either terminal state. When the promise completes or is
cancelled, it posts the callback to its associated queue. Registration after a
terminal transition also posts the callback; it never calls it inline.

The callback receives no argument. Inspect `Outcome` to distinguish completion and
cancellation. `GetResult()` faults for a cancelled or pending task. Application code
normally uses `await` or outcome patterns; this method also serves the compiler's
await protocol.

<a id="taskrun-development"></a>

## Task.Run

`Task.Run(callback)` submits work with shared lexical captures. Its overloads accept
`Func<unit>`, `Func<T>` and `Func<Task<T>>`, returning `Task<unit>` or `Task<T>`.
The task-returning overload follows the inner value or cancellation. It does not
return `Task<Task<T>>` unless you explicitly select the value overload with a task
as its result type.

A blocked host call can let other tasks progress. Do not rely on parallel
execution of CPU work or on a particular thread. Coordinate shared writes.

Run uses the default dispatcher, even from a custom queue. Pending awaits retain the
existing producer-queue behavior. An inner task using a custom queue still requires
that queue to be pumped. Ordinary task GetResult remains a nonblocking read.

Entry completion drains submitted native work and continuations. Faults fail the
invocation and request sibling shutdown; there is no task exception/error carrier.
Host cancellation and shutdown are cooperative and cannot interrupt arbitrary native
calls. No per-call cancellation-token overload is added in this slice.

See the [task feature page](/features/tasks/#task-run) for the compiled example.

Importing `System.Concurrency.Tasks.*` supports `Task.Run` alongside `Task<T>` without an alias.
Inline multi-statement value callbacks infer their result with or without explicit
Run type arguments; a typed `Func<T>` local is optional. Direct `Task<unit>` awaits,
typed awaits and async unwrapping use the ordinary Task protocol with the matching
development compiler.

Mutable scalar locals in ordinary async callers share storage with their callbacks
across suspension; awaiting the writer exposes its updated value to the caller.
Captured objects retain identity and mutations. This does not make concurrent
read-modify-write operations atomic.

Generic methods on nongeneric owners support shared captures across suspension,
including value/text results and shared array/object identities. Their constructed
state-machine/closure types use checked generic application import. Async methods
inside generic classes, nested async-lambda-owned locals and iterator capture shapes
remain outside this established surface. See the [focused development evidence](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/task-run/README.md#generic-async-application-import).
