# Prototype query API for Raven

For the current native library, see [collection materializers](collection-contracts.md#materializing-through-interfaces).
Use ToArrayList, ToHashSet and ToHashMap to materialize concrete collections.
Interface-typed parameters can accept these results. The historical prototype
below uses its original names.

The Raven-target runtime library now exposes `System.Linq.Operators` extension
methods over `System.Collections.Iterable<T>` and, after Preview 5, vector arrays:

| Method | Result | Evaluation |
| --- | --- | --- |
| `Filter<T>(Iterable<T>, Func<T, bool>)` | `Iterable<T>` | Predicate runs while advancing an iterator |
| `OfType<T, U>(Iterable<T>)` | `Iterable<U>` | Lazily retains non-null compatible values in source order |
| `Map<T, U>(Iterable<T>, Func<T, U>)` | `Iterable<U>` | Selector runs once per produced element |
| `Any<T>(Iterable<T>)` / `Any<T>(Iterable<T>, Func<T, bool>)` | `bool` | Stops at the first element / first match |
| `All<T>(Iterable<T>, Func<T, bool>)` | `bool` | Stops at the first failure; true for empty input |
| `Count<T>(Iterable<T>)` / `Count<T>(Iterable<T>, Func<T, bool>)` | `int` | Counts elements / matching elements |
| `Fold<T, U>(Iterable<T>, U, Func<U, T, U>)` | `U` | Left-to-right accumulation, beginning with the seed |
| `Take<T>(Iterable<T>, int)` | `Iterable<T>` | Lazy prefix, without advancing past its bound |
| `Skip<T>(Iterable<T>, int)` | `Iterable<T>` | Lazy suffix after skipping a prefix |
| `Concat<T>(Iterable<T>, Iterable<T>)` | `Iterable<T>` | Lazy first sequence followed by second |
| `FlatMap<T, U>(Iterable<T>, Func<T, Iterable<U>>)` | `Iterable<U>` | Lazy projection and ordered flattening |
| `ToList<T>(Iterable<T>)` | `ArrayList<T>` | Consumes the sequence immediately into a new list |
| `First<T>(Iterable<T>)` | `Optional<T>` | Reads at most the first element |
| `Last<T>(Iterable<T>)` | `Optional<T>` | Consumes the sequence, retaining the last element |
| `Single<T>(Iterable<T>)` | `Result<T, SingleError>` | Requires exactly one element; stops on a second element |
| `First<T>(Iterable<T>, Func<T, bool>)` | `Optional<T>` | Stops at the first matching element |
| `Last<T>(Iterable<T>, Func<T, bool>)` | `Optional<T>` | Forward scan retaining the last match |
| `Single<T>(Iterable<T>, Func<T, bool>)` | `Result<T, SingleError>` | Counts matches; stops on the second match |

Import `System.Linq.*` to use member syntax. See the readable
[query sample](experiments/raven-target/samples/library-queries.rvn). Raven infers
type arguments from the receiver and callback; no explicit reference operators
are needed. These are generic library methods with validated bridge bindings,
not support for arbitrary generic application method bodies.

## Naming migration after Preview 8 — 2026-09-19

The development API renames `Where` to `Filter` and `Select` to `Map`, with initial
capitals. Preview 8 keeps its published names. Rebuild source and target references
together; the development API provides no Where/Select compatibility aliases.
Namespace `System.Linq` and the remaining operator names stay the same.

This follows [the naming principle](api-policy.md#query-operator-naming-direction-2026-09-19):
prefer terminology shared across modern languages, retaining .NET names where already
conventional or clearer. The rename preserves laziness, order, callback counts,
materialization and disposal. `FlatMap` and seeded `Fold` are added by the subsequent basic-operator slice below.
`Skip` keeps its conventional name. These are semantic choices, not automatic renames.

The [small executable example](experiments/raven-target/samples/library-query-names.rvn)
filters `[1, 2, 3]`, maps the remaining values and prints `10`, then `30`.
The query suite checks the new spelling and rejects both retired names. Editor checks
require Filter/Map completion and reject Where/Select completion. Earlier dated
notes below record implementation milestones; the table above is the current API.

## Array receivers after Preview 5

Managed vectors implement `System.Collections.Iterable<T>` in the runtime. An array
can be assigned to that interface, passed to an Iterable parameter or returned as an
Iterable value. The conversion retains the original array reference; it does not box,
copy elements or allocate a sequence wrapper. Casting the view back to its exact
vector type preserves identity. Each `GetIterator()` returns independent position
state retaining the original buffer. Changes to unvisited elements remain visible.
`ToList()` copies elements into independent storage while preserving object references.

Consequently, `typeof(int).GetMethods().ToList()`, `Filter` and `Map` use the same
Iterable extension methods as lists. No array-specific query overloads are needed.
See the [array query sample](experiments/raven-target/samples/library-array-queries.rvn).

This follows [.NET's vector enumeration pattern](https://learn.microsoft.com/en-us/dotnet/api/system.array?view=net-10.0)
(consulted 2026-09-13): runtime interface support and a separate library iterator.
The interpreter validates the exact Iterable/Iterator contract and dispatches array
acquisition through the internal `ArrayEnumerable.GetIterator<T>` library factory.
Existing array instructions and ArrayIterator implement traversal; no new opcode is
needed. The call graph includes the factory as a possible interface target. This is
more general than the initially considered query overloads and avoids their sequence
wrapper allocation, at the cost of runtime dispatch and compiler-symbol support.
No overall performance advantage over .NET is claimed.

Raven enables this target capability with
`<RavenIterationArraysImplementIterable>true</RavenIterationArraysImplementIterable>`.
The compiler then exposes the configured Iterable interface on vector symbols for
conversion, generic inference and completion. Ordinary .NET targeting stays unchanged.
Updated bundle/source project templates set this property. Both the compiler and
runtime/library must be refreshed; published Preview 5 and installed `.8` tools are
unchanged. This is a next-release capability requiring Raven `ec88c4474` on
`codex/neoclr-target-resolution` and the corresponding neoCLR development build.

The implemented contract is invariant and limited to vectors. Mutable-array covariance
is intentionally excluded by the [array variance contract](array-variance.md); no
rectangular-array interface projection or general IList/ICollection contract is added.
The sequence is not itself an Iterator; independent iterator objects own position.
Binding the runtime-provided acquisition member directly as a delegate is not part
of this slice; call it normally or through a lambda. Existing terminal-fault and
early-exit cleanup limitations remain.

## Execution and ownership

Constructing a query retains its source and delegate without enumerating or invoking
callbacks. Each `GetIterator()` creates fresh state and acquires an upstream iterator.
`MoveNext()` processes elements in source order. `Current` reads a cached result;
reading it twice does not repeat a selector or predicate. Reading before a successful
advance, after exhaustion, or after disposal faults. Exhaustion is sticky.

Re-enumerating a query repeats its callbacks and sees the source through a fresh
iterator, including updated captured state. It does not memoize results. `ToList()`
copies the sequence into independent list storage: values are copied and object
references retain their identity. It does not deep-clone objects.

Queries, source collections and captured callback state are GC-managed and can outlive
the method that builds the pipeline. Each iterator has a one-element checked array
for its current value, avoiding a fabricated default for arbitrary T. This adds an
allocation per iterator stage. Disposal drops the cached element, but references to
the source and callback remain until the iterator is collected. No performance or
allocation advantage over .NET is claimed; fusion and storage optimization can follow
behavioral validation.

Normal exhaustion disposes upstream. Explicit disposal is idempotent and propagates
through the pipeline once. `ToList()` also explicitly disposes its iterator after
normal completion. This does not add fault unwinding or fix Raven's existing
[automatic foreach cleanup gap](raven-target-contracts.md). Consumers that stop early
should explicitly dispose their iterator. A callback fault terminates execution;
it does not become a Result, resume iteration, or guarantee disposal.

## .NET comparison and deliberate boundaries

Primary sources consulted 2026-09-13:
[Where](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.where?view=net-10.0),
[Select](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.select?view=net-10.0),
and [ToList](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.tolist?view=net-10.0).
The familiar deferred filter/projection and eager list materialization contracts are
retained. neoCLR substitutes Iterable/Iterator and ArrayList for the corresponding
.NET names. Compiler extension lookup and ordinary generic calls are sufficient;
there is no query opcode or new runtime primitive. An eager Filter/Map alternative
would simplify iterator state but change callback timing and require intermediate
storage, so it was not selected.

This is a bounded API, not complete LINQ compatibility. There are no indexed overloads,
query-expression syntax guarantees, ordering/grouping, indexed or result-selector FlatMap overloads, providers,
expression trees or async queries. Source
mutation during an active enumeration follows the existing source iterator contract;
ArrayList currently retains a buffer and extent, without .NET List's mutation-version
exception. Underlying iterator acquisition happens in `GetIterator()`. Null arguments
do not have .NET's eager ArgumentNullException contract: invalid receivers/callbacks
are subject to runtime validation when used. No exception classes or nullability
model were added by this slice.

`Map` can produce `System.Void` when its callback has an explicit
`Func<T, System.Void>` target. This exercises Void as a generic argument and one unit
result per element; it is not a recommended replacement for ordinary iteration.
An unannotated no-result lambda may infer Raven's `System.Unit`, which is not admitted
as the target Void type. The adapter now projects Void in generic *method* arguments
as well as generic type arguments, while preserving no-result CLI returns.

Custom Raven [Iterable/Iterator implementations](experiments/raven-target/samples/application-iterable.rvn)
now pass end to end. The emission failure found during the initial slice was fixed
in Raven's target-metadata MethodImpl normalization (`000ed511e` on the experiment
branch). The bridge closes generic
interface declaration signatures before comparing them with application methods.
The sample counts acquisition and disposal through an implicitly converted receiver;
the low-level lifetime fixture independently verifies the runtime contract.

## Run and verify from source

A validated [local .8 installation](raven-query-local-build.md) is also available on
the author’s machine, including the custom iterator compiler fix.

Use a disposable project and fresh declaration metadata; archived .7 tools do not
include these APIs. Follow the [source setup](experiments/raven-target/README.md),
build the bridge and generate metadata with `--interfaces OUTPUT`, then use
`samples/library-queries.rvn` as the project's `Main.rvn`.

```sh
python3 docs/experiments/raven-target/run_project.py /absolute/path/to/Demo.rvnproj \
  --raven /absolute/path/to/Raven --runtime /absolute/path/to/neoclr
python3 docs/experiments/raven-target/verify_queries.py /absolute/path/to/Demo.rvnproj \
  --raven /absolute/path/to/Raven --runtime /absolute/path/to/neoclr
```

The runner includes `runtime/raven/Linq.neoil` in its generated collection profile.
This modern class-based library file is separate from the legacy Neo library profile.
For a published bridge, supply its matching `--system` library explicitly.
`verify_editor.py --queries` adds completion checks; also supply the other flags
matching the project's declaration profile.

Validation covers deferred/cached callbacks, empty and fully filtered input, repeated
enumeration, mutable captures, independent materialization, reference/Date/Boolean/Void
payloads, a returned query across GC, invalid Current access, terminal callback faults,
and rejection of unsupported overloads. The
[NeoIL fixture](experiments/raven-target/samples/query-lifetime.neoil) counts underlying
acquisition/disposal, including repeated Dispose. A corresponding C# pipeline on
.NET 11 preview (SDK 11.0.100-rc.1.26425.128) produced the same output as the main Raven
sample for timing, caching and repeated enumeration; this does not establish full
framework equivalence.


The array contract slice passed the full runtime test suite, Clippy, 35 focused Raven
regressions, 51 saved-project checks, 17 query checks and target editor completion.
A small .NET 11 SDK comparison of array-to-IEnumerable conversion, independent
iterators and mutation visibility produced the same `7, 7, 42, 7, 99, 99` sequence
as the neoCLR interface test. These are development results, not updates to the
published Preview 5 validation record.


## Terminal outcomes (2026-09-13)

The initial Raven terminal slice added overloads taking only the source. First/Last
return None for no element and Some for a present value, including a present zero.
Single returns Ok for exactly one element, Error(SingleError.Empty) for none, and
Error(SingleError.Multiple) for more than one. SingleError is a value union with
IsEmpty/IsMultiple, checked GetEmpty/GetMultiple and ToString; it is not an exception
class. There is no requirement to default-initialize T to express absence.

Use either `values.Filter(predicate).First()` or the subsequently added
`values.First(predicate)` (likewise Last/Single) for filtered selection.
OrDefault aliases, count/aggregation operators, ordering and specialized collection
paths remain outside this implementation.
An empty filtered sequence is handled identically to an empty source. The
[terminal sample](experiments/raven-target/samples/library-query-terminals.rvn)
shows arrays, lists, reference and Result payloads, case destructuring, Optional
propagation and Single's Result propagation. It uses the currently supported
explicit Optional carrier constructor when returning a Some value.

The terminal acquires an iterator once and disposes it on each normal outcome,
including an early First result or Single cardinality error. For the source-only
overloads, First reads Current
once after one successful MoveNext; Single reads the first Current and calls
MoveNext again without reading a second Current. Last reads Current on each success
until exhaustion. It does not terminate on an infinite sequence. Null receivers,
invalid iterator state, callback faults and Dispose faults remain runtime faults.
There is still no promise to run cleanup during fault unwinding. A caller owns
normal iteration cleanup only when directly obtaining an iterator itself.

Implementation uses ordinary interface calls, generics and existing union
constructors in [Linq.neoil](../runtime/raven/Linq.neoil), plus
[SingleError.neoil](../runtime/raven/SingleError.neoil). The importer validates
closed generic outcome signatures. No Raven compiler, opcode or metadata-format
change is needed. Regenerate the metadata core and System profile together;
the installed .11 build is unchanged.

### Comparison and provisional choices

Sources reviewed 2026-09-13, with .NET 10 as the API baseline:

- [.NET First](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.first?view=net-10.0)
  and [Last](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.last?view=net-10.0)
  throw on empty input. Their OrDefault alternatives can conflate absence with a
  legitimate default value. neoCLR keeps familiar method names but returns Optional.
  This changes source contracts and adds case handling; it does not imply binary
  compatibility or a performance improvement.
- [.NET Single](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.single?view=net-10.0)
  requires exactly one item. [SingleOrDefault](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.singleordefault?view=net-10.0)
  still rejects multiple items. We retain the exactly-one requirement but represent
  the two cardinality failures explicitly. Result<Optional<T>, MultipleError> would
  fit an at-most-one operation but weaken what the name Single asks for. Returning
  only Optional would erase the difference between no match and ambiguous matches.
- [Rust Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.next)
  uses Optional for end-of-iteration. The transferable lesson is explicit absence,
  not Rust's ownership model or its iterator API. neoCLR retains MoveNext/Current
  for familiar interface-based iteration and puts Optional on these public terminals.
- [CSharpFunctionalExtensions](https://github.com/vkhorikov/CSharpFunctionalExtensions#tryfirst-and-trylast)
  describes the ambiguity of FirstOrDefault/LastOrDefault and supplies Maybe-based
  TryFirst/TryLast. This is .NET ecosystem experience supporting an absence carrier,
  not a claim that .NET's existing methods should have been changed incompatibly.

All outcomes remain ordinary library contracts. Future aggregation should be
considered individually: a well-defined identity, empty-input absence, arithmetic
failure and a runtime fault are different cases. This slice does not wrap every
terminal in Result or establish a general aggregation policy.

The [comparison program](experiments/query-terminals/dotnet/Program.cs) targets
net10.0 and illustrates both default-value ambiguity and .NET cardinality exceptions:

```sh
dotnet run --project docs/experiments/query-terminals/dotnet/Comparison.csproj
cargo test --test query_terminals -- --nocapture
```

`verify_project.py --collections` and `verify_queries.py` run the Raven sample;
`verify_editor.py --queries` checks discovery on concrete lists, filtered sequences,
arrays and reflection arrays. The signature probe rejects payload-only return
metadata and virtual invocation of these static extensions. Direct IL tests check
all cardinalities, short-circuiting, disposal, fault boundaries and allocations.

## Concrete collection operations versus LINQ

The author's guideline is to prefer an appropriate built-in operation when the
concrete collection is available. Use LINQ for interface-based querying and useful
pipeline composition. The reason is avoiding unnecessary query objects and
allocations by working directly with the collection's storage, not an assertion
that the concrete API is always faster. LINQ specialization remains a valid
optimization; this guideline does not forbid it.

The initial terminal-slice measurement in `tests/query_terminals.rs` was five
managed allocations for ArrayList.Find and nine for Filter(...).First(), including
identical list setup. The subsequent [ArrayList filtering slice](arraylist-filtering.md)
removed Find's iterator and now measures four versus nine. These are interpreter
heap-object counts, not host allocations, allocated bytes or elapsed-time results.
Re-measure when implementations change; these counts are not a permanent API promise.

[.NET CA1826](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/ca1826)
prefers direct properties/indexers in applicable cases; it is not a rule covering
all filters. [.NET 10 First source](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Linq/src/System/Linq/First.cs)
already specializes for known iterator/list forms. Accordingly, avoid treating
interface syntax as proof of allocation or treating every LINQ chain as equally
expensive. Any neoCLR specialization must preserve the selected outcome, callback
and cleanup contracts, or explicitly document a contract change.

Terminal-slice source validation on 2026-09-13 passed 62 saved-project cases,
29 query checks, 90 signature checks, 59 editor checks and 18 focused runtime tests
(terminal, collection and reflection suites), plus Clippy, formatting and the API
audit. The .NET comparison ran with SDK 11.0.100-rc.1.26425.128 targeting net10.0.
These are source-build results; no new SDK/VSIX package was installed or released.


## Predicate terminal overloads (2026-09-13)

The author requested First and related overloads accepting a predicate. All three
accept Func<T, Boolean> and retain the existing union outcomes. No match, even in a
nonempty source, returns None for First/Last or Error(SingleError.Empty) for Single.
Single reports Multiple for two matches, regardless of how many nonmatching elements
occur between them. A matching zero or reference value remains a present payload.

```raven
let first = orders.First((order: Order) -> bool => order.Pending)
let last = orders.Last((order: Order) -> bool => order.Pending)
let only = orders.Single((order: Order) -> bool => order.Pending)
```

Each method acquires one iterator and reads Current once per visited element before
calling the predicate. First stops at the first true result; Single stops at the
second true result; Last evaluates the source forward through exhaustion. Single
must exhaust a finite source to establish that one match is unique. All normal
outcomes dispose the iterator once. Callback/iterator faults remain terminal and do
not promise unwinding cleanup. Dispose faults do not become union errors. Empty
sources do not invoke the predicate; null predicates fault only if invoked.

The implementation scans directly through the iterator instead of allocating a
filter sequence and its filtering iterator. Direct IL tests compare callback order,
reads, cardinality and disposal against Filter(predicate) followed by each terminal,
and measure fewer managed allocations for the direct overload in those cases.
This is not an elapsed-time performance claim, and does not eliminate the source's
own iterator or callback allocations. Initial-match search and subsequent scanning
use separate control-flow paths so the verifier can establish that the saved T
payload is initialized; no default T or new verifier rule is required.

This extends the earlier terminal design review, including its other-platform and
alternative .NET Optional/Maybe comparisons. Primary .NET 10 sources consulted
2026-09-13: [First(predicate)](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.first?view=net-10.0)
and [Single(predicate)](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.single?view=net-10.0)
provide familiar predicate signatures but use exceptions for missing/non-unique
matches. neoCLR keeps its existing explicit outcome policy. The pinned
[Last implementation](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Linq/src/System/Linq/Last.cs)
can search IList backwards. Our forward-only prototype instead preserves the
existing query callback order across sources, at the cost of evaluating more
predicates for a last match. ArrayList.FindLast remains a distinct reverse scan.
The .NET comparison records one predicate invocation for a three-element List's
last positive value, versus three through a forward iterator. This is evidence
against claiming identical callback timing or universal speed equivalence with .NET.

Adopting those specializations can be evaluated later, with their observable
callback/fault differences explicit. Implementing the overloads as Filter composition
would reduce library loops but retain wrapper allocations; new runtime intrinsics
are unnecessary. Existing metadata/IL represents the overloads, and Raven requires
no compiler changes. The sample's OnlyPositive and the order workflow's OnlyPending
now demonstrate predicate overloads with Result propagation.

Regenerate core metadata and System together and rebuild callers to use the new
overloads. Existing one-argument calls remain supported. Installed .12 artifacts
are unchanged and do not contain these source additions. Run the project/query/
application suites, signature probe, query-terminal runtime tests and editor checks;
signature help now verifies all three predicate overloads.

Source validation passed 63 saved-project cases, 29 query checks, 15 application
checks, 116 signature checks, 64 editor checks and five query-terminal runtime
tests, plus Clippy and formatting. The .NET comparison targets net10.0.

## Raven-authored query implementations

`Filter`, `Map`, `ToList`, `First`, `Last` and `Single` (including predicate overloads) are authored
in `runtime/System.Runtime/src/System.Runtime/System/Linq/Operators.rvn`. `System.Linq.Operators` holds the extension methods;
`import System.Linq.*` and receiver calls remain unchanged. This replaces the earlier
`Enumerable` owner without an alias: rebuild consumers and reference metadata together.
The name describes an operation container rather than a sequence contract. Compared
with .NET's Enumerable class, this is a naming difference, not a new query protocol.

Generated bootstrap bodies retain the existing Optional/Result outcomes and Dispose
boundaries. Iterator/predicate faults still terminate execution rather than becoming
error outcomes; this migration does not introduce exception unwinding. Deferred
Filter/Map sequences and iterators are also authored in Raven. Their private helper
classes are emitted with internal, owner-scoped identities. Cached elements use checked
generic storage; no default element is manufactured. `Current` guards access with
`System.Fault("Query iterator has no current element")`, then reads the initialized
cache. This ordinary guard pattern does not require a compiler-specific non-returning
call rule. Dispose replaces the cache with a zero-length reservation before disposing
the source, preserving the previous retention and terminal-fault boundaries.

The generated neoIL remains an executable bootstrap artifact; handwritten deferred
bodies have been removed. This is a source-language migration, not a change to public
query signatures, callback timing, repeat iteration or collection contracts. The 30
Raven query cases and five runtime terminal/cleanup/allocation tests pass. See
[library authoring](raven-system-library.md).


## Validation after the naming migration

The post-Preview 8 Filter/Map slice uses the released Raven .15 compiler and language
server with fresh development core metadata and runtime library. Validation passed
83 saved-project outcomes, 33 query outcomes, 142 signature checks (including stale
references), 86 editor
sections, 5 normal compiler-path checks, 15 application checks and 24 focused runtime
tests. All 77 Raven implementation slices regenerated reproducibly. The generated
executable library diff contains only the two public method names; the other snapshot
changes record refreshed source, compiler and core hashes.

The website builds ten pages, passes its three link/build checks and tokenizer check,
and presents the same executable sample used by the query suite. Published Preview 8
notes and artifacts remain unchanged; its API still uses Where and Select.

## Basic operators before Task contracts — 2026-09-19

The development API adds Any, All, Count, seeded Fold, Take, Skip, Concat and FlatMap.
These additions are not in published Preview 8. Rebuild source and target references
with the matching development System library. The
[basic sample](experiments/raven-target/samples/library-query-basics.rvn) demonstrates
paging, tests, counting, accumulation and flattening in one runnable program.

### Contract

Any without a predicate advances once and never reads Current. Any with a predicate
and All short-circuit. Empty Any is false; empty All is true. Count traverses the
source, without reading Current unless it has a predicate. It returns an Int32 and
faults rather than wrapping if a matching count would exceed 2,147,483,647. There is
no collection-count shortcut: callback and traversal behavior remains predictable.
Use a Sequence's Count property when an already available count is what is wanted.

Fold takes an explicit seed and an accumulator `(state, element) -> state`. It runs
left to right, returns the seed unchanged for empty input, and can have different
input and state types. There is no seedless Reduce overload or numeric aggregation
family in this slice. Every terminal disposes its iterator on normal outcomes,
including short-circuiting. Fault unwinding remains unsupported.

Take, Skip, Concat and FlatMap are lazy, preserve order and create independent state
on each enumeration. Unlike the earlier Filter/Map wrappers, they defer acquisition
of the upstream iterator until the first MoveNext that needs it. Take with a zero or
negative count returns no elements and never acquires its source. Skip with a zero
or negative count skips nothing. A larger bound simply exhausts the source. Take
never advances beyond its limit; Skip does not read Current for skipped positions.

Concat acquires the second iterator only after disposing the exhausted first one.
FlatMap invokes its selector once for each visited outer element, consumes each
inner sequence in order, and handles empty children. It holds at most one active
inner iterator. Exhausted children are disposed before advancing the outer source;
early explicit disposal closes both active inner and outer iterators. Consumers
stopping early must still dispose their iterator, as with the existing query API.

New iterators cache each yielded value, reject Current before a successful advance
or after exhaustion/disposal, remain exhausted after completion, and make explicit
Dispose idempotent. They use checked storage for optional cursors and cached values,
which costs small arrays per iterator and per cursor transition. No allocation or
performance advantage over .NET is claimed; fusion and storage optimization remain
future work. Invalid callbacks and disposal faults remain terminal runtime faults.

### Comparison and rationale

Primary sources reviewed 2026-09-19: current .NET implementation of
[Any/All](https://source.dot.net/System.Linq/System/Linq/AnyAll.cs.html),
[Count](https://source.dot.net/System.Linq/System/Linq/Count.cs.html),
[Take](https://source.dot.net/System.Linq/System/Linq/Take.cs.html), and
[Aggregate](https://source.dot.net/System.Linq/System/Linq/Aggregate.cs.html), plus
[Rust 1.98.1 Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html).
These are implemented APIs, not proposals. This is a library-only slice: there is no
new runtime instruction, Task machinery or Raven compiler policy.

The quantifier results, short-circuiting, bounded prefix behavior and seeded
accumulation retain familiar .NET semantics. .NET additionally has collection/span
fast paths, exception-based validation and exception-safe disposal; neoCLR's bounded
implementation does not claim those guarantees. Counting overflow faults in neoCLR,
where .NET uses OverflowException. Eager materialization was rejected because it
would consume more input and change callback timing, especially for short-circuiting.

Rust separates a seeded fold from a seedless reduce returning Optional. The author
selected Fold specifically for the seeded contract: the name communicates an explicit
initial state and avoids conflating empty-input rules. The cost is migration from
.NET's Aggregate spelling. Skip is already shared terminology, so changing it to
Drop would add churn without a clearer contract. FlatMap names projection plus
flattening directly; it uses a reusable Iterable result rather than Rust's consuming
iterator/ownership model. The current bridge requires that result type in the
selector contract; a helper returning Iterable<U> gives inference a clear target.

No new alternative .NET framework is needed for these ordinary library operations;
the existing API review remains applicable. Ordering, grouping, equality-sensitive
set operators, Zip, seedless reduction and specialized numeric aggregation remain
separate decisions. Task/async contracts follow this bounded basic set.

## .NET operator mapping

This table describes the development API after Preview 8, not binary compatibility.
Only the listed overloads are admitted. Namespace System.Linq stays familiar.

| .NET Enumerable | neoCLR Operators | Meaning / difference |
| --- | --- | --- |
| `Where(predicate)` | `Filter(predicate)` | Lazy filtering. |
| `Select(selector)` | `Map(selector)` | Lazy projection. |
| `SelectMany(selector)` | `FlatMap(selector)` | Lazy flattening; no indexed or result-selector overloads. |
| `Any(), Any(predicate)` | `Any(), Any(predicate)` | False for empty input; short-circuits. |
| `All(predicate)` | `All(predicate)` | True for empty input; short-circuits. |
| `Count(), Count(predicate)` | `Count(), Count(predicate)` | Int32 result; overflow is a runtime fault, not OverflowException. |
| `Aggregate(seed, accumulator)` | `Fold(seed, accumulator)` | Left-to-right, seeded accumulation; empty input returns the seed. |
| `Take(count), Skip(count)` | `Take(count), Skip(count)` | Lazy prefix/suffix; non-positive bounds follow .NET behavior. |
| `Concat(second)` | `Concat(second)` | Lazy concatenation in source order. |
| `ToList()` | `ToList()` | Materializes an ArrayList rather than a .NET List. |
| `First(), First(predicate)` | `First(), First(predicate)` | Returns Optional; empty/no match is None rather than an exception. |
| `Last(), Last(predicate)` | `Last(), Last(predicate)` | Returns Optional; empty/no match is None rather than an exception. |
| `Single(), Single(predicate)` | `Single(), Single(predicate)` | Returns Result with distinct Empty/Multiple errors. |
| `FirstOrDefault / LastOrDefault / SingleOrDefault` | `No direct equivalent` | Use the Optional/Result outcome and an explicit fallback. |
| `Aggregate without a seed, Sum, Average, Min, Max` | `Not yet implemented` | Seeded Fold can express basic accumulation. |
| `OrderBy, ThenBy, GroupBy, Join, Distinct, Union, Intersect, Except, Zip` | `Not yet implemented` | Ordering, equality and pairing contracts remain future work. |

### Validation of the basic set

The basic slice passed 58 query outcomes (including all new iterator Current-state
fault checks), 174 signature checks, 86 editor sections, 5 normal compiler-path
checks and 24 focused runtime tests. All 77 Raven library slices reproduced exactly
with the released .15 compiler. The standalone compiler also builds and executes
the basic website sample with its exact expected output. Tests cover empty inputs,
non-positive and excessive bounds, callback counts, nested and early disposal,
re-enumeration, reference payloads and folds with different state/element types.
The Int32 overflow guard is reviewed but a 2-billion-element stress run is not claimed.


## Runtime type filtering — 2026-09-30 backport

Import `System.Linq.*` and call `source.OfType<U>()`. The source element type is
inferred. The query lazily skips null and incompatible elements, narrows each match,
preserves order and performs no numeric coercion. Each enumeration acquires a fresh
source iterator. Exhaustion and explicit disposal release it once; early-ending
queries such as Take propagate disposal. Current faults outside an active match.

This follows [.NET Enumerable.OfType](https://learn.microsoft.com/en-us/dotnet/api/system.linq.enumerable.oftype?view=net-10.0)
filtering semantics, using neoCLR's generic Iterable receiver rather than .NET's
nongeneric IEnumerable entry point. A dedicated iterator avoids requiring users to
compose a type-test callback and a cast callback. It allocates query/iterator state
and may box value inputs; no performance improvement is claimed. It uses the existing
Object conversion/type-test contracts, including their unsupported representations.

The [executable sample](experiments/raven-target/samples/library-oftype.rvn) checks
mixed/null/boxed values, descriptor narrowing through MemberInfo, module type queries,
empty input, value inputs, numeric non-coercion, laziness, repeated enumeration and
disposal. verify_queries.py also checks invalid Current access. This backport keeps
main's TypeInfo/MemberInfo model and nominal delegate representation. NominalTypeInfo,
FunctionTypeInfo and structural Function runtime changes remain on their feature branch.

The providers retain explicit private fields, matching existing imported query
providers; the feature-branch experiment rejected private var/val storage for this
helper. Revisit this implementation spelling when the importer admits it.

Runtime callbacks now use `(T) -> U` source syntax, including unit callbacks and
nested callback collections. The matching compiler maps these to the existing
Func metadata contract on main. The syntax cleanup does not change callable
identity, serialized artifacts, or the DelegateComparer API names.


Validation for the independent main-based backport: full bootstrap regeneration,
source/hash checks and API reference checks pass. All 62 query outcomes match their
expected result (37 successful executions, 18 expected faults and seven rejected
programs); see the [recorded results](experiments/raven-target/query-backport-validation.json).
The native delegates (26),
query_terminals (5) and tasks (7) suites pass. Five compiled consumers cover all
callback arities and unit callbacks, compatibility with explicit Func annotations,
async suspension, DelegateComparer/DelegateEqualityComparer, task outcomes and
cancellation. RavenDoc builds and link-checks 1,800 pages, including the OfType member.

Regeneration also refreshed the source inventory. The backported audit indexes
service calls in generated method bodies as well as adapters, and records source
provenance for generated slices. Provenance is not execution evidence; behavioral
validation remains the focused native and compiled consumers above.
