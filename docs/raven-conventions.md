# Idiomatic Raven in neoCLR

These conventions apply to all hand-authored Raven code in the project: runtime
library implementations, application code, tooling, tests, experiments, samples,
and code shown in documentation or on the website. Apply them when writing or
editing code, not only when preparing examples. The specific bootstrap and test
exceptions below remain applicable. They follow Raven's own source style and feature intent;
neoCLR's target API and bootstrap have narrower capabilities than ordinary Raven
on .NET. Compile examples against the target rather than assuming similar syntax
or host APIs work here.

## Required and optional API arguments (2026-10-14)

Use a non-null parameter type when an operation requires a value. Do not accept
nullable arguments merely to return false or introduce a runtime absence check.
For example, `TypeInfo.Equals`, `AssignableTo`, `AssignableFrom` and `IsSubclassOf`
all require another `TypeInfo`. Use Optional for meaningful absence in typed domain
contracts. Nullable object boundaries remain appropriate when null itself has
specified behavior, such as `Object.Equals(Object?)` and
`TypeInfo.IsInstanceOfType(Object?)`.

## Await asynchronous work (2026-10-09)

Author direction: use `await` by default, including an async `Main`. Prefer ordinary
sequential async control flow in application code and showcases. Use `OnCompleted`
only for a concrete purpose, such as implementing an awaiter/continuation adapter,
observing a cancellation outcome, or testing the callback boundary itself. Document
that purpose. Missing native entry-point I/O pumping is a runtime implementation
gap to fix, not a reason to make application examples callback-driven. Let
`Task<()>`/`Task<unit>` functions complete by reaching the end; omit a redundant
trailing `return ()`. Keep explicit unit returns where an early exit is intended.

## Async-first API naming (2026-10-12)

Author direction: asynchrony is the default for operations that may wait. Prefer
ordinary names such as `Read`, `Write`, `Flush`, `Connect` and `Send` for Task-returning
operations; an `Async` suffix is not required. When exposing both asynchronous and
synchronous versions of the same conceptual operation would be ambiguous, name the
synchronous alternative `ReadSync`, `WriteSync`, etc. Do not make return type or the
presence of a cancellation token the only practical way to distinguish blocking
from asynchronous behavior. Optional-token overloads must retain the same execution
model as their token-taking equivalents.

This does not require every operation to return Task or every immediate operation
to acquire a Sync suffix. Pure computation, collection access, properties and other
naturally immediate operations retain ordinary names. A Task-returning operation
may complete inline, as for memory I/O; it need not schedule work. Do not implement
a synchronous alternative by secretly blocking on a Task unless that behavior is
explicitly supported and justified for the runtime's scheduling model.

This is an author-directed naming divergence from .NET, which remains the primary
ergonomics reference. Benefits are uncluttered default call sites and conspicuous
synchronous alternatives; costs are porting/name differences and coherent migration
of existing APIs, examples and metadata. Preserve await/cancellation/ownership and
error semantics rather than changing them as part of a rename. Compiler-recognized
protocol names require coordinated compiler/runtime work, not mechanical renaming.
Async capability type names and disposal-versus-graceful-shutdown contracts are
separate design decisions, not automatically renamed by this policy.

