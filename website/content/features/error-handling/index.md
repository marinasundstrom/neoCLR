# Error handling

A Raven function can return `Result<T, E>` and let its caller decide how to
recover. The error value can be a record carrying a field name, a class carrying
a cause, or a union with several distinct cases. The expression `operation()?`
yields the success value or returns the failure from the enclosing function.

> **Preview availability** — The examples use the development compiler and libraries.

<a id="describe-outcomes-with-unions"></a>
<a id="propagate-when-the-caller-should-decide"></a>

## Propagate a known error type

`ParseConfig` has one fallible step. Its caller receives the same
`NumberParseError` that `Int32.Parse` produced and can distinguish an invalid
number from overflow.

```raven
{{KNOWN_ERROR_PROPAGATION_SAMPLE}}
```

## Propagate several types with an ad hoc union

A file loader can fail to read a file or to parse its contents. Its signature
lists those alternatives. Each `?` propagates the original value.

```raven
{{ADHOC_ERROR_UNION_SAMPLE}}
```

## Handle an outcome where you can act on it

| File in the sample | What the calling application observes |
| --- | --- |
| `valid.cfg` containing `4242` | `Ok(config)` with `config.Port == 4242`. |
| Missing `missing.cfg` | `Failure` carrying `FileReadError.NotFound`. |
| `invalid.cfg` containing nonnumeric text | `Failure` carrying `NumberParseError.InvalidFormat`. |

The sample caller matches `Failure(let error)`, checks which error type it
received and inspects its case. An application can supply a default for
`NotFound` while reporting `InvalidFormat` to the person editing the file.
[Loader and calling application](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/adhoc-error-unions)

## Choose the outward error contract

XML construction illustrates why even related errors can deserve distinct
types. In the contacts sample, creating a phone attribute can report
`XmlValidationError`. Creating the enclosing element can also report
`XmlUnsupportedContentError`, which identifies the unsupported item by its
zero-based index. Both classes implement the sealed interface
`XmlConstructionError`, which extends `System.Error`.

```raven
{{XML_CONTACT_PHONE_EXPRESSION}}
```

The enclosing function returns
`Result<XmlElement, XmlConstructionError>`.
A caller can match the validation error and read its `Message`, or match the
unsupported-content error and use its `Index`. To add the operation name, call
`WithContext("Building contacts")` on the result. JSON construction uses a
structural union. The phone builder returns `JsonDuplicatePropertyError` with the
property name. Building the contacts array adds `JsonUnsupportedArrayItemError`
with the item index. [XML contacts](/docs/xml.html) · [JSON contacts](/docs/json.html)

## Propagate through a common interface

A web startup routine can report any endpoint configuration failure the same
way. In this example, `MapGet` can reject a route and `WithName` can reject
a duplicate name. Both failures implement `WebApplicationError`. The caller
receives the original error through that interface and can read its message
or match a concrete type when it needs details.

```raven
{{WEB_ERROR_BOUNDARY_SAMPLE}}
```

| Error interface | When to use it |
| --- | --- |
| `System.Error` | Report a message, walk the cause chain or inspect an optional captured stack trace. A type can implement this interface directly or through a domain interface. |
| `Neo.Web.WebApplicationError` | Propagate failures from configuring a web application. |
| `Neo.Web.EndpointTagError` and `Neo.Web.RouteGroupRegistrationError` | Keep a narrower, sealed family for setting tags or registering route groups. Both extend `WebApplicationError`. |
| `System.Data.Xml.XmlConstructionError` | Handle both element-content construction failures or attach document context before propagating them. |
| `System.Data.Sql.SqlMappingError` | Report the message from a row, parameter or object mapping failure. This independent interface exposes `Message` only. |

Use an interface when the caller can work with its shared members. Use a
concrete error or a structural union when the caller needs to handle each
possibility. `Result` and `?` work with either choice.
[Endpoint registration](/features/neo-web/) · [Result and propagation](/features/outcomes/)

### When a family is closed

`WithTags` returns the sealed interface `EndpointTagError`. Its two concrete
failures suggest different actions. A `BlankEndpointTagError` carries the
index of the tag to correct. An `EndpointRegistrationClosedError` means the
application has already closed registration. The latter class also implements
`RouteGroupRegistrationError`, so both operations can return the same failure
object without wrapping it in separate union cases.

Choose a sealed interface when the library owns the alternatives and a concrete
error belongs to more than one such family. An open interface suits a boundary
where new implementations can supply their own failures. For a helper that
simply combines existing types, a structural union gives the caller a closed
set without changing either type. [Interfaces](/features/interfaces/)

## Return an outcome from Main

| Main return type | Successful process exit |
| --- | --- |
| `()` or `Task<()>` | `0` after completion. |
| `int` or `Task<int>` | The returned integer. |
| `Result<(), E>` or `Task<Result<(), E>>` | `Ok(())` becomes `0`. |
| `Result<int, E>` or `Task<Result<int, E>>` | `Ok(code)` supplies the exit code. |

When `Main` returns `Failure(error)`, the process writes one diagnostic to **standard error** and exits with code `1`. For a `System.Error`, it calls `FormatError()`. The first line is the outer message. Each cause gets a `Caused by:` line, followed by one stored stack trace if available. For other values it calls `ToString()`. A null failure writes an empty line.

[Entry-point fixtures and exit-code contract](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-result-entrypoints.md)

<a id="optional-diagnostic-conventions"></a>

## Enrich a failure with context

Implement `System.Error` when callers need a shared view of a message, cause
and optional trace. Typed recovery can keep its more specific error type.
`WithContext` adds an operation message to a failure while preserving its cause:

```raven
{{ERROR_CONTEXT_PROPAGATION_SAMPLE}}
```

Here the outer message is `Reading settings` and the typed `Cause` is still
`FileReadError.AccessDenied`. Calling `FormatError()` prints both:

```text
Reading settings
Caused by: AccessDenied
```

Call `WithContext` on an error directly, or on a `Result` whose error implements
`System.Error`. The result extension passes success through unchanged. Its
message-factory overload evaluates the message only on failure.

## Capture stacks deliberately

Capture is **off by default**. Pass `captureStackTrace: true` to WithContext or the
ContextError constructor for one boundary. An application can instead enable
`ErrorDiagnostics.ConfigureStackTraceCapture(true)` at startup, optionally through
a method marked `[Conditional("DEBUG")]`. Debug builds do not silently opt every
error in. Explicit per-call settings override the startup policy.

Capture records where context was attached and reuses existing snapshots. It cannot
recover an earlier failure's stack. Current traces contain guest method names and IL
offsets; source file/line lookup from debug symbols is deferred. Reading or formatting
a stored trace never captures another stack.

[Error and context API, including conditional startup](../../docs/error-context.html) ·
[StackTrace API](../../docs/stack-trace.html) ·
[Outcome operators and propagation](../outcomes/)

<a id="non-returning-functions-development"></a>

### Non-returning functions

A Raven function declared `-> !` can terminate its caller through `Panic`.
A returning function can instead use `Result<T, !>` to express that its error
payload is impossible. Both signatures carry `System.Never` on neoCLR.
