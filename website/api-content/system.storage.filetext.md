---
uid: N:System.Storage.FileText
---
## Bounded UTF-8 file operations

> **Preview availability** — This API uses the development libraries.

`AppendAllText` returns `Task<Result<Void, FileWriteError>>` and
performs I/O on bounded native workers. It accepts an optional cancellation token.
`ReadAllTextSync`, `WriteAllTextSync` and `AppendAllTextSync` are the explicit
blocking alternatives. The Sync renames are breaking changes.

All operations take explicit UTF-8 byte limits. Append's limit applies to that
write, not the existing file. No BOM or newline is added. Expected failures use
Result; asynchronous cancellation cancels the task. Busy rejects admission without
filesystem effects. Later I/O failure or cancellation can leave partial output.

See the [complete file contract](/docs/storage-items.html#asynchronous-append-development-2026-11-14)
for parameters, limits, cancellation, ownership and native-host requirements.
Use [streams](/docs/streams.html) for incremental processing or
[storage providers](/docs/storage-provider.html) for provider-owned resources.
