# Read the same file on disk and in memory

Follow one text round trip through two storage providers. The file name and
contents stay the same. The directory you pass to the operation determines
where the bytes live.

## 1. Find the two roots

[Open the storage example](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.11/docs/experiments/storage-provider) and open
`Main.rvn`. In `Main`, the disk provider maps the logical root `/` to a
directory called `sandbox`. The memory provider gives the same logical root
its own storage.

```raven
let root = RequirePath("/")
let disk = RequireDirectory(host, root)
let temporary = RequireDirectory(memory, root)
```

## 2. Follow the write and read

Compare `RoundTrip(disk, host)` with `RoundTrip(temporary, memory)`.
Both calls create an address for `notes.txt`, write `Hello, värld!` and
read the text back. An oversized replacement then fails. Reading again
returns the original greeting. [Directory lookup and file addresses](/docs/storage-items.html)

## 3. Check the two results

The example’s `expected.txt` shows the greeting under both `Disk` and
`Memory`. At the end, a fresh memory provider tries to read the same name.
The missing file confirms that memory providers have independent contents.

For the macOS ARM64 run, extract the runtime, Raven SDK and source archives from [Preview 11](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.11). Set `NeoCLRRoot` to the extracted runtime directory and `RavenSdkRoot` to the extracted SDK directory. Run from `docs/experiments/storage-provider` in the extracted source tree:

```sh
export NeoCLRRoot RavenSdkRoot
dotnet msbuild StorageExplorer.rvnproj
mkdir sandbox
"$NeoCLRRoot/bin/neoclr" run bin/neoclr/Debug/App.neoil --system "$NeoCLRRoot/lib/System.neoil"
cat sandbox/notes.txt
```

The program ends with `Providers remain independent`. The file contains
`Hello, värld!`. Use a fresh directory for a second run because the byte-stream
part of the sample creates its file exclusively. [Provider contracts](/docs/storage-experiment.html)
