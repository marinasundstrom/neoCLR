# Getting started with Raven on neoCLR

[Raven](https://marinasundstrom.github.io/raven/) is the programming language.
neoCLR is a platform built for Raven. Its core library is itself written in
Raven. When you run a program here, it uses neoCLR’s libraries and runtime.

New to the language? Follow [Raven in 60 seconds](https://marinasundstrom.github.io/raven/raven-in-60-seconds.html)
or try the [Raven Playground](https://marinasundstrom.github.io/raven/playground/)
to learn the syntax. The Playground runs Raven on .NET. To try the neoCLR
APIs below, use the [neoCLR bundle](../try/).

<a id="try"></a>

## Run your first Raven program on neoCLR

The collections sample looks up orders by number. Change one number to
see how Raven handles a missing order and a successful lookup.

1. [Install neoCLR](../try/#install) and open the extracted `samples/collections`
   folder in VS Code.
2. Open `application-order-collections.rvn`. Choose **Terminal → Run Task →
   neoCLR: Build and Run (JIT)**. Look for `Unknown order` in the output.
3. Find this `match` expression and change `999` to `303`. Save the file
   and run the same task again.

```raven
match PendingOrder(index, 999) {
    Some(let order) => WriteLine(order.Number)
    None => WriteLine("Unknown order")
}
```

The line that read `Unknown order` now reads `303`. The sample has no order
numbered `999`, so `PendingOrder` returns `None`. Order `303` is pending,
so the function returns `Some` and the first branch gives the order a name.

For the syntax, see Raven’s [pattern matching reference](https://marinasundstrom.github.io/raven/lang/spec/fundamental-patterns.html).
For the library calls, explore [collections and queries](../features/collections/)
and [Optional and Result](../features/outcomes/).

<a id="examples"></a>

## Functions and typed results

```raven
{{RAVEN_SAMPLE}}
```

`func` introduces a function and `let` an immutable local binding. Types can be inferred where the expression makes them clear. Here `?` continues with a successful value or returns the error to the caller; the Result return type makes that outcome visible.

This example uses neoCLR’s Math API, where an overflow is a Result. The same language can consume different library contracts on another target.

[Explore Optional and Result →](../features/outcomes/)

## Macros in Raven

> **Experimental** · neoCLR host macro project references

A Raven macro can translate a template into ordinary writer calls during
compilation. The Markdown sample defines its post list using HTML elements and
a repeating region.

```raven
{{POST_LIST_TEMPLATE}}
```

The list comprehension generates a Raven loop over the local `posts` collection. Each iteration writes one list item.
The macro translates the `href` binding into an `HtmlWriter.WriteAttribute`
call and the label binding into `HtmlWriter.WriteText`. For example, the
label `Café & <茶>` becomes `Café &amp; &lt;茶&gt;` in the HTML source.

The compiler runs the macro on .NET at build time. When a request arrives,
the generated code runs on neoCLR and writes to the page’s `HtmlWriter`.

Raven also uses HTML-shaped macros on .NET. Its Blazor sample expands
`markup!` into a `RenderFragment` and exposes embedded expressions to the
editor. [Explore Raven’s HTML component showcase](https://marinasundstrom.github.io/raven/showcases/html-components.html).

## Data-oriented programming with records

> The record examples use the development compiler and runtime.

A record gives related values a name. You can model a measurement as data and
write functions that take one reading and return another. Here `Reading` carries
a station number, and the derived record `Measured` adds a measured value.

```raven
{{RECORD_READING}}
{{RECORD_MEASURED}}

{{RECORD_MOVE}}
```

`with` copies the record and sets the specified property on the copy. A caller
can keep both readings:

```raven
{{RECORD_MOVE_CALL}}
```

The original still belongs to station 3. The copy belongs to station 8 and
retains the measured value 17. Although `Move` accepts and returns `Reading`,
the copy is still a `Measured`. For supported component types, Raven also
generates equality and hashing from the record’s values. [Record values](#record-values) · [Runnable reading example](https://github.com/marinasundstrom/neoCLR/tree/main/docs/validation/record-copies-20261226)

<a id="patterns"></a>

## Pattern matching

```raven
{{UNION_SAMPLE}}
```

Patterns expose a case and bind its payload. There is no need for a special method to extract Some’s value. Raven also supports classes, interfaces and object-oriented code when identity, lifetime or polymorphism is part of the problem.

[See patterns with the sealed MemberInfo hierarchy →](../features/introspection/)

<a id="callbacks"></a>

## Bindings, mutation and callbacks

```raven
{{FUNC_SAMPLE}}
```

`var` marks a mutable binding. These callbacks capture the same variable: writing 42 changes what the reader observes. Native function signatures describe both value-producing and no-result callbacks; see [Function types](../features/functions/) for their runtime identity and invocation contracts.

For properties, `val` expresses read-only access. Explicit mutability helps readers distinguish a stable local binding from state that may change.

## Operators and checked arithmetic

Use `checked` when integer overflow should stop the computation and `unchecked`
when it should wrap. The innermost context applies. On neoCLR, checked overflow
is a terminal fault. If the caller should recover, choose an operation that
returns a typed failure. [Operator forms and overflow rules](https://github.com/marinasundstrom/neoclr/tree/main/docs/validation/compound-operators#checked-blocks-and-constant-evaluation)

<a id="record-values-in-development"></a>

## Record values

Positional records compare their components by value and derive their hash
from those same components. When comparing record classes through a base type,
the actual record type also matters. In the [measurement example](#data-oriented-programming-with-records),
`with` preserves the derived type while changing the station on the copy.

Generated display includes component names and values. The supported equality
and display operations depend on the component types.
[Record component coverage](https://github.com/marinasundstrom/neoclr/tree/main/docs/experiments/record-components)

<a id="targets"></a>

## The .NET and neoCLR targets

Raven targets .NET by default. For neoCLR, use the matching compiler,
extension and libraries in the bundle. The compiler and language server
run on .NET. The compiled application runs on neoCLR and can use the
libraries available there. Installing a .NET package on your development
machine does not make it available to the application.

See Raven’s [neoCLR language reference](https://marinasundstrom.github.io/raven/lang/spec/neoclr-features.html)
for `module`, `Self`, associated types and intersections. See
[neoCLR and .NET](../comparison/) for platform differences.

<a id="direction"></a>

## Interfaces

Interfaces can supply public default implementations and static helpers. A class's
own implementation takes precedence. Private helpers remain private to the interface.
Private instance helpers and static virtual defaults are not supported.

On neoCLR an interface can also declare an associated type. For example,
`Parsable` declares `type ParseError`. In a method constrained by
`where T: System.Parsable`, `T.Parse(text)` returns `Result<T, T::ParseError>`.
When `T` is `Date`, that error type is `DateTimeParseError`.
[Explore interfaces and their built-in contracts](../features/interfaces/)

## Entry points

Declare `Main` as a file-scope function or a static method. Return an integer
to set the process exit status, or use a unit return for ordinary completion.
An async entry point can await work directly. When startup can fail, return
a typed result as in the [Neo.Web greeting app](../features/neo-web/#build-a-greeting-app).
[Returning a failure from Main](../features/error-handling/#return-an-outcome-from-main)

[Tasks and await →](../features/tasks/#await)

<a id="native-target"></a>

## Native libraries and tools

Raven compiles application and library projects for neoCLR. Consumers import compiled
library metadata without including library sources. The class library covers collections,
Unicode text, JSON, networking and HTTP. The bundled samples demonstrate callbacks,
shared object identity, Tasks and client/server requests.

In VS Code, native metadata supplies completion, hover documentation and read-only
declaration navigation. The project file selects the same references for the editor
and compiler. Library XML and Markdown sidecars supply API descriptions where available.

`neoclr disassemble` inspects metadata and instructions without executing the assembly
or loading its dependencies. Its output is a diagnostic listing, not reassemblable neoIL.

## Generics and numeric capabilities

Local and imported constructed generic classes support inherited storage, virtual
slots, abstract bases and concrete overrides. Generic virtual methods remain
unsupported. [Collection interfaces](../features/collections/#interface-variance)
provide reference-only variance through explicit nominal contracts.

System.Numerics provides AdditionOperators, SubtractionOperators, MultiplyOperators
and DivisionOperators using native Self. Number inherits these same-type
capabilities; generic algorithms can request only the operation they need.
Constrained calls work across library boundaries. A Complex demonstration exercises
arithmetic without imposing ordering; mixed-type contracts and production Complex
edge semantics remain future work.

Checked expressions fault on native overflow. Recoverable numeric APIs are separate
contracts: Int32.Divide returns an expected division error, while the source-local
Result-based addition example remains an API experiment.

## Fields and initialization

Native static readonly initialization is supported. Raven emits
field initializers and explicit static constructors, preserving strict or relaxed timing.
Source and imported consumers run in interpreter, JIT and AOT, including closed generic
owners. The [reflection APIs](/features/reflection/) describe readonly/literal fields and
type initializers, and execute public static field access through the same initialization
guards. Ordinary Raven/.NET behavior remains unchanged.

<a id="generic-record-equality-development"></a>

### Generic record equality

A generic positional record compares each component according to its declared
type. For example, two key/value pairs compare both their keys and their
values. [Key/value pair reference](/docs/key-value-pair.html)
