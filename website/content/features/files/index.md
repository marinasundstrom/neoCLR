# Files, storage and streams

Use `System.Storage` to read and write files. For a small UTF-8 file, a single
call can read its text and enforce a size limit.

## Read a message

Save `Hello, värld!` in `message.txt` in the program’s working directory.
This program prints the greeting. A missing file or one larger than 4096 bytes
produces a `FileReadError`.

```raven
import System.*
import System.Storage.*
import System.Storage.FileText.*

func Main() -> Result<(), FileReadError> {
    let message = ReadAllTextSync("message.txt", 4096)?
    Console.WriteLine(message)
    return Ok(())
}
```

<a id="example"></a>

## Resolve a directory and work with files

To create the file as well, the [storage sample](../../docs/storage-poc.html)
opens a directory through `FileSystem("storage-demo")` and passes it to
`Explore`. The same operations work with the
[in-memory provider](../../docs/storage-experiment.html). The sample prints:

```text
Created message.txt
Read: Hello, värld!
```

Inside `Explore`, three operations answer different questions:

| Operation | What happens for this file |
| --- | --- |
| `directory.FileAt("message.txt")` | Returns a file address even before the file exists. An invalid child name yields `InvalidPathError`. |
| `file.CreateNew()` | Opens an output stream for a new file. The sample's second attempt fails and preserves the existing message. |
| `directory.GetFile("missing.txt")` | Checks the provider and returns a lookup failure. A successful lookup of an existing file still leaves open errors for the caller to handle. |

Storage lookup and open operations are immediate. Reading and writing stream
content is asynchronous. [Toolchain setup](../../try/)

## Paths and lookup

Path.Parse validates logical slash-based syntax and preserves accepted spelling.
Equality and hashing use that spelling, not filesystem identity, case folding or
Unicode normalization. Providers decide how a valid Path resolves. Other APIs can
accept text without requiring callers to adopt Path universally.

Use directory lookups for relative paths and provider lookups for absolute paths. The directory string overload takes one child name. `GetItems` returns a bounded synchronous snapshot.

[Path API](../../docs/api/System.Storage.Path.html) · [Storage items](../../docs/storage-items.html)
· [Provider contract](../../docs/storage-provider.html) · [Lookup](../../docs/storage-lookup.html)

## Byte and text I/O

FileInputStream and FileOutputStream provide bounded reads and writes, exclusive
creation and explicit close. InputStream and OutputStream express separate
capabilities; optional seekability is separate. MemoryStream provides in-memory
byte storage. Callers retain buffers until settlement. Reads may be short; successful writes cover the requested range.

After `file.OpenRead()` succeeds, the sample borrows its input stream:

```raven
            let reader: TextReader = StreamReader.Create(input, true)
            let text = await reader.ReadToEnd(64)
            reader.Close()
            ShowText("Read: ", text)
```

`ReadToEnd` decodes strict UTF-8 by default and returns `Result<string, TextReadError>`. Invalid bytes produce a read error. The successful result contains the complete decoded text. Passing `true` for `leaveOpen` keeps the stream available after closing the reader. If the stream implements `SeekableStream`, the sample seeks back to zero and reads the message again.

[Streams and ownership](../../docs/streams.html) · [Console](../console/)

<a id="limits"></a>

<a id="selected-text-encodings-development"></a>

<a id="default-arguments-development"></a>

### Default arguments

Omitting the cancellation token uses a non-cancellable default. Pass a token when the caller needs to cancel a pending operation. See the [parameter defaults reference](https://github.com/marinasundstrom/neoCLR/blob/main/docs/parameter-defaults.md#runtime-api-consolidation-2026-10-30).

## Selected text encodings

StreamReader and StreamWriter accept an [Encoding](xref:System.Text.Encoding), with
UTF-8 as the default. `Encodings.Ascii` selects strict ASCII. Both adapters retain
the leaveOpen option. Lines are recognized after decoding; unsupported ASCII output
fails before writing. StreamWriter uses bounded encoder output and
provides Finish to observe final conversion bytes/errors. Flush handles the stream;
Close releases ownership. Await Finish and Flush explicitly when required before
Close. See [selected encoding contracts](../../docs/streams.html#text-and-json-adapters).

## Behavior and limits

Compared with .NET Stream capability flags, separate interfaces express readable,
writable and seekable operations at the cost of more contracts and adapters.
Storage paths describe provider addresses rather than universal native file identity.

Directory enumeration is synchronous. Writes are not
transactional or guaranteed atomic, and a failure after opening may leave partial
output. Flush does not promise durable storage. Memory and host providers can have
different bounds and supported operations.

<a id="direction"></a>

<a id="physical-file-watching-development"></a>

## Physical file watching

> **Preview availability** — The file watching and default argument examples use the development libraries.

`System.IO.FileSystemWatcher` watches a physical directory and delivers callbacks
on the invocation completion queue. It supports filename filters, recursive watching,
creation/change/deletion/rename notifications, errors and explicit disposal.
System.Storage retains its provider-based File/Directory model.

Use `watcher.Subscribe(callback)` to receive `FileSystemNotification`. Match its
Created, Changed, Deleted, Renamed and RescanRequired cases; rename payloads always
contain old and new paths. Dispose the returned registration to release the callback.


The [configuration watcher sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/file-watcher/src/FileWatcherDemo/Main.rvn) watches one file, `appsettings.json`. It subscribes before the initial read. When the file changes, a short timer groups notifications and the callback reads the current contents. On success it prints the new `Message`. If the file was deleted or contains invalid JSON, the failed reload keeps the previous settings.

Notifications can be duplicated or lost. The sample handles `RescanRequired` by scheduling the same read. See the [watcher reference](../../docs/file-system-watcher.html) for platform support, rename events and disposal.

## Possible directions

A file catalog can guide richer metadata queries, freshness rules and enumeration.
Async stream ownership and provider-neutral information need concrete use cases.
Windows/Unix path normalization and broader attributes remain open design work.

[Related proposals](../../proposals/#io)

<a id="feedback"></a>

## Reference and feedback

[System.Storage](xref:System.Storage) · [System.IO](xref:System.IO)

Report a small program, toolchain revision, expected behavior and observed output.
See [how to contribute](../../#feedback).
