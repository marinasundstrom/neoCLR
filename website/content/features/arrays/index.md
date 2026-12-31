# Managed arrays

> **Preview availability** — The slicing and initialized allocation examples use the development compiler and libraries.

An array holds a fixed number of elements. Assigning it to a second variable lets both names read and write the same elements.

<a id="example"></a>

## Array aliasing and copying

Follow the reading at each index. Assigning `readings` to `same` gives the same array a second name. After `same[1] = 22`, both `readings[1]` and the read-only sequence view report 22. Calling `ToArrayList()` copies the current elements. When the sample changes `readings[0]` from 18 to 19, the snapshot still reports 18.

```raven
{{ARRAY_TOUR}}
```

`let` prevents rebinding the local name; it does not freeze the array. A Sequence exposes reading, but other aliases can still replace elements. The snapshot here contains integers: copying references into a new collection would still share the referenced objects.

### Expected output

```text
{{ARRAY_OUTPUT}}
```

[Download the complete sample →](../../samples/library-array-tour.rvn) · [Expected output →](../../samples/library-array-tour.expected.txt) · [Run with the preview toolchain →](../../try/#development)

<a id="dotnet"></a>

<a id="compared-with.net-arrays"></a>

## Passing an array to a function

Indexes start at zero. A function that accepts `Animal[]` can replace any
element with an `Animal`. Passing a `Dog[]` would let that function put
a different kind of animal in the array, so the call is rejected.
If the function only needs to read the elements,
use a [read-only collection interface](../collections/#interface-variance).
`T[]` and `Array<T>` name the same array. [Array API](../../docs/api/System/Array%601/index.html)

<a id="ownership"></a>

## Managed storage, checked by the runtime

An array of objects keeps the objects it references alive. Check bounds before
using an index supplied by a caller. An invalid bracket access causes a terminal
fault. Use `values.Get(index)` when the caller can handle a missing element.

<a id="limits"></a>

## Supported operations and limits

You can replace an element in place. To grow the collection, use an
`ArrayList<T>`. To work on part of an array, borrow a span or take a copy
as shown under [Index and Range](#index-and-range).

<a id="direction"></a>

<a id="buffer-experiments-and-planned-work"></a>

## Choosing a buffer

For a window into part of an array, follow the [byte-buffer example](../memory/#share-storage-explicitly). It shows which bytes change through a span and which survive in a copy. For a growable collection, see [lists](../collections/).

<a id="feedback"></a>

<a id="questions-and-contributions"></a>

<a id="development-index-and-range"></a>

## Index and Range

`values[^1]` reads the last element. You can also assign to it. Use
`values[1..^1]` to skip the first and last elements, or `values[..]` for
the whole array. A slice shares storage. Call `ToArray()` for a shallow copy.
`^0` describes the end boundary, so it can end a slice but cannot select an element.

Use `..` for an exclusive end and `..=` for an inclusive end.
For example, `values[1..3]` selects elements 1 and 2. Invalid ranges fault.
See [span and memory](../memory/) for borrowing rules and
[sequence access](../../docs/sequence-access.html) for checked alternatives.

[Array slicing API](../../docs/api/System/Array%601/method_Slice.html)

<a id="initialized-allocation-development"></a>

## Initialized allocation

Use `System.Array<int>.Create(length)` for a managed array whose elements start at
their default values. See the [factory reference](/docs/arrays.html#initialized-allocation-development-2026-11-21)
for errors, migration and the tested sample.
