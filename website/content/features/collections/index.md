# Collections and queries

> **Preview availability** — The priority queue and query operations shown here use the development libraries.

Choose the concrete collection by how you will use it. A list can preserve
positions, a set can answer membership questions, and a map can look up a value
by key. At an API boundary, accept the interface that gives the consumer the
operations it needs.

## Choose a collection

| Need | Implementation | Contract |
| --- | --- | --- |
| Grow an ordered list | ArrayList | MutableList / List |
| Look up values by key | HashMap | MutableMap / Map |
| Keep unique elements | HashSet | MutableSet / Set |
| Enumerate distinct elements in comparer order | SortedSet | MutableSet / Set |
| Enumerate entries in key comparer order | SortedMap | MutableMap / Map |
| First-in, first-out work | ArrayQueue | Queue |
| Last-in, first-out work | ArrayStack | Stack |
| Lowest-priority work | PriorityArrayQueue | Explicit Comparer |

These implementations allow mutation and assume the caller coordinates concurrent access.
If edits must preserve earlier versions, use an [immutable list](#keep-a-version-when-editing).
For a build-once collection, [freeze a list](#freeze-a-list-for-repeated-reads) to
keep positions or [freeze a set](#freeze-a-set-for-membership-checks) to test membership.

## Sorted sets and maps (development)

Pass a stable `Comparer<T>` to the constructor. A zero comparison identifies an existing element or key. With `StringComparer.OrdinalIgnoreCase`, adding `"US"` and then `"us"` leaves one element. Looking up either spelling with `Find` returns the stored `"US"`. Assigning a map value through an equivalent key preserves the original key.

Both types use binary search over array-backed storage. Lookups take O(log n) comparisons. Insertion and removal can move O(n) entries. Iterators and map `Keys` capture shallow snapshots in comparer order and take O(n) space. Keep the ordering of stored elements and keys stable. Calling back into a lookup or mutation on the same collection from its comparer faults.

<a id="priority-ordering-development"></a>

## Priority ordering

`PriorityArrayQueue<TElement, TPriority>` stores an array-backed min-heap. Pass a
`Comparer<TPriority>` to choose which priority comes first. This example uses a
lambda to put larger priorities first.

```raven
let highestFirst = Comparer.Create<int>((left, right) => right.CompareTo(left))
let work = PriorityArrayQueue<string, int>(highestFirst)
work.Enqueue("routine", 1)
work.Enqueue("urgent", 10)
work.Enqueue("follow-up", 5)
```

Successive calls to `Dequeue()` return `Some("urgent")`, `Some("follow-up")`,
`Some("routine")`, then `None`. Equal priorities have unspecified order.
Enqueuing and dequeuing each take O(log n) comparisons.

[Runnable priority queue sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/priority-queue) · [Priority queue API](/docs/api/System/Collections/PriorityArrayQueue%602/index.html)

## Use capabilities

```raven
{{COLLECTION_SAMPLE}}
```

The complete sample reads arrays and lists, replaces elements through MutableSequence
and grows a MutableList. [Download it](/samples/library-collection-capabilities.rvn).

<a id="fluent-mutable-access-development"></a>

## Fluent mutable access

`map.Entry(key).AndModify(value => value + 1).OrInsert(2)` modifies an existing
value or inserts the fallback. `OrInsertWith` evaluates its factory only when absent.
The reusable handle resolves current map state on each operation and exposes no
storage reference. `set.GetOrInsert(candidate)` returns the stored equivalent element
or inserts the candidate, preserving stored identity. These extensions target
MutableMap and MutableSet; they add no synchronization or atomicity.

See [member contracts and callback rules](/docs/collection-entries.html).

<a id="recoverable-slicing-development"></a>

## Recoverable slicing

An array range returns a borrowed `Span<T>`: a change through the span is
visible in the array. Call `ToArray()` for an independent copy. An `ArrayList`
range already returns an owned array. For user-supplied bounds, use the
[checked index and range operations](#index-and-slice-carefully).

## Filter and transform

Import the query operators to compose iterable work:

```raven
{{QUERY_NAMES_SAMPLE}}
```

The loop prints `10` and `30`. Filtering skips 2, then mapping multiplies
each remaining value by 10. The loop performs the work as it advances.
Call `ToArrayList()` when you want to keep those results.

[Complete query example](/samples/library-query-names.rvn) ·
[Query API](xref:System.Linq)

<a id="observe-a-query-development"></a>

## Observe a query

Use `Inspect` to log or collect values as they pass a point in the query.
The following example uses a filtered source and a separate list of seen
values, as in the [collections sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/native-collections/Main.rvn).

```raven
let seen = ArrayList<int>()
let query = input.Filter(value => value > 1)
    .Inspect(value => seen.Add(value))
let all = query.ToArrayList()
```

Creating the query leaves `seen` empty. Each successful advance observes
one item and passes it on. Enumerating again repeats the action. Stopping
early only observes items reached so far.

<a id="enumerate-positions-development"></a>

## Enumerate positions

Use `Index()` after filtering to number the remaining items from zero.
Each `IndexedItem<T>` exposes `Index` and `Item`.
A loop can also deconstruct the pair.

```raven
let words: string[] = ["skip", "red", "red", "blue"]
let indexed = words.Filter(word => word != "skip").Index()
for let (index, item) in indexed {
    Console.WriteLine(index)
    Console.WriteLine(item)
}
```

The two red entries get positions 0 and 1. Blue gets position 2.
Each new enumeration starts at zero. To keep original positions,
call `Index()` before filtering.

<a id="choose-the-materialized-collection-development"></a>

## Choose the materialized collection

Use `ToArrayList()` when the next step edits the collection. Use
`ToImmutableList()` to keep successive versions, or `ToFrozenList()` for a
snapshot that will be read repeatedly. For keyed lookup or membership, select
a map or set. [Query operators](xref:System.Linq)

```raven
let words: string[] = ["Red", "red", "Blue"]
let items = words.Filter(word => !word.IsEmpty)
let list: Sequence<string> = items.ToArrayList()
let edits = items.ToArrayList()
edits.Add("Green")
```

Local code can use the concrete ArrayList returned by ToArrayList. Across a
boundary, accept MutableList for structural edits or MutableSequence for
replacement, so callers can supply other implementations.

Here `edits` grows to four entries and `list` keeps its original three.
Pass a comparer when the meaning of a duplicate depends on the application:
`items.ToHashSet(StringComparer.OrdinalIgnoreCase)` treats `"Red"` and
`"red"` as one entry. When building a map, duplicate keys fault.

## Keep a version when editing

```raven
let words: string[] = ["red", "green", "red"]
let original = words.ToImmutableList()
let revised = original.Append("blue").SetItem(0, "amber")
let read: List<string> = revised
```

The original still begins with "red". The revised list starts with "amber" and
ends with "blue". Insert and RemoveAt also return new versions. Pass a List
when the consumer needs indexed reads, and retain an ImmutableList when its
positions must stay fixed. Objects stored in either version remain shared.

## Freeze a list for repeated reads

```raven
let routes: string[] = ["/items", "/status", "/items"]
let frozen = routes.ToFrozenList()
let read: List<string> = frozen
routes[0] = "/replaced"
```

Both `read[0]` and `read[^1]` still return `"/items"`. Freezing captures the
source order and duplicates. Its private storage fixes which objects occupy each
position. Changes to a referenced object are visible through the frozen list.

## Freeze a set for membership checks

```raven
let routes: string[] = ["/Items", "/items", "/status"]
let frozen = routes.ToFrozenSet(StringComparer.OrdinalIgnoreCase)
let allowed: Set<string> = frozen
```

Here `allowed.Count` is two and `allowed.Contains("/ITEMS")` is true.
Enumeration retains the original "/Items" spelling. Omit the comparer or pass
null to use default equality. Stored elements and the comparer must keep stable
equality and hashes while the set is in use.

## Index and slice carefully

Bracket access can fault on an invalid index or range. Use `Get` to handle
a missing element with `Optional` or `Slice` to handle an invalid range with
`Result`. A sequence slice owns a shallow copy of the elements. Coordinate
writes while making the copy.

[Arrays](/features/arrays/) · [Index and Range contracts](/docs/sequence-access.html)

## Map keys and comparison

A Map iterates deconstructable KeyValuePair records. MutableMap supports assignment;
reading a missing key through an indexer can fault, so prefer checked lookup when
presence is uncertain. HashMap can initialize from key/value pairs. Selector-based
ToHashMap builds keys and values from input elements; duplicate behavior is explicit in
the selected API.

Use a comparer whose equality and hash rules agree. For strings, StringComparer.Ordinal
is an exact policy; OrdinalIgnoreCase supplies consistent case-insensitive comparison
and hashing. Avoid changing a key in ways that affect equality while it is stored.

[Collection API](xref:System.Collections) ·
[String comparison](/features/strings/) ·
[Optional and Result](/features/outcomes/)

<a id="example"></a>

<a id="query-names"></a>

<a id="basic-operators"></a>

<a id="dotnet-mapping"></a>

<a id="limits"></a>

<a id="direction"></a>

<a id="feedback"></a>

<a id="comparer-policies-development"></a>

<a id="value-tuples-development"></a>


## Structural data composition

A map entry can be deconstructed into its key and value in a loop.
For other ways to group values or express alternatives, see
[structural types](../../docs/structural-types.html).

<a id="interface-variance-development"></a>

## Interface variance

A read-only interface can expose a sequence of derived objects as a sequence
of base objects. The same conversion on a writable list would let a caller
insert an incompatible value. [Interface variance and supported conversions](/docs/interface-variance.html)

## Generic inheritance and constraints

Collections can inherit capabilities through a generic base class. The
constructed base keeps its type arguments across assembly boundaries, so a
consumer can use the declared interface without knowing the concrete class.
For supported constraints, virtual methods and cross-assembly limits, see
[Generics](/features/generics/) and the [variance reference](/docs/interface-variance.html).

## Filtering a fallible source

A text reader can yield a line, reach the end of its input, or report a read failure. A fallible iterator keeps all three outcomes visible. This example borrows a synchronous reader and skips empty lines.

```raven
let lines = reader.Lines(4).Filter(line => !line.IsEmpty)
match lines.Next() {
    Ok(Some(let line)) => Console.WriteLine(line)
    Ok(None) => Console.WriteLine("End of input")
    Failure(let error) => Console.WriteLine(error.ToString())
}
```

The limit applies to each line in UTF-8 bytes. The predicate sees complete lines. A read failure reaches the caller with its original `TextReadError`, and the caller retains ownership of the reader. [Fallible lines sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/fallible-lines/Main.rvn)
