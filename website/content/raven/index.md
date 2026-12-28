# Raven language and neoCLR integration

> **Preview availability** — The record examples use the development compiler and runtime.

Raven is a typed, general-purpose language for .NET, influenced by C#, Swift, Rust and Kotlin. It combines modern and familiar programming concepts, with expressive pattern matching, functions, classes and interfaces, and is the first language being adapted to neoCLR.

Raven targets both .NET and neoCLR. Each target has its own libraries and runtime capabilities.

[Who Raven and neoCLR are for](../who-its-for/) introduces the combination of familiar
managed programming, explicit outcomes and native deployment.

[Raven website ↗](https://marinasundstrom.github.io/raven/) · [Try the language playground ↗](https://marinasundstrom.github.io/raven/playground/)

The playground introduces Raven syntax; use the [neoCLR bundle](../try/) to run
programs against neoCLR’s libraries.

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

The current Raven compiler is written in C# and hosts macros on .NET. At build time, the macro uses Raven’s .NET compiler API to generate code. At request time, that code runs on neoCLR and writes to the page’s `HtmlWriter`. The Raven bootstrap project is porting the compiler to run natively on neoCLR.

Raven also uses HTML-shaped macros on .NET. Its Blazor sample expands
`markup!` into a `RenderFragment` and exposes embedded expressions to the
editor. [Explore Raven’s HTML component showcase](https://marinasundstrom.github.io/raven/showcases/html-components.html).

## Data-oriented programming with records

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

Raven normally targets .NET and can use its libraries. The compiler and Language
Server run on .NET; the VS Code extension uses that server for editor features.
neoCLR and its applications do not require .NET at runtime.

The neoCLR target emits native PE metadata and instructions directly. Both compiler
and editor import native library metadata, so completion reflects neoCLR's types
and members. System.Runtime is built from Raven source using explicit runtime
contracts; production library construction requires no CLI semantic core or
CoreProbe bridge. Compiler tooling running on .NET does not make host .NET types
available to a neoCLR program.

This gives us a source language for applications and for the Raven-authored System.Runtime library. It also makes language and runtime gaps visible through real programs. It is not a promise that arbitrary .NET libraries or every Raven feature already run on neoCLR.

<a id="try"></a>

## Try Raven in a neoCLR project
Start with a `.rvnproj` project in VS Code or the terminal. Our setup guide covers downloads, prerequisites, the project file, build/run tasks and expected output.

[Try neoCLR with Raven →](../try/)

For the language’s ordinary .NET target, visit [Raven’s language website](https://marinasundstrom.github.io/raven/). The target and available libraries differ from this experiment.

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
