# Collections and queries

> **Preview availability** — The priority queue and query operations shown here use the development libraries.

Choose a collection by the operations you need. Interfaces describe capabilities:
Sequence supplies count and indexed reads. List adds directional reads.
MutableSequence supports replacement, and MutableList adds insertion and removal. A read-only view can still observe changes through another alias.

## Choose a collection

| Need | Implementation | Contract |
| --- | --- | --- |
| Grow an ordered list | ArrayList | MutableList / List |
| Look up values by key | HashMap | MutableMap / Map |
| Keep unique elements | HashSet | MutableSet / Set |
| First-in, first-out work | ArrayQueue | Queue |
| Last-in, first-out work | ArrayStack | Stack |
| Lowest-priority work | PriorityArrayQueue | Explicit Comparer |

These are ordinary mutable collections, not concurrent collections. Struct elements
are copied; class elements retain shared identity. Collection constructors accept
iterables for initialization or copying where the contract provides that overload.

<a id="priority-ordering-development"></a>

## Priority ordering

`PriorityArrayQueue<TElement, TPriority>` stores an array-backed min-heap. Supply
an explicit `Comparer<TPriority>`, or wrap a comparison callback in
`FunctionComparer<TPriority>`. `Peek` and `Dequeue` return `Optional<TElement>`;
`PeekPriority` exposes the leading priority. Equal priorities have unspecified order.

```raven
let queue = PriorityArrayQueue<int, int>(
    FunctionComparer<int>((left, right) => left.CompareTo(right)))
queue.Enqueue(30, 30)
queue.Enqueue(10, 10)
let next = queue.Dequeue() // Some(10)
```

This pattern is covered by the built-in collection tests. Enqueue and dequeue use
O(log n) comparisons, with no per-entry wrapper objects. Capacity can be reserved;
removal clears references and Clear retains storage for reuse. See the
[API contract](/docs/api/System/Collections/PriorityArrayQueue%602/index.html).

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

Array ranges now return borrowed `Span<T>` values; `ToArray` requests a copy.
ArrayList range operations still return owned arrays. The former `Sliceable<TSlice>`
interface has been removed because its Result-based contract does not fit borrowed
views. Growable collections need explicit invalidation rules before exposing them.
See the [view contract](../../docs/memory-views.html).

## Filter and transform

Import the query operators to compose iterable work:

```raven
{{QUERY_NAMES_SAMPLE}}
```

Filter and Map correspond to .NET LINQ's Where and Select. Lazy operators defer work
until iteration; ToArrayList and ToHashMap materialize a new collection. Any and All
short-circuit. First and Last return Optional; Single returns a Result that distinguishes
empty and multiple matches.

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

Each materializer returns a concrete collection. Freezing or materializing an immutable list may reuse an existing result of the same type.

| Materializer | Result | Read interface for a consumer |
| --- | --- | --- |
| `ToArrayList()` | `ArrayList<T>` | `Sequence<T>` or `List<T>` |
| `ToFrozenList()` | `FrozenList<T>` | `Sequence<T>` or `List<T>` |
| `ToImmutableList()` | `ImmutableList<T>` | `Sequence<T>` or `List<T>` |
| `ToFrozenSet()` | `FrozenSet<T>` | `Set<T>` |
| `ToHashSet()` | `HashSet<T>` | `Set<T>` |
| `ToFrozenMap(comparer)` | `FrozenMap<K, V>` | `Map<K, V>` |
| `ToHashMap(…)` | `HashMap<K, V>` | `Map<K, V>` |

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

The original list still has three entries. Sets ignore duplicates under
the comparer. Map operations accept pairs or key and value selectors.
Both map forms fault on duplicate keys. Call `items.ToHashSet()` or
`pairs.ToHashMap()` to use the default equality comparer. Omission and explicit
null select the same policy. Strings compare by canonical Unicode equality.
For example, materialize a set that treats "Red" and "red" as equal with
`items.ToHashSet(StringComparer.OrdinalIgnoreCase)`. A key/value pair sequence
can use `pairs.ToHashMap(StringComparer.OrdinalIgnoreCase)`. The concrete result
can be passed to any consumer accepting the corresponding read or mutable interface.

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

Bracket access is a convenience that can fault on invalid indexes or ranges.
Checked Get and Slice methods return Optional or Result. ArrayList provides its own
indexing and slice implementation; Sequence access uses the appropriate capability
or its iterator fallback. A slice owns independent array storage with shallow-copied
elements. No concurrent snapshot is promised.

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

Tuples combine values, unions represent alternatives, and intersections describe
simultaneous nominal contracts. These are runtime types with native signatures and
introspection, not implicit interface conformance. Tuple element names are retained,
while compatibility remains positional. Arrays have a structural runtime shape and
a nominal `Array<T>` representation of the same storage.

The integrated implementation covers bounded native forms; further structural work
is parked. Open-generic combinations and broader backend coverage remain incomplete.
Use the individual contracts to check supported storage, calls and reflection before
relying on a composition. Function types have their own [supported API](../functions/).

[Structural families](../../docs/structural-types.html) ·
[Tuple contract](../../docs/tuples.html) · [Union contract](../../docs/unions.html) ·
[Intersection contract](../../docs/intersections.html)

<a id="interface-variance-development"></a>

## Interface variance

`Iterable<out T>`, `Iterator<out T>`, `Collection<out T>` and `Sequence<out T>`
permit compatible reference views. AsyncIterable and AsyncIterator also declare
`out T`. `Comparer<in T>` and `EqualityComparer<in T>` consume compatible reference
arguments. A mutable collection can expose a wider read-only interface while its
writable interface stays invariant.

Raven imports and emits these annotations into native metadata. The runtime keeps
nominal conformance explicit; variance does not box elements or widen Result values.
Mutable collections and array storage remain invariant. Generic metadata
must remain available independently of native executable specialization.

Variance follows explicit nominal interfaces, including those inherited through
imported class bases. Compatible producer and consumer views preserve reference
identity for classes, interfaces, arrays and strings. For example, an array can
widen to its declared Iterable contract without changing its invariant element
storage. Strings can expose Object or `Iterable<Character>` views without copying UTF-8
bytes. Reverse and unrelated conversions are rejected.

See the [variance reference](/docs/interface-variance.html) for conversion rules,
costs and backend limits.

## Generic inheritance and constraints

Generic base signatures preserve their arguments through native metadata and host
introspection. Raven's neoCLR target supports local and external constructed
bases, including reordered parameters, recursive arguments such as
`Node<T> : Base<Node<T>>`, and separately compiled dependencies. Classes remain
invariant; inherited interface conformance comes from explicit nominal contracts.

Inherited storage and generic interface dispatch support value and reference
arguments. Concrete and abstract generic bases support local and imported virtual
slots and direct base calls. Generic virtual methods remain unsupported.
Base-constructor expressions support scalar constants and arithmetic; helper calls
and control flow remain backend gaps.

Native dependency imports preserve reference/value/default-constructor requirements
and nongeneric nominal class bounds. Constrained methods, constructed/interface
bounds and external source-bound authoring have remaining gaps. Result
variance remain postponed.
