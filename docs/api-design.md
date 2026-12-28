# Runtime library API design and coding conventions

The neoCLR class library uses recurring names, signatures and behaviors so that
experience with one API helps a developer use the next. When designing an
operation, start with the convention callers already know for that task. For
example, callers familiar with `Date.Parse` can approach `TimeOfDay.Parse`
expecting to supply text and handle a typed parse failure.

These conventions guide API review. When a different shape expresses the domain
more clearly, explain what callers gain and how they will recognize the
difference. Familiar .NET semantics are the starting point for that comparison.

This guide connects the public contract to the Raven code people write against
it. Review the declaration alongside a typical call and a call that handles
failure. The [Raven conventions](raven-conventions.md) cover implementation
style and language idioms in more detail.

## Designing an interface

Start with the operations a consumer needs. Keep an ordinary type parameter
when the consumer chooses the type, as a queue does with `Comparer<TPriority>`.
Consider an associated type when the implementation determines the type and
generic callers need to preserve it, as a reader does with `T::ParseError`.
Use `Self` when a contract refers to the implementing type itself.
See the [interface guide](../website/content/features/interfaces/index.md) for
both declarations and their call sites.

### Choose parameter types by capability

For a public parameter that can accept several implementations, prefer an
existing interface that supplies just the capabilities the operation needs. For example, a function that reads the last title from a
nonempty list can take `titles: List<string>` and use `titles[^1]`. A function
that appends a title takes `titles: MutableList<string>` so it can call
`titles.Add(title)`.

A caller can pass the same `ArrayList<string>` to both functions because
`MutableList<T>` extends `List<T>`. A caller with a `FrozenList<string>` can
use the reader too. The read-only view limits what the reader can do through
its parameter. The owner of a mutable list can still edit it.

Within one implementation, passing a concrete collection between private
helpers is often the clearest choice. For example, Neo.Web builds response
descriptors in an `ArrayList<EndpointResponse>` and passes it through a
recursive helper. Callers of the public `EndpointDescriptor.Responses`
property see a `Sequence<EndpointResponse>`. They can inspect the completed
responses independently of how Neo.Web built or stored them.

## Read-only properties

