# Check whether a path is a file or directory

System.Storage.Metadata queries the kind of a host path without opening its contents
or retaining a stream handle. Use it for direct filesystem lookup; use StorageProvider
when paths belong to an application-selected provider.

- [Metadata](xref:System.Storage.Metadata): `GetKind(path: string) -> Result<EntryKind, StorageLookupError>`.
- [EntryKind](xref:System.Storage.EntryKind): non-flags enum values File (1) and Directory (2). Zero is unnamed.
- [StorageLookupError](xref:System.Storage.StorageLookupError): InvalidPath, NotFound,
  AccessDenied, WrongKind and IoFailure cases.

```raven
import System.*

match System.Storage.Metadata.GetKind(".") {
    Ok(let kind) => {
        if kind != EntryKind.Directory {
            Panic("Directory metadata lost its kind")
        }
    }
    Failure(let error) => Panic(error.ToString())
}
```

This fragment is compiled in the sample's LookupContracts check. Native paths use
host rules; relative strings resolve against the process working directory. The
Path value object is useful within Storage, but is not mandatory for this API or
for file-stream Open/CreateNew. A caller can optionally parse and pass Path.Text;
logical provider roots are meaningful only through the provider's resolver.

GetKind follows symbolic links. Empty/NUL-containing paths return InvalidPath,
missing or dangling targets return NotFound, denied metadata access returns
AccessDenied, and other host failures return IoFailure. Filesystem objects other
than regular files and directories return WrongKind. Host service policy can reject
execution separately; typed I/O errors do not override host authority. The call may
block and does not imply permission to read or write contents.

Success is a point-in-time observation. A file may disappear, change kind or be
replaced before the next open. Existing handles can retain different contents from
those reached by the same address later. Neither EntryKind nor lexical Path equality
provides stable item identity. There is no metadata cache, content read, open-file
budget consumption or sandbox guarantee in this wrapper.

Use [StorageProvider](storage-provider.md) when the application chooses
the backing store. Use `GetFile` to require an existing file and `FileAt`
to describe a destination that may not exist yet.

A lookup follows links. Even after a successful lookup, handle errors when
you open the path. Another process can move or replace the item in between.
