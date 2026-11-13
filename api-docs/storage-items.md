# Storage item interfaces

[StorageItem](xref:System.Storage.StorageItem) has
two permitted interface branches: [File](xref:System.Storage.File) and
[Directory](xref:System.Storage.Directory). Providers implement these branches;
the common model does not require native files, handles or filesystem attributes.

Both branches inherit Name and Path, which return represented state without a new
storage query. A Path describes an address in a provider namespace; it does not
establish access or stable identity. Callers depend on the interfaces rather than
constructing File or Directory themselves.
Provider methods return the interfaces, even when they instantiate concrete classes
internally. StorageProvider.GetFile returns Result<File, StorageLookupError> and
GetDirectory returns Result<Directory, StorageLookupError>. The sample obtains its
root through GetDirectory; consumer functions accept Directory.
Generic item lookup and enumeration must preserve the same boundary.

The Raven compiler and strict CIL importer enforce the closed root. Providers may
implement File/Directory, but an unrelated third StorageItem branch is rejected.
The importer also rejects a raw CIL third branch that bypasses Raven. Raw neoIL does
not enforce this compiler metadata; closure is not a native runtime security boundary.

## Current operations

| Interface member | Contract |
| --- | --- |
| `File.OpenRead()` | Open existing bytes as an InputStream or return StreamError. Close the successful stream. |
| `File.CreateNew()` | POC operation for exclusive creation at an address; no overwrite. Returns OutputStream or StreamError. |
| `Directory.GetItems(maxItems)` | Return a bounded snapshot of direct child StorageItem interfaces or an error; never silently truncate. |
| `Directory.GetItem(relativePath)` | Look up either child kind, retaining directory context. |
| `Directory.GetDirectory(name or relativePath)` | Look up a child directory; string accepts one name, Path accepts relative segments. |
| `Directory.FileAt(name)` | POC operation constructing a child File address without I/O; invalid names return StorageLookupError.InvalidPath. |
| `Directory.GetFile(name)` | Resolve one child name and explicitly look up its file. |
| `Directory.GetFile(relativePath)` | Resolve a relative Path, including nested segments; reject absolute inputs. |

Operations are currently synchronous. Read/write counts can be partial. Creation
is not a transaction; a later write failure can leave an empty or partial file.
See the [stream contract](streams.md).

FileSystem owns internal host File/Directory implementations. The tested
[sample](storage-experiment.md) retains ProviderFile/ProviderDirectory for its
memory comparison and address-only fixtures. Its
Directory implementation handles `/` and `.` prefixes without doubling separators;
`.` lookup normally returns WrongKind. String traversal accepts one child name.
The memory fixture uses flat keys and does not model a full directory hierarchy.

StorageProvider resolves GetItem/GetFile/GetDirectory. GetItem returns the
common StorageItem interface; byte opening belongs to File implementations.
Relative Directory.GetDirectory/GetItem and bounded GetItems are implemented.
FileSystem supplies the host-backed implementation.
FileAt/CreateNew remains a provisional creation model. Async
interaction needs scheduling and cancellation contracts before claiming nonblocking I/O.

## Additional information

Information and attributes should be queryable through storage objects without
tying the common model to filesystem-specific flags. Typed information, optional
capabilities and extensible queries remain alternatives. Availability, absent
values, failures and freshness need explicit contracts. No general attribute-query
API is implemented yet.

<a id="development-migration"></a>

## Choosing the storage API

Use StorageProvider to look up an item, then use File or Directory for operations
on it. Providers supply the concrete implementations. For direct whole-file text
operations on a host path, use System.Storage.FileText rather than a provider.

## Static native text helpers

[FileText](xref:System.Storage.FileText) accepts native strings independently of any
storage provider. Calls block, open and close their own handle, and return expected
failures as values. UTF-8 byte limits count bytes, not characters. Negative limits
return InvalidLimit; zero permits empty content. Empty paths and NUL return
InvalidPath. Missing paths/parents, permissions and non-regular files have dedicated
cases; remaining failures return ReadFailed or WriteFailed. Reads reject invalid
UTF-8 and preserve a BOM as text.

`FileText.ReadAllText(path: string, maxBytes: int) -> Result<string, FileReadError>`
is covered by the generated member reference.

## WriteAllText

`FileText.WriteAllText(path: string, text: string, maxBytes: int) -> Result<unit, FileWriteError>`

- `path`: native destination path, with host resolution rules.
- `text`: text encoded as UTF-8; no BOM is added.
- `maxBytes`: nonnegative maximum encoded byte count.
- Result: success unit, or InvalidLimit, InvalidPath, NotFound, AccessDenied,
  NotRegularFile, TooLarge or WriteFailed.

Creates a missing file or truncates/replaces an existing regular file's contents.
An invalid limit or oversized text is rejected before modification. A later I/O
failure can leave empty or partial output; writes are not atomic replacement and
do not promise durability. Parent directories are not created.

RavenDoc includes this unit-valued Result signature in the generated reference;
this entry explains its write and error contract.

Development native coverage: FileText.WriteAllText is available through the ARM64
POC's explicit file-output binding. FileText.ReadAllText also has a bounded strict
UTF-8 binding. Development Windows console/HTTP profiles now admit that existing
input binding, with wide native paths and handle closure before decoding; target
package qualification is tracked in the [Windows host record](https://github.com/marinasundstrom/neoCLR/blob/main/docs/windows-native-host.md#bounded-utf-8-file-input-2026-10-30-development).
Windows native file output remains unsupported by those profiles. Byte bounds, preflight preservation and Result contracts are unchanged;
these are synchronous host operations, not a general stream/provider backend.
[Native validation and limitations](https://github.com/marinasundstrom/neoCLR/blob/main/docs/file-output.md#native-compilation-development-2026-10-08).

## Design comparison

The .NET/WinRT comparison separates a storage object from its opened stream. Here
File and Directory are interfaces, so providers can supply implementations without
inheriting native filesystem classes or caching rules. This supports common
consumers across storage kinds; the costs are interface dispatch and explicit
contracts for provider differences. Metadata freshness, item identity and async
opening remain open. The initial POC still exposes address factories; interface
migration alone does not finish the proposal's resolved-item model.

## UTF-8 append (development, 2026-11-13)

`FileText.AppendAllText(path: string, text: string, maxBytes: int) -> Result<Void, FileWriteError>`
appends UTF-8 bytes to a regular file, creating it if absent. It preserves existing
content, adds neither BOM nor newline, and applies maxBytes to this append only.
Validation and error cases follow WriteAllText; missing parent directories are not
created. Appends block, may leave a partial write on failure, and promise neither
fsync durability nor whole-record multiwriter atomicity. Use a matching runtime,
code generator and native file-output adapter. macOS interpreter/JIT/AOT are
qualified; Windows adapter support is implemented but not exercised in this slice.
