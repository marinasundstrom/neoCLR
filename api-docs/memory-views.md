# Spans and persistent memory

Development migration, 2026-12-20. Update borrowed type annotations to
`Span<T>` and `ReadOnlySpan<T>`. Rebuild against matching libraries.
Keep using `.Slice(...)` for a smaller view. For an array, `data[1..^1]`
borrows its middle elements. A span over those elements can be narrowed
again with `window.Slice(1)`.

Development APIs authored in Raven (`System.Runtime`). The interpreter provides
checked zero-copy storage. Native JIT/AOT supports array-backed byte views of all
four kinds: conversion from arrays, default values, length and integer/Range
windows. Borrowed byte slices support indexing, writable updates, readonly
conversion, borrowing from persistent views and ToArray. Persistent byte memory
also supports object-field storage and managed suspension across pending awaits
with owner tracing and explicit collection. Native I/O completion ownership is
not yet qualified. Other element types remain interpreter-only. UTF-8 string views now also support
native JIT/AOT readonly access, nested byte windows, copying and decoding. Array
range syntax returns `Span<T>` and shares storage; use ToArray() for an explicit
copy. `Memory<T>` and `ReadOnlyMemory<T>` retain managed backing storage and may be
stored in objects and carried across asynchronous operations.

## `Span<T>`

A borrowed writable contiguous view. `T[]` converts implicitly to `Span<T>`.
Copying the view shares its storage; converting does not copy elements.

- `Length: int`: number of elements; `IsEmpty: bool`: whether Length is zero.
- `self[index: int]: T` and `self[index: Index]: T`: read or replace one element.
- `self[range: Range]: Span<T>`: a receiver-relative zero-copy window.
- `Slice(start: int)`, `Slice(start: int, length: int)`, `Slice(range: Range)`:
  explicit window operations supplied by `System.SpanOperations<T>` extensions.
- `ToArray(): T[]`: an independent shallow copy. This operation allocates storage.

## `ReadOnlySpan<T>`

A borrowed readonly contiguous view. `T[]` and `Span<T>` convert implicitly to
`ReadOnlySpan<T>` without copying. There is no reverse conversion.

- `Length: int` and `IsEmpty: bool` have the same meaning as on Span.
- `self[index: int]: T` and `self[index: Index]: T` are getter-only.
- `self[range: Range]: ReadOnlySpan<T>` returns a readonly zero-copy window.
- `Slice(start: int)`, `Slice(start: int, length: int)`, `Slice(range: Range)`
  return ReadOnlySpan windows.
- `ToArray(): T[]` creates an independent shallow copy.

Readonly restricts this access path. Another writable alias may change the
underlying elements, and those changes remain visible through readonly views.
Element reads return values, not writable element references.

## `Memory<T>` and `ReadOnlyMemory<T>`

Ordinary value types representing an owner, offset and length. They retain the
actual managed backing owner; copying a window does not copy elements. Unlike
slices, persistent windows can be stored in fields and carried across `await`.
They do not synchronize concurrent reads or writes.

Both types provide:

- `Length: int` and `IsEmpty: bool`.
- `Slice(start: int)`, `Slice(start: int, length: int)` and `Slice(range: Range)`.
- `self[range: Range]`, returning the same persistent type.
- `ToArray(): T[]`, allocating an independent shallow copy.

Arrays convert implicitly to either persistent type. `Memory<T>` converts to
`ReadOnlyMemory<T>`. For synchronous element access, `Memory<T>` converts to
`Span<T>` or `ReadOnlySpan<T>`; `ReadOnlyMemory<T>` converts to `ReadOnlySpan<T>`.
There is no conversion from a borrowed slice to persistent memory, or from a
readonly window to a writable window. Persistent types have no element indexer:
the API accepting an element buffer declares Span or ReadOnlySpan, and the
implicit conversion borrows the window at that call boundary. This serves the
same purpose as .NET Memory.Span without requiring a public AsSlice adapter.

```raven
func ReplaceFirst(buffer: Span<int>) {
    buffer[0] = 42
}
let data = [10, 20, 30]
let memory: Memory<int> = data
ReplaceFirst(memory[1..])
```

## Persistent region equality

Development `Equals(Object?)` and `GetHashCode()` compare the backing owner, offset
and length. Writable and readonly memory of the same element type can describe an
equal region. Mutating elements does not change its hash; equal contents in separate
arrays do not make their views equal. Empty windows retain their owner and offset,
and differ from default ownerless memory. Exact type tests and unboxing still retain
the writable/readonly nominal distinction.

These inherited Object calls box, even with direct method syntax. A typed nonboxing
contract remains a follow-up. Native qualification covers byte views; borrowed slices
remain unboxable. `ToString()` provides diagnostic type text, not byte decoding.
[Region and GC qualification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/memory-object/README.md).

## Bounds, lifetime and errors

Start/count arguments are relative to the view. Negative or excessive indexes,
reversed ranges and out-of-bounds windows fault; bounds are never clamped. A
zero-length window at Length is valid. Null arrays convert to empty views. Default
views are empty. Reading an uninitialized array element faults.

Range-based and integer slicing both report IndexOutOfRange for invalid bounds.
Development compatibility note: Range.GetOffsetAndLength previously reported
UserFault; its callers now receive the same terminal bounds category as integer
slicing. TryGetOffsetAndLength continues returning Failure(InvalidRangeError).

Spans cannot be stored in ordinary fields, arrays or boxed objects, used as
ordinary generic arguments, captured by functions, or retained across suspension.
The interpreter conservatively checks resident values, including dead locals.
Returning a view borrowed from caller or heap storage is supported synchronously;
returning a view of callee-owned frame storage faults. Views trace their backing
owners while live. No raw-pointer ABI or native performance guarantee is implied.

## String.Utf8Bytes

`String.Utf8Bytes: ReadOnlySpan<byte>` shares the immutable UTF-8 representation.
Its offsets count bytes and may split a scalar or grapheme. Ordinary String
indexing and slicing continue to use grapheme coordinates. Decoding is required
to interpret a byte window as text. Literal and managed string storage are supported
in interpreter/JIT/AOT; the view retains its owner across GC and allocates no
encoding array. It cannot become writable or persistent memory. ToArray returns
an independent mutable copy.

## Example

```raven
func Sum(data: ReadOnlySpan<int>) -> int {
    var total = 0
    var index = 0
    while index < data.Length {
        total += data[index]
        index += 1
    }
    return total
}

let data = [10, 20, 30]
let view: Span<int> = data
view[1] = 42
let total = Sum(data)
let copy = view.ToArray()
```

The [validation consumer](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/memory-views-20261019/consumer.rvn)
exercises conversions, writable/readonly aliases, nested ranges, explicit copying
and UTF-8 bytes. No public AsSlice conversion helpers are required.
