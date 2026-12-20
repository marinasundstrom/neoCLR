---
uid: M:System.Storage.FileText.AppendAllTextSync(System.String,System.String,System.Int32)
---
## Blocking UTF-8 append

The explicit synchronous alternative preserves existing content and adds no BOM
or newline. maxBytes bounds this append only. I/O failures can leave partial output;
no fsync durability or cross-writer record atomicity is promised. See the
[storage contract](/docs/storage-items.html#utf-8-append-development-2026-11-13)
and [declaration source](https://github.com/marinasundstrom/neoCLR/blob/main/runtime/System.Runtime/src/System.Runtime/System/Storage/FileText.rvn).
