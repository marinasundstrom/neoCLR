---
uid: M:System.Storage.FileText.AppendAllText(System.String,System.String,System.Int32,System.Concurrency.CancellationToken)
---
## Asynchronous UTF-8 append

Appends through bounded native work, with optional cancellation. Busy and preflight
errors leave the filesystem untouched. After admission, failure or cancellation
can leave partial output; completion waits for handle closure. No BOM, newline,
fsync durability or cross-writer record atomicity is promised.

See the [full contract](/docs/storage-items.html#asynchronous-append-development-2026-11-14)
and [declaration source](https://github.com/marinasundstrom/neoCLR/blob/main/runtime/System.Runtime/src/System.Runtime/System/Storage/FileText.rvn).
