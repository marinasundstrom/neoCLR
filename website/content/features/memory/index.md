# Spans and memory

> **Preview availability** — The equality rules for memory views describe the development libraries.

Choose a buffer type by the access and lifetime it needs. `Span<T>` and
`ReadOnlySpan<T>` borrow contiguous storage for immediate work. `Memory<T>` and
`ReadOnlyMemory<T>` retain a storage owner and a window, so they can be stored in
objects and kept across asynchronous operations.

Call `.Slice(start, length)` to narrow a span. A `ReadOnlySpan<T>`
stays read-only when sliced.

## Share storage explicitly

Start with four bytes. The memory covers all four, the span covers the middle two, and its tail begins at the third byte of the array.

```raven
{{MEMORY_WINDOW_SAMPLE}}
```

`tail[0] = 99b` changes `data[2]` from 30 to 99. Reading that byte through the read-only span or through a span borrowed from `memory` also gives 99. The sample then copies just that byte and writes through the original window again:

```raven
    let copy = observed.ToArray()
    window[1] = 42b
```

The copy still contains 99. The read-only view now sees 42 because it shares storage with the writer. [See the complete buffer example](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/native-spans/Main.rvn).

| Type | Access | Lifetime |
| --- | --- | --- |
| `Span<T>` | Read and write | Immediate borrowed access; cannot be stored on the heap or retained across suspension |
| `ReadOnlySpan<T>` | Read | The same borrowed lifetime rules |
| `Memory<T>` | Read and write through a borrowed span | Retained owner, offset and length; can cross `await` |
| `ReadOnlyMemory<T>` | Read through a borrowed span | The same persistent ownership, without writable access through this view |

Bounds are checked. Empty windows are valid, including at the end of storage.
Invalid indexing and slicing fault; they do not clamp the requested range.
`Index` and `Range` support from-end positions and half-open array windows.

## Put the right type at the boundary

Use a span when the callee needs the buffer only during the call. Use memory
when it must retain the buffer. Arrays convert implicitly to both. APIs that
need an owned array can still declare an array parameter.

Borrowed views keep immediate parsers and codecs from creating temporary arrays.
Persistent views let asynchronous socket and TLS operations retain exactly the
selected bytes and their owner. Callers must keep borrowed input stable until an
operation finishes and avoid competing writes to pending receive destinations.
GC reachability provides lifetime, not exclusive access.

HTTP memory content retains `ReadOnlyMemory<byte>`; response construction retains
the supplied content producer instead of converting a sequence into a new body.
JSON byte parsing and UTF-8 decoding borrow slices, materializing owned results
where needed. Shared stream interfaces still have array-based contracts; their
coordinated migration remains open. These integrations reduce specific copies,
not every allocation in an HTTP or JSON operation.

Two persistent views of the same owner, offset and length compare equal, even across writable and read-only projections. Changing an element leaves that region identity and its hash intact. See the [Object contract](../../docs/objects.html#persistent-memory-regions).

## Text keeps its own semantics

A String owns UTF-8 bytes, while Character represents a grapheme rather than a storage
unit. String indexing and slicing remain text operations. `String.Utf8Bytes`
exposes a borrowed readonly byte view for byte-oriented work without a conversion
array; it does not change the string's grapheme indexing contract.

## Qualified scope

The interpreter supports all four view types. Current native JIT/AOT qualification
covers byte windows, checked indexing and mutation, nested ranges, readonly UTF-8
views, owner retention through collection, and persistent views across suspension.
Socket and TLS integration includes completion, cancellation and selected-window
checks. Other native element specializations remain unqualified.

[Type and member reference](../../docs/memory-views.html) ·
[Reference and value types](../types/) · [Arrays](../arrays/) · [HTTP](../web/) · [Garbage collection](../gc/) ·
[Implementation and evidence](https://github.com/marinasundstrom/neoCLR/blob/main/docs/memory-view-library-audit.md)
