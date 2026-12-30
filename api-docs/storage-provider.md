# Storage providers

[StorageProvider](xref:System.Storage.StorageProvider)
resolves logical paths into provider-implemented item interfaces.

| Member | Contract |
| --- | --- |
| `GetItem(path: Path) -> Result<StorageItem, StorageLookupError>` | Look up an existing file or directory without knowing its kind. |
| `GetFile(path: Path) -> Result<File, StorageLookupError>` | Look up a file; a directory returns WrongKind. |
| `GetDirectory(path: Path) -> Result<Directory, StorageLookupError>` | Look up a directory; a file returns WrongKind. |

All three calls are synchronous and may block. Missing entries return NotFound;
access, invalid-path and I/O errors are preserved. They do not create entries or
retain open content streams. Success observes current state; later access can fail.
Unsupported backing entry kinds can return WrongKind. A Path validates syntax,
not existence, authority or stable identity.

Providers may construct concrete implementations internally, but these results
expose [StorageItem, File and Directory](storage-items.md). Consumers need no
provider-specific casts. File implementations supply byte opening; the provider
interface requires neither byte methods nor text encoding helpers.

## Disk and memory sample

The platform [FileSystem](xref:System.Storage.FileSystem) implements host storage.
The [disk and memory walkthrough](/walkthroughs/storage-providers.html)
uses a disk provider rooted at a directory and an in-memory provider with
flat keys. A slash in a memory key does not create a directory. The disk
provider’s root does not prevent symlinks from leading outside it.

<a id="development-migration"></a>

## Opening file contents

StorageProvider handles lookup. File implementations own byte opening through
OpenRead and CreateNew, keeping provider resolution separate from stream lifetime.
Use the returned interface without depending on a provider's concrete class.

## Bounded enumeration

`Directory.GetItems(maxItems)` returns `Result<Sequence<StorageItem>, StorageLookupError>`.
No partial successful result is returned. FileSystem accepts 0–1024 items and at
most 64 KiB of native names, subject to host array limits. Negative bounds return
InvalidRange; count/resource overflow returns LimitExceeded. Zero succeeds only
for an empty directory. Native names are sorted ordinally before resolving items.

There is no retained enumeration handle. Enumeration and child lookup are separate
observations; concurrent removal or an unsupported child name/kind can fail the
whole operation. Symlinks follow host metadata behavior. The memory fixture lists
only direct root children and does not promise host ordering. Metadata queries,
recursive traversal and stable snapshot identity are not implied.
