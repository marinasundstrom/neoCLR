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

For example, an asynchronous socket read can retain a window into the caller’s
byte array. Keep that region available until the read finishes and avoid
writing to it while the operation is pending. [Socket buffer example](../networking/#memory-windows)

Two persistent views of the same owner, offset and length compare equal, even across writable and read-only projections. Changing an element leaves that region identity and its hash intact. See the [Object contract](../../docs/objects.html#persistent-memory-regions).

## Text keeps its own semantics

A String owns UTF-8 bytes, while Character represents a grapheme rather than a storage
unit. String indexing and slicing remain text operations. `String.Utf8Bytes`
exposes a borrowed readonly byte view for byte-oriented work without a conversion
array; it does not change the string's grapheme indexing contract.

<a id="qualified-scope"></a>

## Choosing a view for native execution

The interpreter supports all four views. For JIT and AOT, byte windows have
been verified. Check the [memory view reference](../../docs/memory-views.html)
before relying on other element types.
