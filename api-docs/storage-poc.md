# Read and write a file

Write `Hello, värld!` to a file, read it back, then rewind the stream
and read the same text again. A second attempt to create the file shows
how to handle a name that already exists.

## 1. Run the example

Use a fresh working directory with a matching development SDK and runtime.
Download [Main.rvn](/samples/storage-poc/Main.rvn) and
[StoragePoc.rvnproj](/samples/storage-poc/StoragePoc.rvnproj) into that directory.
Set `NeoClrBundleRoot` to the absolute path of your
bundle and run the commands there.

```sh
export NeoClrBundleRoot=/path/to/development-sdk
mkdir -p storage-demo/examples
dotnet "$NeoClrBundleRoot/sdk/tools/rvnc/rvnc.dll" neoclr --project StoragePoc.rvnproj
core="$NeoClrBundleRoot/lib/System.Runtime.dll"
"$NeoClrBundleRoot/bin/neoclr" run bin/neoclr/StoragePoc.dll --execution interpreter \
  --system "$NeoClrBundleRoot/lib/System.runtime.neox" --object-root "$core" --module "$core"
```

## 2. Check the file and output

Open `storage-demo/message.txt`. Its contents should match both reads
in the first four lines of the [expected output](/samples/storage-poc/expected.txt).

```text
{{FILE_OUTPUT}}
```

`FileAt` gives the program an address. `CreateNew` creates the file at that
address. When the program calls `CreateNew` again, it gets `AlreadyExists`
and the original text stays intact. Use a fresh directory for each run.

## 3. Follow the second read

In `FileAccess`, the reader borrows the stream. The `true` argument to
`StreamReader.Create(input, true)` leaves the stream open when the reader
closes. The program checks for `SeekableStream` before calling `Seek(0)`.
It then creates a fresh reader at the first byte. A seek position counts
bytes, so a character like `ä` can span more than one position.

The program also lists the directory and looks up a missing file. The
listing is bounded and may change during enumeration. A lookup can still
return `NotFound` even if a name appeared in a previous listing. Mapping
a root directory does not provide a security sandbox.

[Compare disk and memory](/walkthroughs/storage-providers.html) ·
[Storage providers](storage-provider.md) · [File addresses](storage-items.md) ·
[Stream ownership](streams.md)
