---
uid: N:System.Concurrency.Tasks
---
## Waiting for a result

Use `await` to get the result of a task. A task may already have completed
when you receive it. Starting a task does not guarantee a separate thread.

See [tasks and async](/features/tasks/) for a complete example and
[task callbacks](/docs/callbacks.html) for queue ordering and shared state.