Use an initialized `val` for a value an instance owns from construction. For example, `EndpointRegistrationClosedError` stores its message and initializes its optional cause and stack trace to `None`. Use `=>` for properties that forward a value or compute it from current state. Both forms give callers a read-only property. Use short case names in initializers and return expressions when the expected union type resolves them, such as `Some(value)` or `Ok(value)`. [Raven property conventions and optional initializers](raven-conventions.md#bindings-properties-and-layout)

## Choosing the outcome

| What can the caller observe? | Usual return shape |
| --- | --- |
| The operation produces a value directly | `T`, or `unit` for an action |
| No execution path returns to the caller | `!` (Never), as in `Panic(message)` |
| A value can legitimately be absent | `Optional<T>` |
| The caller can handle or propagate a failure | `Result<T, E>` |
| Success can also mean there is no value | `Result<Optional<T>, E>` |

For example, `SyncTextReader.ReadLine(maxUtf8Bytes)` can produce a line, reach
end of input, or fail to read it. In a function with a compatible error type,
`let line = reader.ReadLine(limit)?` propagates the read error. The caller still
has an `Optional<string>` and can handle end of input separately.

### Choosing between Failure and Panic

Use `Result<T, E>` when a caller can reasonably encounter the condition through
inputs, configuration or the environment. Recovery can mean choosing another
input, reporting the cause, or propagating it to a boundary that decides what
to do. A command-line app may exit on an invalid URL while a web app invites
the user to correct it. Both can use the same typed `HttpError.InvalidUri`.
Document any partial progress and who owns resources after a failure.

Reserve `Panic` for a broken invariant that prevents the implementation from
honoring its contract. For example, `HttpClient` propagates a URI parser's
`Failure`. If that internal parser produces neither `Ok` nor `Failure`, the
client cannot attribute the problem to the URL. A terminal diagnostic identifies
the broken contract. When the type system proves a case impossible, omit the
case entirely.

### Expressing an impossible outcome

Use `-> !` when every path through the operation is terminal. A method that
returns a value on some paths keeps its ordinary return type. In a terminal
branch, a call to `Panic` can satisfy the expected type directly. Omit any
placeholder value after that call.

When an existing generic contract requires an error type, an implementation
whose failure case is impossible can use `!`. A caller matching
`Result<T, !>` needs only the `Ok` arm. For a standalone infallible operation,
return `T` directly. Keep a concrete error type when callers can encounter it,
however rarely.

Look at the entire payload when deciding whether a case is possible.
`Result<T, Optional<!>>` can contain `Failure(None)`. Likewise, `unit` has
one value and can represent successful completion or a residual with no data.

## Designing the error type

Start with an exhaustive match at the call site. Every alternative should be
reachable from that operation. Share an error type between operations when they
offer the same recovery choices.

- Use a record for one data-bearing failure. A caller that receives
  `JsonDuplicatePropertyError` can read its `Name` directly.
- Use a union when the caller can act differently on distinct failures.
  Several diagnostics can share a case when the same recovery action applies.
  For example, an XPath query over an existing document reports a query error.
  XML input errors belong to the earlier parsing operation.
- Compose existing types when an operation crosses boundaries. An ad-hoc union
  such as `FileReadError | NumberParseError` preserves both causes. Give the
  outer union a name when its cases explain a stage or role the caller needs.
  Retain the original typed payload, including causes supplied by callbacks.
- Use an implicit error conversion sparingly, when the source has one
  unambiguous meaning in the destination. If that meaning depends on the stage,
  wrap the cause explicitly where the stage is known.
- Implement `System.Error` when a reporting consumer needs common diagnostics
  such as a message or cause chain. Keep the concrete type in the public
  recovery contract so callers can use its fields and cases.

At a boundary that handles several failures the same way, it is appropriate
to accept or return `System.Error` or an interface derived from it. Choose
the narrowest contract the receiving code needs. For example, an application
setup routine could return a domain interface such as
`WebApplicationError : Error`, while a diagnostic reporter can accept any `Error`. Pass the original
failure through. The receiver can use the shared diagnostic API, including
`WithContext` to attach context and retain the original cause. At the interface
type, callers lose exhaustive case checking and direct access to case-specific
data. Keep the concrete error or closed union wherever a caller needs to
choose a recovery action. For a program that forwards startup failures to the
host, `func Main() -> Result<(), Error>` is a natural boundary. A standalone
`?` can propagate a failure whose type implements `Error`.

Start with a caller that combines the operations. Define a domain error interface
when that caller handles failures together and can use a common contract, such
as the identity of a resource. Keep an ad hoc union when the caller recovers
differently from each failure and needs exhaustive matching. Adding an
interface at the boundary should preserve the original failure and its payload.

A sealed error interface can express a library-owned set of concrete failures
when an error belongs to multiple operation contracts. For example,
`EndpointRegistrationClosedError` implements both `EndpointTagError` and
`RouteGroupRegistrationError`. Keep the broader reporting interface open
when applications or providers should be able to contribute failures. Adding
an alternative to a closed family affects callers that match exhaustively.

Choose the static error type at each public boundary deliberately. A recovery
boundary can expose a closed family so a match can account for its permitted
implementations. If an implementation carries another closed outcome, handling
the outer implementation alone says nothing about which inner cases were
handled. Match that payload where the recovery action depends on it. A reporting
boundary can widen to `System.Error` and retain the original value and cause;
its signature then promises diagnostics rather than an exhaustive case list.

See [Raven propagation examples](raven-conventions.md#propagating-several-existing-error-types),
[diagnostic members](../api-docs/error-context.md), and the [runtime fault model](errors.md).

## Choosing a constructor or factory

Use a constructor when callers can supply the required arguments and receive a
fully initialized value directly. For example, `PriorityArrayQueue(comparer)`
creates an empty queue with the supplied ordering policy.

Prefer a static `Create` method returning `Result<T, E>` when construction can
report a failure that callers can recover from. For example,
`Date.Create(2025, 2, 29)` returns `Result<Date, InvalidDateError>`. A form can
ask the user to correct the day, and a configuration reader can propagate the
error. The caller receives a valid date only on success. Use a more specific
verb when it describes the operation, such as `Parse` for interpreting text.

A factory can also give callers a convenient way to obtain an interface.
`Comparer.Create<int>((left, right) => right.CompareTo(left))` returns
`Comparer<int>` directly. Wrapping the comparison function has no recoverable
failure to report. Choose the return type from what the operation can report.

See [choosing the outcome](#choosing-the-outcome) and [designing the error type](#designing-the-error-type).

### Construction review, 2026-12-27

| Existing API | Review decision and caller impact |
| --- | --- |
| [HttpStringContent](../runtime/System.Web/src/System.Web/System/Web/Http/HttpContentTypes.rvn) | Implemented. `Create(text, contentType)` returns `UnsupportedCharsetError` before encoding when the supplied charset is incompatible. The caller can select another representation. The text-only constructor supplies the default UTF-8 content type. |
| [HttpMethod](../runtime/System.Web/src/System.Web/System/Web/Http/HttpMethod.rvn) | Implemented. `Parse` returns `InvalidHttpMethodTokenError` with the original token. Parsing canonicalizes known names and retains custom spelling. The constructor preserves the supplied spelling. |
| [HttpStreamContent](../runtime/System.Web/src/System.Web/System/Web/Http/HttpContentTypes.rvn) | Both public factories already validate the length before taking ownership. Both return `HttpContentLengthError`, preserving the supplied length and, for an oversized body, the limit. |
| [PriorityArrayQueue](../runtime/System.Runtime/src/System.Runtime/System/Collections/PriorityArrayQueue.rvn) | Keep the constructor that accepts a comparer. A negative initial capacity violates a programming precondition. A configuration provider accepting capacity from a user can validate it where the setting name and recovery action are known. |

The migration candidates above are recommendations. Each API change needs a
consumer test covering recovery, valid construction and any observable behavior
such as spelling or resource ownership.

## Presenting the proof of concept

The inventory below covers bundled `System`, its Neo projection and the Raven
target. Type categories determine ordinary value/reference
behavior, including reference-type arrays. Runtime-library adaptation for Raven is
ongoing; Neo is outside this experiment and remains unchanged. Descriptions below of explicit `T&` API
contracts are an implementation inventory, not a requirement to preserve that model.
Managed byrefs remain distinct slot-access capabilities; raw pointers belong to native
interop and explicit native storage.

API feedback is an intended outcome of the POC. Familiar platform principles and
useful code compatibility guide the design, while neoCLR can define its own APIs.
Result-based error handling deliberately changes calling contracts and requires
adaptation of exception-based code. Evaluators should help test whether these
contracts are useful and coherent; similarity to .NET does not promise identical APIs.

The POC intentionally makes the library's state of development visible: familiar
.NET APIs, deliberate differences and undecided or missing pieces coexist. These
rough edges give evaluators useful evidence about the experiment and its direction.
Document provisional choices and current behavior clearly, with executable examples
and a coverage matrix. A familiar API name is not a claim of complete .NET behavior,
and implemented preview behavior remains open to revision.

## Modern library direction (2026-09-13)

The author wants modern APIs, including base types and assembly-level functions,
rather than inheriting historical library shapes solely for familiarity. Compare
current .NET designs as well as older APIs. Choose instance members, static helpers
or assembly-level functions by the contract they express, discoverability and target-language
projection; namespace syntax alone is not a reason to change CLI metadata.

Date/time is a future review example: separate date/time data from acquiring the
current time, and investigate a replaceable clock usable in deterministic tests.
This is a library-design direction, not a change to the implemented preview contract.
See [clock alternatives and validation](local-clock.md#future-clock-contract-review-2026-09-13).

## References are values

A `T&` local or parameter contains a reference value. Passing or returning it copies
that reference value, preserving the target's identity; it does not copy the T at
the target. The reference binding and the referenced storage are distinct locations.
Rebinding a callee's reference parameter does not rebind the caller's reference
variable. Writing through the reference changes the shared target.

Neo automatically dereferences managed references in value-access contexts, including
field access, arithmetic and writes through a reference. When a context expects `T&`,
the compiler forwards the reference value. When it expects T, it loads the referenced
T according to the ordinary copy rules. An explicit address expression forms or
selects a reference; it does not require users to manually dereference it afterward.
See [Neo managed access](neo.md) for the supported assignment/rebinding syntax.

Thus “reference parameter” is shorthand for a parameter whose value is a managed
reference. It does not mean that the caller's variable binding is itself passed by
reference. That would require a separate reference-slot contract. Likewise, an
instance byref receiver receives a reference value as `this`.

## Choosing a signature

| Shape | Meaning | Use when |
| --- | --- | --- |
| `T` parameter | Pass a value using T's ordinary copy rules | The operation consumes an input value, stores a copy, or computes a result independently of the caller's slot |
| `T&` parameter | Pass a reference value addressing initialized storage | The operation must mutate that storage, preserve its identity, or explicitly operate through a reference |
| Value receiver | `this` is a value copy | Snapshot-style behavior is intentional and copying is acceptable |
| `.method instance byref` | `this` is a managed reference to the original receiver | Mutation or receiver identity matters; callers supply an address or an existing reference |
| `T` return | Return a value | Produce a result or an independent value using ordinary copy rules |
| `T&` return | Return a reference value addressing existing storage | Expose a stable location with a lifetime that permits the caller to use it |
| Output reference | Assignment obligation on a referenced destination | The operation initializes caller storage; use existing output metadata rather than inventing a pointer convention |
| `T*` parameter/return | Native address and explicit interop obligations | Native APIs or explicit native buffers require a pointer |

Passing T by value does not promise a deep copy of everything reachable from T.
Managed-reference fields retain their targets; pointer fields retain their addresses.
Document such sharing, especially in resource-owning descriptors. Ordinary copying
never implicitly calls `Clonable.Clone` (the archived Neo profile spells it `Clonable<T>.Clone`).

Choose reference contracts for semantics first. A large value may justify an explicit
reference input to avoid copying, but today's writable `T&` is not a readonly borrow.
Do not claim readonly or exclusive access that the runtime does not enforce. Small
numeric inputs and immutable text operations need not become reference parameters
merely because references now exist.

For every public method, record:

- What is copied, mutated, retained, or returned by reference.
- Whether stored inputs are independent values or aliases, and how long they remain reachable.
- Whether a returned interior address remains meaningful after mutation or resizing.
- Expected failure outcomes, terminal faults, and initialization obligations.
- Resource ownership and explicit completion/disposal obligations, if any.

## Lifetime and allocation

A reference argument does not transfer ownership or authorize an invalid escape.
The runtime validates frame provenance when references are returned or stored.
A method may return an address into caller-owned storage that outlives its frame,
or a managed heap reference. It must fault when a return exposes storage owned by
its own ending frame. Taking an address does not silently promote a local to the heap.

A reachable heap reference, including a supported interior reference or interface
view, keeps its managed owner reachable. Heap reclamation follows GC reachability;
it is not deterministic disposal. Frame-owned values follow their frame lifetime.
`Disposable` and `Closable<E>` express explicit resource operations, not heap freeing.
No library contract should require manually invalidating a managed reference.

Returning `T&` must identify the owner and invalidation behavior. A future resizable
managed collection should not promise that an element reference tracks the logical
index after replacing its backing array. Keeping an old array alive can preserve
memory safety while the reference no longer addresses the collection's current item.
Settle that semantic choice before adding an element-reference API.

Pointers do not root GC objects. Native exports of managed storage require an explicit
pin/root lifetime contract before they are supported; the current native collection
buffers are not evidence that arbitrary managed objects can be exported as pointers.
See [managed heap](managed-heap-strategy.md) and [native interop](native-interop.md).

## Collections: first migration

This section records the earlier Neo collection contract. For current Raven
API design, see [choosing parameter types by capability](#choose-parameter-types-by-capability).

`System.Collections.List<T>` and every instance method of `ArrayList<T>` now use
managed-reference receivers. This includes Count, Capacity, Item get/set, Add, the
private bounds-check helper. Interface dispatch receives the original concrete
slot; it does not copy the descriptor to supply `this`.

```text
.interface System.Collections.List<T>
    .method instance byref Add(T value) -> Void
    .end
    .method instance byref get_Item(Int32 index) -> T
    .end
.end
```

`Add(T)` and `set_Item(Int32,T)` still store value copies. `get_Item(Int32)` still
returns a value copy. A mutating receiver does not imply a reference element argument.
When T is itself a managed-reference type, copying T copies the reference, as
described below.

This is a breaking receiver-contract change: direct IL callers must load a managed
address (`ldloca`, `ldarga`, or an existing managed reference) before invoking these
methods. Rebuild artifacts against the matching System library. Interface
implementations must declare the matching byref receiver. Native `InterfaceRef<I>`
views cannot call this managed-receiver contract.

ArrayList holds a reference to shared managed state containing Data: T[]& and Count.
Ordinary copies share the complete collection across growth. Copy() explicitly creates
an independent sequence with shallow element copies. See [the collection contract](array-list.md)
for storage costs, readonly access, checked capacity, GC and migration from Preview 3.

## Generic reference elements

The generic argument determines the stored value and the substituted API signature:

| Constructed collection | Add signature | Item result | Copy behavior |
| --- | --- | --- | --- |
| `ArrayList<Foo>` | `Add(Foo)` | `Foo` | Copy the Foo value according to its field copy rules |
| `ArrayList<Foo&>` | `Add(Foo&)` | `Foo&` | Copy the managed-reference value; preserve the referenced Foo's identity |

Both rows are implemented using managed array storage. No raw-pointer conversion
is involved. Newly allocated spare capacity is uninitialized and contributes no GC
roots. Copies of descriptors may retain shared initialized array slots beyond their
own Count, as described in the collection contract.

There is no need to change generic `Add(T)` to `Add(T&)` to support a list of
references: T is already `Foo&`. Likewise `get_Item` returns T, so it returns a
reference value for this instantiation. Reading a member or writing through the
returned reference in Neo follows it automatically. Users do not write a dereference
operator to access the Foo. Copying/rebinding that returned reference value does not
replace the collection's stored reference; an indexed set replaces the stored value.

Mutation of the referenced Foo is visible through every reference to it. Removing
or replacing an element removes that particular stored reference; it does not
explicitly destroy the Foo while other roots keep it reachable. A managed backing
store must trace reference elements and enforce provenance on writes, including
rejecting references to shorter-lived frame storage when stored in heap storage.
The same rules apply whether Foo was originally a frame-owned value or a managed
heap allocation; the actual owner lifetime determines which stores are valid.

Tests cover reference copying, shared mutation, replacement versus referent
mutation, GC retention/reclamation, invalid frame escapes and automatic Neo access.

## Current library inventory

| API family | Current contract and decision |
| --- | --- |
| `Collections.List<T>` / `ArrayList<T>` | Managed-reference receivers and managed T[]& backing storage; value/reference elements follow T; no Free |
| Native-buffer `Array<T>` | Explicit pointer-containing descriptor with value receivers and caller-managed Free; review together with native-buffer naming and ownership, separately from managed arrays |
| `Disposable`, `Closable<E>`, `Clonable` | Explicit receiver access; Close returns `Result<Void,E>`. Development Raven Clone returns native Self; archived Neo retains Clonable<T>. See [cloning](../api-docs/cloning.md) |
| `EquatableTo<T>` | Readonly managed receiver and T input, aligned with ComparableTo. Preserve value equality, not reference identity; see [migration](equality.md). A separate reference-input comparison strategy remains future work |
| `Optional<T>` / `Result<T,E>` and case accessors | Constructors and extraction use values; keep independent extraction semantics. Review predicate receiver copying separately. Existing TryGet output contracts remain authoritative |
| Numeric operations, Math, parsing | Scalar/value inputs and typed value results remain appropriate; parsing failure is an ordinary Result |
| String, Console, File text APIs | Current text/value inputs and results remain appropriate; host primitives and their wrappers must be changed together if reference inputs are later justified |
| Type / RuntimeTypeHandle | Descriptors and handles describe metadata identity without a boxing requirement. Use typeof(T) for declared types; TypeOf<T>.Of was removed in development on 2026-09-19. |
| `System.Value` and internal runtime helpers | Bootstrap representation boundaries, not the model for new user-facing generic APIs; preserve explicit packing/unpacking and typed binding validation |

No receiver migration should silently change equality into address comparison,
make every type derive from Object, or add an erased-value allocation to satisfy an
interface parameter. The [object hierarchy direction](object-hierarchy.md) remains
separate from addressing mode.

## Neo projection

Neo reads library receiver metadata for instance calls and property getters.
An existing managed-reference expression supplies the receiver directly. An
addressable mutable value can supply its address automatically, as with source
record methods. Immutable values and non-addressable temporary values cannot be
used as writable reference receivers in this subset. Readonly receiver support is
a future language/runtime contract, not an implicit exception for getters.

For example, this Neo function uses the bundled library contract:

```swift
func Append(values: System.Collections.ArrayList<int>&) -> int {
    values.Add(42)
    return values.Count
}
```

The same form works with `System.Collections.List<int>&`; methods and properties
use virtual dispatch through that interface. Neo does not require `*values`.
Generic static factory calls are available in Neo. The complete
[collection example](../examples/source/collections.neo) creates its own owner and
passes references through the bundled List interface.

For a unique library instance method, substituted parameter types supply context,
including reference arguments. Overloaded library methods still select exact signatures;
explicit address expressions select reference inputs, while ordinary value contexts
read through references. Broader contextual overload selection remains follow-up work. Implicit conversions
from references to bundled types into their declared implemented interfaces are
supported alongside source-declared interface conversions. Do not present these
compiler limitations as runtime lifetime or type-system restrictions.

## Upcoming decisions

[Reflection introspection](reflection.md) now applies these rules: Type queries return
owned descriptor values and arrays, preserve T& signatures and reference receiver mode,
and do not retain guest object references. The following items remain queued.

1. Extend the implemented [Neo output contracts](neo-outputs.md) with stronger
   static callee/alias analysis and a future conditional declaration syntax. Ordinary
   and output references already preserve one destination and its provenance; an
   output is not a way to replace a caller's reference binding.
2. Specify readonly observation contracts before broadly converting predicates,
   equality, and large immutable receiver APIs to references.
3. Build on the managed growable collection with explicit Clone and any future
   element-slot views; preserve the documented copy and lifetime contracts.
4. Extend Neo library argument binding as reference-taking APIs are introduced,
   with tests for evaluation order, value/reference overload selection, and no
   implicit addressing of arbitrary value arguments.
5. Design native pinning and exported-handle ownership alongside an actual interop
   scenario; keep raw pointers separate from managed references.

A migration is complete when System metadata and IL, its callers, the verifier/runtime
checks, Neo lowering where supported, examples, and documentation agree. Use executable
examples that exercise both frame and managed heap owners, and verify that value-return
APIs still copy while reference operations affect the intended original storage.

The planned [mutability contracts](mutability.md) place readonly references and
receiver permissions in the runtime, with Neo diagnostics above them. Use these
contracts when implemented; current writable T& APIs do not already promise readonly
access. Immutable bindings and deep object immutability are separate concerns.

The [readonly input-parameter slice](readonly-parameters.md) now enforces restricted
managed access at runtime, with Neo declarations and ParameterInfo.IsReadOnly.
Readonly instance receivers now use the same enforcement and expose MethodInfo.IsReadOnly.
ArrayList Count/Capacity/Item getters and List Count/Item contracts support readonly
observation. [Readonly storage and return signatures](readonly-storage.md) are implemented;
full alias/lifetime analysis remains outside the verifier.

Characteristic placement should follow its meaning: nominal definitions describe
members and relationships; use-site type signatures carry reference access and the
agreed future nullability characteristic; source compilers control binding reassignment.
Slots hold runtime state validated against their signatures. Null will be a special
state for explicitly nullable values or references, not zero/default payloads or
uninitialized storage. Prefer Optional for domain optionality. See [nullability](nullability.md).

## Common ordering and iteration

See [common interfaces](common-interfaces.md) for ComparableTo<T>, Iterable<T>,
Iterator<T> and the List<T> inheritance change. CompareTo and EquatableTo.Equals take T by value and use readonly managed receivers;
see the [equality migration](equality.md). GetIterator and Current use readonly receivers; MoveNext and
Dispose require writable managed receivers. Current returns T without erasing an
explicit T&. ArrayList iterators retain their initial backing buffer and extent,
with documented mutation visibility rather than .NET List version checking.

The historical [ArrayList predicate searches](predicate-search.md) used Optional<T>
for Find, an index/-1 for FindIndex, and Boolean for Exists. The Raven profile now
uses [direct filtering](arraylist-filtering.md), including Optional<Int32> index
results and FindLast/FindLastIndex/FindAll/TrueForAll. [LINQ](raven-query-api.md)
is a separate library surface. These predicates do not require default comparers.


## Preview alignment follow-up — 2026-09-19

After removing TypeOf<T>.Of in favor of typeof(T), the author proposed evaluating
Object.GetType as part of the smallest preview API. This is a candidate for the
next alignment stage, not an implemented member or a finalized requirement. Compare
.NET Object.GetType's runtime-object identity with typeof(T)'s declared identity,
and reuse the existing [type inspection and reference discovery research](type-inspection.md)
when choosing the minimum implementation. Validation must distinguish a base view
of a derived object from its declared variable type and cover unavailable/null
references. Adding an Object member would require an explicit runtime-reference
contract and consumer metadata change; it is outside this API-preserving port.


### Development compatibility principle

The author's 2026-09-19 clarification sets .NET as the ergonomic comparison baseline:
retain the minimum familiar API and developer experience where it serves neoCLR.
Compatibility may break during development, including names, signatures and behavior,
when that supports the smallest coherent preview surface. Record the specific .NET
comparison, benefit, costs and caller migration for each intentional divergence;
existing compatibility alone does not settle the design. This refines the earlier
API-preserving migration scope for the next alignment phase and authorizes the
explicit TypeOf<T>.Of removal above. It does not imply a commitment to the full CLR
object model or to implementing all .NET members.
