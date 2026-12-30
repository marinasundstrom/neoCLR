# API contracts

Use these guides to check what a call returns, what it can change and
what happens if it fails. For a particular method signature, use the
[API reference](/docs/).

## Reading and writing data

| Question | What to expect |
| --- | --- |
| [Does a short read mean the file ended?](/docs/streams.html#contracts) | A successful read can return fewer bytes than requested. A zero result signals the end only when you asked for at least one byte. |
| [When can I reuse a buffer after cancellation?](/walkthroughs/pending-reads.html) | Wait for the operation to finish. The producer may still write to the buffer after you request cancellation. |
| [Can I check a path without opening a stream?](/docs/storage-lookup.html) | `GetKind` tells you whether a host path names a file or directory. The path can change before you open it. |
| [What if I ask for a file and find a directory?](/docs/storage-provider.html) | `GetFile` returns `WrongKind`. Use `GetItem` when either kind is acceptable. |

## Working with values

- [Indexing and slicing](/docs/sequence-access.html) explains when a slice copies elements and what happens outside the valid range.
- [Identity and equality](/walkthroughs/object-equality.html) compares two keys that carry the same data.
- [Ambiguous local times](/docs/time-zone-mappings.html) explains how to distinguish the two occurrences of a clock time when clocks move back.

## Running an application

- [Task callbacks](/docs/callbacks.html) explains when work runs and which changes a callback can see.
- [Options and reload](/docs/options.html#reload-and-ownership) explains when a configuration change reaches listeners.
- [HTTP body streams](/docs/http-body-streams.html) covers reading a response after the headers arrive.
- [Stack traces](/docs/stack-trace.html) explains what a trace captures and how long the information remains available.
