# Read the same file on disk and in memory

Follow one text round trip through two storage providers. The file name and
contents stay the same. The directory you pass to the operation determines
where the bytes live.

## 1. Find the two roots

The disk provider maps `/` to a directory called `sandbox`. The memory provider gives the same
logical root its own storage. `host` and `memory` are the two providers. The code below uses helpers defined for this example.

```raven
{{STORAGE_ROOTS}}
```

## 2. Follow the write and read

Compare `RoundTrip(disk, host)` with `RoundTrip(temporary, memory)`.
Both calls create an address for `notes.txt`, write `Hello, värld!` and
read the text back. An oversized replacement then fails. Reading again
returns the original greeting. [Directory lookup and file addresses](/docs/storage-items.html)

## 3. Check the two results

In the recorded output, both `Disk` and `Memory` report `Hello, värld!`. Only the disk write creates
`sandbox/notes.txt` on the host.

```text
{{DISK_RESULTS}}
…
{{MEMORY_RESULTS}}
```

At the end, a fresh memory provider looks for the same name. The program
prints `Providers remain independent` because the file is absent there.
If you need to read a file later, keep the provider together with its path.

[Read and write a file](/docs/storage-poc.html) · [Provider contracts](/docs/storage-provider.html)
