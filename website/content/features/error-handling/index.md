# Error handling

A configuration file contains a port number. A caller that wants to supply a
default for a missing file still needs to know when a file exists but contains
an invalid number. The configuration loader keeps those failures distinct.

> **Preview availability** — The examples use the development compiler and libraries.

<a id="describe-outcomes-with-unions"></a>

## Propagate when the caller should decide

```raven
{{ADHOC_ERROR_UNION_SAMPLE}}
```

`ReadAllTextSync` reads up to 4,096 bytes. If it fails, the first `?` returns
the original `FileReadError` and parsing never starts. Otherwise `ParseConfig`
calls `Int32.Parse`. The second `?` preserves a `NumberParseError` or yields
the configuration. On success the loader returns `Ok(config)`.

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

Expose the failures the operation can actually report. A record works for a
single failure with data. A named union gives distinct alternatives names in
the API’s domain. Here the two existing error types already say what happened,
so `FileReadError | NumberParseError` preserves both without a wrapper.

When a domain needs additional context, translate at that boundary and keep
the underlying cause available. Callers can then decide how to recover without
parsing a message. [Result, Optional and propagation](/features/outcomes/)

## Return an outcome from Main

| Main return type | Successful process exit |
| --- | --- |
| `()` or `Task<()>` | `0` after completion. |
| `int` or `Task<int>` | The returned integer. |
| `Result<(), E>` or `Task<Result<(), E>>` | `Ok(())` becomes `0`. |
| `Result<int, E>` or `Task<Result<int, E>>` | `Ok(code)` supplies the exit code. |

When `Main` returns `Failure(error)`, the process writes one diagnostic to **standard error** and exits with code `1`. For a `System.Error`, it calls `FormatError()`. The first line is the outer message. Each cause gets a `Caused by:` line, followed by one stored stack trace if available. For other values it calls `ToString()`. A null failure writes an empty line.

[Entry-point fixtures and exit-code contract](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-result-entrypoints.md)

## Optional diagnostic conventions

Implement `System.Error` when callers need a shared view of a message, cause
and optional trace. Typed recovery can keep its more specific error type.
`WithContext` adds an operation message to a failure while preserving its cause:

```raven
{{ERROR_CONTEXT_PROPAGATION_SAMPLE}}
```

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
