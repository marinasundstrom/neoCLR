# Transitional async compiler protocol

These development APIs support generated Raven state machines while neoCLR builds
its application platform. They are compiler/runtime integration details and may be
deprecated or removed when runtime-owned suspension replaces generated machinery.
Use Task and await in application code; this protocol is not the future Scheduler API.

The reference includes AsyncStateMachine, TaskAwaiter and
AsyncTaskMethodBuilder&lt;T&gt; under System.Runtime.CompilerServices.

## Visibility and intended use

Application-facing Task/Promise outcomes, await behavior and I/O results should remain
independent of the machinery used to execute them. The builder and awaiter protocol
is a separate, transitional integration contract. These members are visible in current
reference metadata because generated code needs them; that visibility does not promise
a permanent custom-builder or scheduler extension API. Use matching compiler, reference
assembly and runtime versions when working with this protocol.

TaskQueue is also currently public and supported within its documented limits, but
remains transitional. The selected direction is to make task queues implementation
details: application and language scheduling contracts must not require queue identity,
storage or manual draining. This is a migration direction, not removal in the current
reference assembly. The selected direction now includes a managed Scheduler API
backed by runtime scheduling, with Task/Promise remaining managed. Scheduler members
are not yet selected or implemented.
Private scheduler records, wakeups and callback/frame handoffs
are implementation details. No saved runtime frames are implemented by the current
scheduler. The goal is to support useful APIs with generated state machines now while
allowing runtime-owned suspension later; it is not a prerequisite for those APIs.

## State ownership

The builder remains a class with shared completion storage. The development
reference exposes `Start<TState>(ref TState)` and
`AwaitOnCompleted<TAwaiter,TState>(ref TAwaiter, ref TState)`. The importer specializes
these calls for admitted application state machines, including the bounded generic-method path,
and target Task awaiters; it does not execute declaration-only reference assembly bodies.

Start invokes MoveNext against the existing state storage. A struct is copied into
one box when its first await is pending; later continuations reuse that owner.
The builder's SetStateMachine, HasStateMachine and GetStateMachine methods support
that handoff. GetStateMachine faults if used before retention. SetResult and
SetCancelled clear the retained owner before publishing completion. No frame-backed
managed reference is retained in a callback or field.

Bootstrap library metadata retains its by-value Start/AwaitOnCompleted helpers;
application metadata exposes the validated ref projection. This is a bounded bridge
protocol; generic methods on nongeneric owners are supported, but arbitrary custom
builders remain outside the established scope. Nongeneric instance async methods
inside bounded generic classes are also supported; generic methods on generic
owners remain an importer limit.
The heap policy remains the default until wider validation justifies changing it.
A value state does not eliminate Promise, Task, dispatcher or continuation allocations.

## Continuation member

`TaskAwaiter.OnCompleted(callback: Func<System.Void>)` registers a continuation on
the awaited operation's dispatcher. It returns no result. Task implements this
contract. RavenDoc includes this Func&lt;Void&gt; signature alongside the other builder
members. See the [callback reference](callbacks.md) for continuation behavior.

## Errors and limits

Cancellation completes the output task as cancelled. Task<Result<T,E>> carries
recoverable errors as values; terminal Faults remain terminal. The protocol does
not add CLR exceptions, ExecutionContext, thread affinity or runtime suspension.
By-reference value receivers and class field addresses are verified managed references:
null field addressing faults, access rules still apply, and interior references root
their heap owner for GC. Raw or frame-backed addresses cannot become heap fields.


## Erased task completion (development, 2026-12-10)

`System.Concurrency.Tasks.TaskCompletion` is implemented by `Task<T>` for adapters
that cannot name the result type. It extends
`TaskAwaiter` without changing the existing custom-awaiter contract.

| Member | Contract |
| --- | --- |
| `OnCompleted(callback: () -> unit)` | Inherited completion notification using the task's dispatcher. |
| `IsCancelled: bool` | Observe cancellation after the completion notification. |
| `GetResultValue() -> Object?` | Read a successfully completed result; boxes values, retains reference identity and null. |

`Task<T>.GetResultValue()` exposes the same operation. It does not wait or convert
cancellation into a value. Reading pending/cancelled tasks terminates just like the
existing GetResult; adapters must wait for notification and inspect IsCancelled
first. Typed application code should use `await`. This is a deliberate erased-value
extension to the .NET typed-awaiter baseline, not a change to ordinary await,
exception or scheduler semantics. See the [design and independent qualification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/task-completion-20261210/README.md).
