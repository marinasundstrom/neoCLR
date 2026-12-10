# Array

An array shape `T[]` has an element type and fixed length. Array values can be
passed as Object. Its shape has no nominal declaration name; the library's
[Array&lt;T&gt; member contract](xref:System.Array`1) supplies the operations below.
The named library contract and an individual array shape are distinct descriptors.
`T[]` and ``Array<T>`` represent the same intrinsic array contract: the nominal
spelling does not add a wrapper or copy. Arrays therefore combine runtime structural
shape with a nominal API representation.

## Members

| Member | Contract |
| --- | --- |
| `Create(length: int): T[]` | Static factory; allocates an initialized managed array. Negative lengths or allocation limits fail terminally. |
| `Length: int` | Number of element slots; does not change after creation. |
| `Count: int` | The same number of slots through the sequence contract. |
| `self[index: int]: T` | Reads or replaces an element. An index outside the array bounds fails. |
| `Slice(range: Range): Slice<T>` | Borrowed zero-copy window; invalid bounds fault. |
| `self[range: Range]: Slice<T>` | Borrowed zero-copy window; invalid bounds fault. |
| `Empty: T[]` | Static library property returning an empty array of the element type. |
| `ForEach(action: (T) -> Void)` | Invokes the callback once per element, in index order. |
| `GetIterator(): Iterator<T>` | Traverses elements through the collection iterator contract. |

Follow the [generated Array reference](xref:System.Array`1) for member signatures
and links, and [collections and queries](/features/collections/) for applicable
sequence extensions. Structural shape does not prohibit extension members.
The [array guide](/features/arrays/) contains executable examples and the current
storage, mutation and Object conversion limits.

[All structural families](structural-types.md)

<a id="nominal-slicing-development"></a>

## Nominal slicing

Development (2026-10-19): Array.Slice and array range syntax return
[`Slice<T>`](memory-views.md). Writes through the view affect the array. Use
`array[range].ToArray()` for an independent shallow copy. Bounds are checked
against Length; empty windows at valid endpoints succeed and invalid bounds fault.
`T[]` range syntax uses RuntimeHelpers.GetSlice. This intentionally changes the
previous copy contract; callers relying on independent storage must add ToArray.

`Sliceable<TSlice>` has been removed: its Result-based contract cannot carry a
borrowed slice under the current generic lifetime rules. ArrayList's existing
range operation still returns owned copies without that interface; growing
collections need a separate invalidation/ownership design before exposing borrowed
storage.
The new view path is currently interpreter-only; JIT/AOT lowering is pending.

## Initialized allocation (development, 2026-11-21)

`Array<T>.Create(length)` returns a `T[]` with every slot initialized to the element
value's runtime default (zero for numeric values, null for references). A zero length
creates an empty array. Allocation does not invoke element constructors. Aliases refer
to the same mutable array. No pinning or uninitialized allocation is exposed.

```raven
let values = System.Array<int>.Create(2)
values[0] = 42
// values[1] is zero.
```

This replaces `System.Runtime.CompilerServices.CheckedStorage.Reserve<T>(length)`;
rebuild callers against the matching core/compiler bundle. The factory and ordinary
array expressions use standard CLI `newarr`; no allocation extension is added.
The [tested Raven sample](../samples/metadata-forwarding/initialized-arrays/Consumer.rvn)
checks default values and aliasing in both engines. Legacy internal reservation
opcodes remain scheduled for removal; they are not admitted by extended CLI.

The old native rendered snapshot predates this factory; this page is its explicit
member reference until that snapshot can be rebuilt with the migrated core.


## Native value-array allocation (development, 2026-12-10)

Native code generation now supports `Array<T>.Create` for nominal value records
whose managed default has an all-zero representation. Every element is readable
immediately; allocation does not call element constructors. Existing bounds,
snapshot copying and nested-reference tracing apply. This closes the source-core
Optional<T> array allocation gap used by collections.

Records containing graphemes, erased values or raw structural unions that require
another default representation remain unsupported in this native path. Element
borrows and direct structural default arrays are unchanged. These are backend
coverage limits, not different default-value semantics. See the
[focused qualification](../docs/validation/native-value-arrays-20261210/README.md).