The just-added stream members still have Async suffixes. Their planned migration
is recorded in [stream design](stream-design.md#async-first-naming-direction--2026-10-12);
keep reference documentation truthful until that implementation slice lands. Raven's
ordinary .NET target continues to use the actual .NET API names.

## Scoped iterator cleanup (2026-10-10)

Prefer `use iterator = source.GetIterator()` when explicitly driving an iterator.
Prefer `for` when consuming each element expresses the operation naturally. Keep
explicit iterator control when it avoids unnecessary Current reads, preserves
short-circuit behavior or makes the state machine clearer; use is the cleanup
convention in that case. Concision alone is not a reason to change iteration. Compiler 494dede84 supplies
synchronous native iterator cleanup on exhaustion, break, return and outward
transfers, in lifetime order with `use`. Terminal Faults do not unwind resources;
leave a loop/scope before raising a deliberate fault when disposal is required.
Compiler b939cd696 omitted native for cleanup; that historical gap is fixed in
the pinned integration compiler. Ordinary .NET iteration retains its behavior.

### Runtime source audit

The 2026-10-10 review applies the author's semantic/performance constraint:

| Source/operation | Decision | Reason |
| --- | --- | --- |
| ArrayList/ArrayQueue/ArrayStack/HashSet iterable construction | for | Each visited element is copied once, in the same order. |
| String character snapshot | Deferred; existing explicit iterator retained | It is a natural for candidate. Immutable Char[] admission is now fixed, but full String(sequence) AOT still hits reference-constructor call admission. Qualify that path before changing it. |
| Any(predicate), All, Fold, First(predicate) | for | Element consumption and early exit express the query directly. |
| Any(), First(), Last(), Single(), predicate Last/Single | use with explicit iterator | Preserve advance-only probes or the existing stateful first-match/remainder algorithm. |
| Count overloads, HashMap.CopyItems, selector ToMap | Explicit disposal retained | Deliberate overflow/duplicate Faults must occur after disposal; terminal Faults do not unwind. Count() also avoids Current reads. |
| Lazy query iterator Dispose and Concat/FlatMap transitions | Explicit disposal retained | Sources live across MoveNext calls; inner sources end at transition boundaries. |
| HTTP, DNS, sockets and cancellation registrations | Explicit disposal retained | Callback/state-machine ownership spans method calls; cleanup timing precedes completion/cancellation. |

The review does not mechanically replace index loops or linked-list walks. It
adds no collection materialization or per-element allocation. The qualification
consumer checks exact acquisition, MoveNext, Current and disposal counts for
queries, including early exits. These checks establish equivalent iteration work;
they are not timing or allocation benchmarks. .NET foreach/using remains the
structured-ownership comparison; the native terminal-Fault distinction is unchanged.

## Native module declarations (2026-10-10)

Use `module System.Collections` (or the appropriate qualified module name) in
neoCLR-native Raven sources. The compiler accepts legacy `namespace` spelling,
but new and maintained native examples should express their logical module owner.
This is source organization, not an assembly rename or a new physical image.
Prefer naming an assembly after its main/root module namespace. The name is a
packaging convention, not a required match; several assemblies can contribute to
one namespace and an assembly can contribute several modules.
Ordinary .NET sources and C# reference declarations retain namespace syntax.
See [declaration modules](declaration-modules.md) for metadata and compatibility.

## Assembly-level members and qualified names (2026-10-08)

Author clarification: types, functions and constants can be assembly-level members.
Their names include namespaces. Assembly identity supplies ownership; the namespace
is part of the qualified name and supports source lookup/imports.

For example, System.Runtime declares the type `System.String`, the function
`System.Math.Sign`, and the constant `System.Math.Pi`. The metadata may store the
namespace and simple name separately; together they represent the qualified name.
Function overloads also retain signatures. A qualified name alone does not replace
assembly identity when resolving dependencies. Type-owned members and nested types
retain their declaring-type relationships.

Use **assembly-level function**, **assembly-level constant** or **assembly-level
member** in APIs and documentation. The existing `Namespace` metadata property and
namespace imports describe name qualification. This terminology does not change
CLI instruction semantics, runtime storage, overload identity or ABI conventions.

## Sources and scope

Reviewed in the Raven `neoclr` checkout on 2026-09-19, revision `9b2a558ae`:

- [Raven style guide](https://github.com/marinasundstrom/raven/blob/9b2a558ae/docs/lang/style-guide.md):
  indentation, bindings, spacing, file organization and one statement per line.
- [Feature meaning](https://github.com/marinasundstrom/raven/blob/9b2a558ae/docs/lang/feature-meaning.md):
  model the domain before selecting syntax; use patterns to establish facts.
- [Absence and failure](https://github.com/marinasundstrom/raven/blob/9b2a558ae/docs/lang/features/option-and-result.md)
  and [patterns](https://github.com/marinasundstrom/raven/blob/9b2a558ae/docs/lang/features/patterns.md):
  Optional, Result, propagation and exhaustive interpretation.
- [Properties specification](https://github.com/marinasundstrom/raven/blob/9b2a558ae/docs/lang/spec/properties-and-events.md):
  property-first declarations and expression-bodied computed getters.

Those links identify the reviewed source revision, which may remain local until
pushed. They document language guidance, not a claim that every Raven/.NET feature
is admitted by neoCLR's preview importer. Examples below use the neoCLR contracts;
for example its Result error case is named `Error`.

## Bindings, properties and layout

Use `let` for an immutable local binding and `var` when reassignment is needed.
Use `val` for a read-only property. `val` remains legal for locals, but matching
Raven's standard spelling makes the roles easier to distinguish. Neither `let`
nor `val` promises deep immutability of an object.

For ordinary private storage, prefer private `var` or `val` declarations. Raven
emits these storage members as fields rather than CLR properties; a private computed
property with an accessor remains a different construct. Use explicit `field` when
field declaration itself is intended, whether public or private, or for a concrete
compatibility requirement. Bootstrap validation should inspect the emitted metadata
contract, not require explicit `field` syntax in the source. This author clarification
was recorded on 2026-09-24; it does not require rewriting every existing storage
declaration at once.

Prefer an expression-bodied property for a single getter expression:

```raven
val DeclaringType: Optional<TypeInfo> => Some(StoredDeclaringType)
```

Use properties for contextual state or identity, such as TaskQueue.Current and
TaskQueue.Default, including internal Raven-facing runtime-service accessors. Native
transport calls behind those getters remain implementation details.

Use a getter block when it actually needs statements, and retain explicit accessor
contracts when setter visibility or initialization matters. Interface declarations
still describe the contract rather than an implementation.

Use four spaces, one statement per line, a blank line between declarations and
logical groups, and braces on multiple lines for control flow with a body. A short
expression is useful; compressed control flow is not a goal. Infer obvious local
types, but annotate a binding when it supplies an important expected union or
interface type.

## Construct cases and extract payloads

Use case constructors rather than spelling out both the case and carrier storage:

```raven
import System.*
import System.Optional.*

func FindPrice(product: int) -> Optional<int> {
    if product == 7 {
        return Some(42)
    }
    return None()
}

let price: Optional<int> = Some(42)
```

Imported cases also avoid qualified Result factories when the expected carrier is
known:

```raven
import System.*
import System.Result.*

let failure: Result<int, string> = Failure("Unavailable")
```

Prefer this to repeating `Result<int, string>.Failure("Unavailable")` on the right.
The same rule applies to Optional and other imported union cases throughout runtime
code, samples, tests and website content. Keep qualification when required to
resolve a name or provide type information that cannot otherwise be inferred.

The development library removes the legacy `System.Error` message wrapper that
collided with this case name. Rebuild the reference library and callers together;
older SDK/reference bundles can still require qualification.

The return type or annotation supplies the carrier type. Keep that context: an
unannotated case construction can infer the case type instead of the intended
carrier. Qualify a constructor when required to disambiguate a name. The desired
`Optional<T>.Some(value)` spelling is not currently exposed by this target's Optional
reference contract; imported `Some(value)` works and is the tested spelling here.
Do not add explicit carrier wrappers merely to compensate for a missing expected
type. Payload-free construction currently uses `None()` in these target samples.

For a typed binding in a match arm, prefer `Type name => ...` (for example,
`string text => ...`). Raven also supports `let name: Type => ...`; the author
prefers the type-first form in this position (2026-10-15). When only a payload
is needed, prefer a supported positional pattern (`Response(let value)`) or a
property pattern (`Response { Value: let value }`) to binding the whole object
and immediately accessing a member. Use a type-only pattern (`int => ...`, `() => ...`) when no value is needed,
and a whole-value capture (`int no => ...`, `Foo foo => ...`) when the arm needs
the value itself. These are style preferences, not semantic rules.

Prefer a case pattern or destructuring over `IsSome` followed by
`GetSomeCase().Value`:

```raven
match FindPrice(7) {
    Some(let price) => Console.WriteLine(price)
    None => Console.WriteLine("Product not found")
}
```

With `import System.Optional.*` and `import System.Result.*`, prefer plain case
patterns (`Some`, `None`, `Ok`, `Error`) over member case patterns (`.Some`,
`.None`, `.Ok`, `.Error`). The imports bring the case names into scope; a leading
dot is unnecessary. Qualify a constructor only when name resolution requires it.

Use `if value is Some(let item)` when only the present branch needs work. Use
`match` when every alternative needs meaning. Nested patterns can unpack nested
carriers, such as `Some(Ok(let number))`. Use `_` for a payload that is genuinely
unused; do not hide distinct meaningful cases behind a catch-all.

Use `?` to propagate compatible absence or failure when the current function
cannot add useful handling. Return typed Result errors for expected failure and
Optional for meaningful absence. A fault is not a substitute for those ordinary
outcomes; it is appropriate when an invariant required for execution has failed.

## Completion and the unit spelling

Keep Raven's `unit` keyword for now. In the neoCLR target it maps to System.Void,
with `()` as its value. Use `Result<unit, E>` for completion or an expected error.
The target does not introduce a separate System.Unit runtime type. Ordinary calls
with no result still leave no value on the execution stack; the compiler supplies
the unit value when an expression or generic payload requires it.

The author considered a lowercase `void` source keyword, then chose to keep `unit`
for now. No new keyword or compiler policy is required. System.Void remains a valid
explicit type spelling in existing samples and bootstrap declarations.

## Model contracts rather than implementation details

Use an enum for named constants, a union for a closed set of payload-bearing
alternatives, and a sealed interface hierarchy when separate type identities are
part of a closed model. Prefer exhaustive named cases so additions force a review.
For MemberInfo that means TypeInfo, FieldInfo, MethodInfo and PropertyInfo. Keep
the cases together in one source file, as Raven requires for a sealed family.

Use a class for identity, lifecycle or encapsulated state; do not create one just
to hold unrelated operations. Plain functions suit operations without an owner.
Choose collection interfaces by the required capabilities. Introspection queries
return Sequence<T>: Count, indexing and iteration are public, mutable array
storage is an implementation detail.

Keep ordinary .NET boundaries recognizable where they are part of an integration
contract. neoCLR's own API choices may deliberately differ; document their meaning
and migration instead of silently reproducing .NET shapes or treating different
spelling as an improvement.

An empty-case union such as SocketError is a basic union, not the main motivation
for the feature. Unions are particularly useful when variants carry their own
different data. Enums remain appropriate for a set of named constants; choosing
standard syntax for an existing union does not require choosing unions for all
finite sets. SocketError remains a union in the current API.

## Prefer standard union declarations

Use Raven's standard `union` syntax for class-library unions by default. It supports
payload-bearing cases, ordinary methods and computed properties; an authored
`override ToString()` can provide domain-specific diagnostics. Keep case construction
and pattern matching in source instead of hand-writing erased storage, constructors,
predicates and checked accessors for each domain error family.

Do not require an `Is*` property or `Get*` accessor for every case, including cases
in Optional and Result. Prefer construction and patterns through the generated case
contract. Existing helpers are implementation history, not a template or condition
for recognizing every future union. Migrate applicable existing unions to standard
syntax; document any remaining manual exception and its blocker.

Within a union, prefer unqualified case names in `match` arms when they resolve
unambiguously. SocketError.ToString exercises this form for every declared case,
including boxed calls. Keep qualification where it clarifies an external union.

Hand-authored carriers are rare exceptions. Record the concrete bootstrap or runtime
constraint that requires one and the condition for removing it. Existing custom
carriers are migration candidates, not templates for new APIs. An importer gap should
first become a reduced compiler/bridge test; do not silently turn it into a permanent
manual implementation requirement.

Separate source authoring, the public member contract and physical storage. Using
standard syntax does not commit neoCLR to the .NET ABI or a particular Raven lowering.
Validate construction, extraction, inactive/default states, copying, boxing and GC
for the target representation. Broader .NET comparisons inform that decision without
requiring binary compatibility.

## Bootstrap exceptions and validation

The current Optional/Result carrier implementation is hand-authored to satisfy the
compiler/runtime union metadata and storage contract. Its checked case accessors,
TryGet methods, constructors and residual/output adapters are current bootstrap
plumbing. Their continued need must be assessed as normal union emission becomes
supported; this is not a permanent exemption from the standard-syntax policy.
Replacing their implementation with patterns that call those same methods could
create recursion. Ordinary callers and teaching samples should use patterns;
removing the ABI is a separate compiler/runtime change, not this style cleanup.

Likewise, case-payload mutability tests intentionally manipulate case values to
verify copy semantics. Rejection fixtures may intentionally use invalid or low-level
syntax. Generated neoIL and historical proposals are not style-edit targets.

Direct compiler probes must configure the target core and unit type just as
`NeoCLR.Raven.props` does; otherwise `()` can denote the host unit type instead of
neoCLR System.Void. Do not reintroduce carrier wrappers to mask that mismatch.

Run edited samples through the saved-project runner, regenerate changed Raven
runtime slices, and check source admission when declarations change. The
[Optional sample](experiments/raven-target/samples/library-option.rvn),
[nested type sample](experiments/raven-target/samples/library-nested-type-info.rvn)
and [runtime descriptors](../runtime/System.Runtime/src/System.Runtime/System/Introspection/Descriptors.rvn)
provide executable examples of these conventions.

## Query operator terminology

For the neoCLR development API after Preview 8, use `Filter` and `Map` with initial
capitals. Follow [the naming principle](api-policy.md#query-operator-naming-direction-2026-09-19)
rather than copying every .NET name or mechanically copying another language.
Preview 8 uses `Where` and `Select`; its published samples remain unchanged.
C# tooling still targets .NET and keeps its actual .NET method names.

## Extension declarations

Use Raven's extension syntax for APIs intended to be called as extensions:

```raven
public extension OptionalOperators<T> for Optional<T> {
    func Map<U>(mapper: (T) -> U) -> Optional<U> {
        return self match {
            Some(let value) => Some(mapper(value))
            None => None
        }
    }
}
```

Import System.Optional.* for these case patterns. The receiver is self; the compiler
emits the extension marker and ordinary static call contract. Do not rely on a
bootstrap declaration alone to turn an ordinary runtime static class into an
extension API. See [supported extension boundaries](raven-extension-methods.md).

## Lambda signatures

Use direct function callbacks as the default notification contract (author direction,
2026-10-30). Accept them through constructors or registration methods as appropriate
for the owner's lifecycle. Registration APIs should make callback removal and capture
lifetime explicit, for example by returning Disposable. Prefer a discriminated union
when notification variants require different payloads; do not duplicate a union tag
with a separately mutable kind field. Library-level event support is future work,
not a prerequisite or an API to simulate today. This applies to notifications; keep
Task/await as the default for asynchronous operations with a completion result.

Spell callback types with Raven function syntax: `(T) -> U` or `() -> Void`,
including callback fields and generic type arguments. Let the receiving contract
supply lambda parameter types where possible. Native callbacks use structural
function signatures; temporary CLI reference projections use their documented
Func/Action transport. See [the bridge contract](raven-cli-bridge.md).

Prefer inferred callback types when the receiving method supplies enough context:

```raven
let fallback = absent.OrElse(() => Some(7))
```

Write idiomatic Raven throughout the project, including the runtime library.
Do not add type annotations merely to explain the language or spell out what is already
clear from the operation and surrounding code. Prefer inference for locals and
callbacks; retain annotations only when the compiler requires them or a contract
would otherwise be unclear. Examples must compile as shown. Record required
compiler workarounds in the relevant technical notes without turning the example
into a language tutorial. For example, the development outcome sample currently needs
`Then((value: int) -> Result<int, string> => Ok(value + 1))`; the shorter
union-returning callback fails inference in Raven SDK .15. Both OrElse callbacks
in that sample compile without annotations.


## Presenting Result and Optional APIs

Author direction, 2026-09-23: ordinary samples should prefer `?` for propagating
errors through a compatible Result and pattern bindings for optional values, rather
than requiring a match at every call. Combined Result<Optional<T>, E> is a useful
example: propagate E, then bind Some or handle None. Use match when explaining case
structure, applying different policies to cases, or handling the final error at an
application boundary. Do not silently discard errors merely to shorten a sample.

Author clarification, 2026-09-25: this preference applies to all examples showing
how to write user code, including propagation through Optional where the enclosing
contract supports it. Explicit union handling remains appropriate when it expresses
a real decision. Keep diagnostic assertions in fixtures separate from the ordinary
application example; see the [buffered POST example](experiments/http-post/Sample.rvn).

For code after a successful binding, the current toolchain uses
`let Some(input) = expression else { return ... }`. The else branch must exit.
For a success block, use `if let Some(input) = expression { ... } else { ... }`.
Compile the sample before publishing syntax or interpolation examples. See the
[Console propagation examples](experiments/console-streams/README.md).

With the current Raven precedence fix, prefer `await Foo()?` and `try Foo()?`.
Propagation applies to the complete await or try expression; `(await Foo())?` and
`(try Foo())?` do not need the outer parentheses. Parenthesize the operand only
when inner propagation is intended. Use a matching compiler when verifying samples.

## Scope error types to a recovery contract

Choose the error type of a public `Result<T, E>` from the failures a caller can
actually recover from at that entry point. Share an error union across operations
when they have the same recovery contract. Membership in the same namespace or
data format is insufficient reason to share it. A useful review question is
whether an exhaustive match at a call site needs branches the operation cannot
produce.

For example, selecting nodes from an existing XML tree can reject the XPath
expression or namespace bindings. An XML input or DTO mapping failure belongs
to the operation that parses or maps the document. Within one query API,
several syntax diagnostics can share an invalid-expression case when callers
recover from them the same way. Separate cases when a caller can act differently.

Use a record when the error has one meaningful form and carries data. For
example, an invalid query expression can carry its diagnostic message in a
record. Callers can read the message directly after matching `Failure`.
Use a union when the contract has distinct alternatives. Functions can share
a record or a union when each reports the failures that type represents.

When an operation spans contracts, compose their errors at that boundary.
Use a union of existing types when the original causes are sufficient. A named
outer union with a typed cause is useful when the caller must distinguish
stages or roles, such as reading a document and then querying it. Preserve
the original payload. Choose these public types before considering how `?`
propagates between them. Use an implicit conversion extension sparingly, when
the source error has one unambiguous meaning in the destination contract. If
the same cause can mean different things at different stages, wrap it explicitly
where the stage is known.
See [propagating several existing error types](#propagating-several-existing-error-types).

### When to implement System.Error

Choose the concrete recovery type first. Implement `System.Error` when a
reporting boundary needs to handle that type alongside other errors, for
example to format a diagnostic, attach context, or follow its cause. Public
visibility or membership in a named error category invites this question but
does not by itself justify implementing the interface.

A file reader can return `FileReadError` for precise recovery while a logger
formats it through `System.Error`. For a duplicate JSON property, a caller
can recover directly from the record's `Name`. Keep that record simple until
a consumer needs common diagnostics. An ad-hoc union can expose independent
causes directly. `Result` and propagation work with all of these shapes.
[Diagnostic members and context attachment](../api-docs/error-context.md).

## Propagating several existing error types

Prefer an ad-hoc union when a function composes independent operations with different
error types and callers should see the original causes. For example,
`Result<Config, FileReadError | NumberParseError>` allows either error to propagate
with `?`, without a shared base type or converters written only for forwarding.
The alternatives remain discoverable in the signature. Apply this to implementations,
examples and tests when it reduces boilerplate and makes their intent easier to read.

Use the same spelling directly in generic constructors and method type arguments;
no alias is needed. After extracting `Failure(let error)`, narrow with a typed pattern
such as `error is FileReadError fileError`, then inspect the nominal error's cases.

See the [configuration loader](experiments/adhoc-error-unions/Config.rvn), the
[HTTP JSON implementation](../runtime/System.Web/src/System.Web/System/Web/Http/Json/JsonClientOperations.rvn),
the [async composition regression](experiments/http-json-client/PropagationChecks.rvn),
and [JSON mapping orchestration](experiments/json-object-mapping/Main.rvn).
The HTTP JSON client exposes `HttpError | JsonError` so a caller can handle
transport and serialization failures independently. Review each alternative
against the entry point's recovery contract. If a function only parses JSON,
use the parser's error type when composing it with the transport error.
A broader JSON error inside an ad-hoc union still exposes its unreachable cases.

Keep nominal error types or unions where their cases add domain meaning, context,
encapsulation or a stable public boundary. They remain preferable for many public
APIs. For example, XML deserialization exposes `Setter(property, reason)` so the
caller can identify the property whose assignment produced a reflection failure.
Do not flatten distinct cases merely because they contain other error types;
HttpError.Content and SecureTransport both carry StreamError but mean different
things. Use implicit converters or an explicit adapter for intentional domain
mapping, as the report application's AppError boundary does. Compatibility matters
when changing existing signatures. Native structural union values remain planned;
the current bridge uses System.Union carriers with two through five alternatives.

## Propagating errors through conversions

Raven's `?` can implicitly convert the error to the enclosing Result's error type,
including a conversion defined in an extension. Keep domain adaptation owned by the
application. The HTTP status compiler fixture exercises this extension:

```raven
extension HttpErrorConversion for HttpError {
    static func implicit(error: HttpError) -> AppError {
        return AppError.Http(error)
    }
}
```

A function returning `Result<int, AppError>` can propagate `Result<int, HttpError>`
with `?`; Raven reports RAV1506 for that conversion. The
[HTTP status fixture](experiments/http-status/Main.rvn) also checks propagation to
Object through boxing. Matching the nested cause retains structured information;
converting to Object loses that static structure. Use conversions deliberately at
application boundaries, not as a replacement for distinct error contracts.

Author direction, 2026-09-25: keep application-specific converters near the consuming
method or in its nearby declarations. Map each lower-level error into a meaningful
common application error so `?` can preserve readable method bodies. This is an
organizational preference, not a claim that conversions can be declared inside methods.

Future exploration: System.Error could own a common wrapping conversion that preserves
the original error as its cause and supports added context. The author points to
Raven.Core's Error interface as a reference. Interface conversion lookup, wrapper shape
and cause/context contracts still need investigation; neoCLR does not implement them
in this slice. Generic wrapping would not replace domain-specific application mapping.

## Pattern-friendly public contracts

Consider deconstruction when designing ordinary classes as well as records. A useful
Deconstruct contract can expose a stable semantic view for matching/extraction without
promising value equality, copying or immutability. Choose components and ordering from
real caller examples; do not mechanically expose all stored members. Named properties
remain useful alongside positional patterns. This author direction (2026-09-25) asks
for deliberate Raven-oriented API design, not wholesale adoption of .NET API shapes
or automatic Deconstruct members on every type.

The author subsequently clarifies that patterns are optional developer-experience
choices, not a preferred style. Property patterns inspect readable properties and
must be distinguished from positional patterns requiring Deconstruct. Compile concrete
examples; Raven rejects combining outer `if let` with an inline `let` binding inside
that same pattern. Prefer direct properties, patterns or ordinary branching according
to the sample's purpose, without imposing a universal style.

For captures, distinguish an outer binding context from an `is` pattern. The author
clarifies these forms: `let Ok(HttpResponse { Headers: headers }) = result` inherits
capture binding from the outer `let` (handle refutable bindings as required), whereas
`if result is Ok(HttpResponse { Headers: let headers }) { ... }` uses an explicit
inline capture. The status fixture covers both forms alongside `if let`.

### neoCLR interface names (2026-10-08)

Use descriptive interface names without the .NET `I` prefix. In particular the
neoCLR async compiler protocol is `AsyncStateMachine` and `TaskAwaiter`; Raven's
.NET target continues to use .NET's own identities. This is a naming consistency
choice, not a new dispatch or performance capability. Migrating old neoCLR
artifacts requires recompilation with a matching compiler/runtime bundle.

## Descriptive test and benchmark names (2026-10-26)

Author clarification (2026-10-29): prefer backtick identifiers when stating test
behavior. Traditional names are valid when they already communicate the test
clearly; backticks are not required for every test. Whenever a test needs a prose
description, put it in its backtick identifier and use `[Test]` rather than a Test
attribute description. Retain attribute descriptions only in fixtures exercising
that feature. Helpers and data sources keep conventional, meaningful names.
Do not add alphabetic prefixes merely to force an execution order; ordinary tests
must be independent. Contract fixtures may intentionally test ordering.

For benchmarks, choose concise, stable workload names; avoid changing identifiers
for editorial changes to reports. Attributes still mark discovery and carry data
rows/categories; they are not replaced by naming conventions.

neoCLR metadata already preserves Unicode and spaces. The discovery adapter must
quote source references and preserve scalar text in generated literals. Renames
change IDs, selectors and ordinal order. Update active expectations/callers and
retain historical evidence under its original selectors. The 2026-10-29 migration moves descriptions from 464 ordinary
runtime/extension test attributes into 461 backtick identifiers and three existing
clear traditional identifiers. Existing descriptive names, helper names and
attribute-description contract fixtures are retained. See the
[migration inventory and focused checks](validation/descriptive-test-names-20261029/README.md). See [testing](../api-docs/testing.md) and
[benchmarking](../api-docs/benchmarking.md) for the development-only contract.

## Unused results and explicit discards

Decide what needs handling from the type of the **whole expression**. Apply
this rule after `await`, propagation (`?`) or unwrap-or-fail (`!`).

- A statement producing `unit` needs no discard. Write `html.WriteText(text)?`
  for a fallible write in a function that propagates the stream error.
- Handle a bare `Result` or `Optional`, including `Result<unit, E>`. Returning
  the carrier passes responsibility to the caller. Propagation handles one
  layer: `Result<Optional<Page>, E>` still yields an `Optional<Page>` to handle.
  Unwrap-or-fail also handles one layer. For a terminal write failure policy,
  `html.WriteText(text)!` yields unit and needs no discard. If `lookup()!`
  yields an Optional, handle that Optional.
  Await or return tasks and handle the resulting value. An explicit discard is a deliberate
  decision to give up that information. For example, `_ = html.WriteText(text)`
  explicitly accepts losing a stream failure, while `html.WriteText(text)?`
  propagates it. Prefer propagation in renderers.
- When a successful operation also yields a meaningful value, use it or mark the
  intentional discard. For example, `_ = stream.Seek(0)!` ignores the new
  position after checking success.
- Treat the tail position separately. When its value supplies the implicit
  return, check it against the function's return contract. A final `unit`
  expression in a `unit` function needs no discard. An explicit `return` can
  clarify which value the author intended to return.
- Prefer quiet ordinary statement positions for incidental success results.
  Reserve an unused-result warning for a clear obligation, such as a failure,
  an unawaited task or a computed value the caller would otherwise lose.
- For analyzer design, distinguish an in-place operation whose return value is
  optional from one that computes a replacement. For example, discarding
  `ImmutableList.Append` loses the new list. A return type matching the receiver
  by itself is insufficient evidence that a result is optional.

A candidate for Raven is to let libraries declare which return values must be
used and which are incidental to an operation. Kotlin's default checker uses
API markings, supports a broader project mode, and carries those contracts to
downstream consumers. In Raven any permission to ignore a successful value
would still need to preserve the obligation to handle an enclosing `Result`.
See [Kotlin's unused return value checker](https://kotlinlang.org/docs/unused-return-value-checker.html).

These are call-site conventions. Diagnostic coverage varies by compiler entry
point. A build passing alone does not establish that its unused-result analyzer
was active.

## Recoverable failures versus terminal failure (2026-10-30)

Author direction: choose Result when the API should signal a recoverable failure
that callers can handle or propagate. Use terminal failure when the failure is
outside the operation's supported recovery contract. Decide from the meaning of
the failure and realistic caller responses, not merely from the availability of
`?`, `!`, error unions or implicit error conversions.

An overflow does not automatically require Result: exceeding an internal bound
may be a terminal failure, while exceeding a caller-controlled quota may warrant
recovery such as rejecting input or choosing another strategy. Rarity alone does
not determine recoverability. Do not make every potentially failing operation
return Result, or convert recoverable failures into terminal failures merely for
shorter call sites.

For a recoverable API, document the error cases and the state left after failure,
including partial progress or mutation guarantees. Operators and error conversions
help consume that contract; they do not establish it. A caller may deliberately
choose `!` when its own context treats a recoverable failure as terminal. Add a
separate recoverable operation only when a concrete use case warrants it; this
convention does not mandate Try variants or a blanket migration of existing APIs.
See the [StringBuilder discussion](design/string-building.md#result-returning-appends-reconsidered--2026-10-30-proposal).

Console input is a concrete use case: a small interactive program may choose `!`
on a Result-returning read when it cannot usefully continue after an I/O failure,
while reusable code can propagate or handle the same error. ReadLine returns
`Result<Optional<string>, TextReadError>`; unwrapping its Result still leaves Optional
and preserves EOF as a separate outcome to handle. Do not automatically unwrap
both layers or make EOF terminal. Console Write/WriteLine currently return directly;
this guidance does not add Result returns or unwrap operators to those calls.

## Terminal panic calls

Prefer `import System.*` and `Panic("diagnostic")` for an unrecoverable error.
Use `Result.Failure` for recoverable errors. The qualified `System.Panic` spelling
remains valid; the former `System.Fail` name has been removed.
