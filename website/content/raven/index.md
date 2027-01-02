# Getting started with Raven on neoCLR

[Raven](https://marinasundstrom.github.io/raven/) is the programming language.
neoCLR is a platform built for Raven. Its core library is itself written in
Raven. When you run a program here, it uses neoCLR’s libraries and runtime.

New to the language? Follow [Raven in 60 seconds](https://marinasundstrom.github.io/raven/raven-in-60-seconds.html)
or try the [Raven Playground](https://marinasundstrom.github.io/raven/playground/)
to learn the syntax. The Playground runs Raven on .NET. To try the neoCLR
APIs below, use the [neoCLR bundle](../try/).

<a id="shipping-project"></a>

<a id="create-a-project-with-raven.toml"></a>

## Write and run a Raven program

Create a directory called `Shipping` and save this program as `Main.rvn`.
It creates an HTTP result and prints its status code without starting a server.

```raven
{{SHIPPING_PROGRAM}}
```

Save `raven.toml` alongside `Main.rvn`. The manifest pins the version of
`Neo.Web` used by the program. Quotes keep the dotted module name together
as one TOML key.

```toml
{{SHIPPING_MANIFEST}}
```

With the SDK's `bin` directory on your path, run the program from `Shipping`.

```sh
neo run
```

The program prints `201`. Change `201` to `202` in `Main.rvn` and run again.
Use `neo build` to produce `bin/neoclr/Shipping.dll` without launching it.

Both commands look for `raven.toml` in the current directory. With no manifest,
they select a single `.rvnproj`. Use `neo run --project Shipping.rvnproj` to
choose the XML project explicitly when both exist. An invalid manifest reports
an error at its own path.

See the [raven.toml project format](toml-projects.md) for field meanings and project selection. Next, [reference a local library](project-references.md) or
[serve an HTTP request with Neo Web](../features/neo-web/). For the published
Preview 26 SDK, follow [Run Echo](../try/#run).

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

`func` declares a function and `let` gives a value a name. Follow the
[example program](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/raven-target/samples/library-propagation.rvn)
with its two inputs.

- `Normalize(-42)` gets `42` from `Math.Abs`, prints `Continued` and returns `Ok(42)`.
- The absolute value of `-2147483648` is too large for `int`. The `?` returns
  the failure to the caller before `WriteLine` runs.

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

`Some(let found)` gives the enclosed integer a name. `None` prints
`Absent`. The second function handles a different question. If the
operation fails, `Failure(let error)` preserves the reason for the caller.

[Choose between Optional and Result](../features/outcomes/)

<a id="callbacks"></a>

## Bindings, mutation and callbacks

A callback can update a counter after a status check. Here `CheckStatus`
returns `true` for `42`. Import `System.*` to use `OnTrue` and `OnFalse`.

```raven
{{CALLBACK_CHECK}}

{{CALLBACK_DECLARATIONS}}
```

```raven
{{CALLBACK_USE}}
```

`let` keeps `calls` bound to the same object. Its two `var` fields can
change. The successful check increments `Matches` to one and leaves
`Misses` at zero. In the next check, `CheckStatus(0)` runs the other
callback. Both counters now hold one.
[Complete example](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/boolean-callbacks/Main.rvn) ·
[Function types](../features/functions/)

## Operators and checked arithmetic

Use `checked` when integer overflow should stop the computation and `unchecked`
when it should wrap. The innermost context applies. On neoCLR, checked overflow
is a terminal fault. If the caller should recover, choose an operation that
returns a typed failure. For example, `Int32.Divide` lets you handle
division errors. [Numeric operations](../docs/text-numbers.html)

<a id="record-values-in-development"></a>

## Record values

Positional records compare their components by value and derive their hash
from those same components. When comparing record classes through a base type,
the actual record type also matters. In the [measurement example](#data-oriented-programming-with-records),
`with` preserves the derived type while changing the station on the copy.

Generated display includes component names and values. The supported equality
and display operations depend on the component types.
[Equality and identity](../features/types/#record-equality)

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
a typed result as in the [Neo Web greeting app](../features/neo-web/#build-a-greeting-app).
[Returning a failure from Main](../features/error-handling/#return-an-outcome-from-main)

[Tasks and await →](../features/tasks/#await)

<a id="native-target"></a>

## Native libraries and tools

Reference a compiled library in the project file to use its declarations.
In VS Code, the same references supply completion and let you navigate
to read-only declarations. Hover over a member to see its documentation
when the library provides it.

With a development SDK newer than Preview 26, install its matching editor once
with `code --install-extension editor/raven-vscode.vsix --force` from the SDK
root (`bundle` on macOS). With the SDK’s `bin` on PATH, open a project with
`code .`. The language server finds the framework used by the project.

To inspect a library without running it, use `neoclr disassemble`.
The listing helps you read the instructions. For an example that you can
assemble yourself, see [Read a neoIL program](../features/neoil/).

## Generics and numeric capabilities

If your function adds two values of the same type, require
`AdditionOperators`. The interface uses `Self` for both operands and the
result. A type can support addition even when its values have no natural
ordering. Use `Number` when you also need subtraction, multiplication and
division.

A generic class can inherit methods and override them. Generic virtual
methods are currently unsupported. [Generic constraints](../features/generics/) ·
[Interface examples](../features/interfaces/#self)

## Fields and initialization

You can initialize a static readonly field where you declare it or in a
static constructor. Inspecting the constructor through reflection does
not run it. Reading the field can trigger initialization.
[Inspect fields and initializers](../features/introspection/#field-and-initializer-facts)

<a id="generic-record-equality-development"></a>

### Generic record equality

A generic positional record compares each component according to its declared
type. For example, two key/value pairs compare both their keys and their
values. [Key/value pair reference](/docs/key-value-pair.html)
