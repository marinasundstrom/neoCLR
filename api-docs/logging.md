---
title: Logging
---
# Logging (development)

`Neo.Logging.Abstractions.dll` supplies provider-neutral contracts and helpers.
`Neo.Logging.dll` supplies the synchronous default implementation and DI integration. Import `Neo.Logging.*`; the abstraction assembly references only System.Runtime. The implementation also
references Neo.DependencyInjection.Abstractions. It preserves the generic state boundary of
Microsoft.Extensions.Logging, following Raven's convention of interfaces without
an I prefix.

| Type | Contract |
| --- | --- |
| `LogLevel` | Trace=0, Debug=1, Information=2, Warning=3, Error=4, Critical=5, None=6. None never enables logging. |
| `EventId` | Value with Id and optional Name. Constructors accept id or id/name. Equality and hashing use only Id; ToString uses Name when non-null, otherwise the numeric Id. |
| `Logger` | `Log<TState>(level, eventId, state, error, formatter)`, `IsEnabled(level)`, `BeginScope<TState>(state)`. |
| `Logger<T>` | Logger with a declared category type. |
| `LoggerProvider` | CreateLogger(categoryName) and Dispose. |
| `LoggerFactory` | CreateLogger(categoryName), AddProvider(provider), Dispose. |
| `DefaultLoggerFactory` | Empty provider set and Information threshold by default; overload accepts a minimum LogLevel, including None. Invalid thresholds fault. |
| `DefaultLogger<T>` | Adapter constructed with a LoggerFactory; uses typeof(T).DisplayName as its category. |
| `ConsoleLoggerProvider` | Default Console.WriteLine sink, or supplied `(string) -> unit` sink. Synchronous output; disposing disables its loggers and leaves the sink open. |
| `NullLogger`, `NullLogger<T>` | Instance singleton; always disabled, never evaluates formatters, returns a reusable no-op scope. |
| `NullLoggerFactory` | Instance singleton; returns NullLogger, ignores providers without taking ownership, and permits no-op disposal. |

`Log<TState>` takes `(TState, Error?) -> string` as its formatter and an optional
System.Error. The default factory filters before invoking providers; enabled
providers decide when to render state. Each enabled console write produces
`level: category[id] message`, followed by an optional formatted diagnostic on a
new line. No stack trace is captured implicitly. Category and message retain
UTF-8 text. Event names do not change numeric console event identifiers.

The factory caches category loggers using ordinal, case-sensitive names. Added
providers immediately participate in existing categories. Every AddProvider
registration transfers disposal ownership; registering twice produces two
outputs and two disposal calls. Factory disposal is idempotent and disables
existing aggregate loggers. CreateLogger and AddProvider after disposal fault.

BeginScope forwards state to every provider, including providers currently
disabled for a severity. Null handles mean unsupported scopes. The aggregate
handle disposes every returned handle once, in registration order. The default
console provider does not render scopes. There is no ambient async scope flow.

In development, `Logger.LogStructured(level: LogLevel, eventId: EventId, message: System.Text.InterpolatedText)` passes the capture as the ordinary generic logger state, with no error. Text sinks can invoke the supplied invariant formatter. Structured sinks can inspect the parts directly. With the matching development compiler, a direct call checks `IsEnabled(level)` before evaluating any interpolation holes. Receiver, level and event identity evaluate once. Existing binaries need recompilation to acquire the guard. [Capture contract](text-numbers.md#captured-interpolation-development)

`LoggerExtensions` provides literal Log overloads and LogTrace, LogDebug,
LogInformation, LogWarning, LogError and LogCritical. Braces are literal text;
message-template parsing is not implemented. LoggerFactoryExtensions adds
`CreateLogger<T>()`; ConsoleLoggingExtensions adds `AddConsole()`.


## Try it

Create a factory, add the console provider, then write through a category logger. The factory owns its providers; `use` disposes them.

```raven
module Examples.Extensions.Introductions.Logging

import Neo.Logging.*

func Main() -> int {
    use factory = DefaultLoggerFactory()
    factory.AddConsole()
    let logger = factory.CreateLogger("Introduction")
    logger.LogInformation("Hello from logging")
    return 0
}
```

[Complete sample project](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/LoggingIntro) · [Build and run instructions](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#introductory-examples)

## Dependency injection

`ServiceCollection.AddLogging()` registers a container-owned singleton
DefaultLoggerFactory and singleton open-generic `Logger<> -> DefaultLogger<>`.
`AddLogging(factory)` registers a caller-owned factory instead. Both return
`Result<unit, InvalidServiceRegistrationError>`, preserve existing registrations, and can be repeated.
Resolve LoggerFactory to add providers during startup. Explicit typed logger
registrations take precedence over the open-generic fallback.

Native reflection activation needs constructor retention for consumers,
`Neo.Logging.DefaultLoggerFactory`, and ``Neo.Logging.DefaultLogger`1``.
The project builder accepts these exact names via --reflection-constructor-type.

The foundation requires serialized access. Concurrent
mutation, ambient scopes, generated logging, provider exception aggregation and
message templates remain gaps. Typed generic category spelling can differ from
.NET; pass an explicit string category for a stable external name. See the
[design and comparison](https://github.com/marinasundstrom/neoCLR/blob/main/docs/logging.md)
and [feature overview](/features/logging/).

The initial typed logger contract is invariant; .NET typed-category covariance
and EventId implicit integer conversion are not yet provided. Scope generic
parameters do not encode the CLR nullable-analysis `notnull` constraint.

Contracts, levels/EventId, `DefaultLogger<T>`, literal helpers and null implementations
live in Neo.Logging.Abstractions; the default factory, console provider and DI
registration remain in Neo.Logging. Namespaces stay unchanged; rebuild consumers
after the assembly split. See the [integrated sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md).

## Configuration and file output (development, 2026-11-13)

`Neo.Logging.Configuration.dll` is an optional adapter referencing the logging
implementation and configuration abstractions. Import `Neo.Logging.*`.
`DefaultLoggerFactory.AddConfiguration(configuration: Configuration)` returns the
factory, applies the supplied `Logging` section and subscribes to reloads. Any configuration provider
can supply it. `MinimumLevel: LogLevel` exposes the constructor fallback;
`SetFilter(filter: (string, string, LogLevel) -> bool)` (or the overload with
`lifetime: Disposable?`) replaces the filter for
existing and future categories. Callback arguments are provider type name,
category and level. The factory owns the optional lifetime and disposes it on
filter replacement or factory disposal. Invalid severities and disposed factories remain disabled.

`Logging:LogLevel:Default` sets the global threshold; other children select
case-insensitive category prefixes. `Logging:Console:LogLevel` and
`Logging:File:LogLevel` set provider-specific rules; a provider's full runtime type
name also works. Provider-specific matches take precedence over global matches,
then the longest category wins, with the last rule winning equal specificity.
One `*` can match between a prefix and suffix. Levels are Trace, Debug,
Information, Warning, Error, Critical or None (case-insensitive), or integers 0–6.
Invalid levels and multiple wildcards fault before replacing the filter.
Filtering occurs before formatting. Custom alias attributes are not supported.
ConfigurationRoot.Reload and successful watched JSON reloads automatically refresh
existing and future loggers. Repeated AddConfiguration replaces and detaches the
previous subscription; SetFilter and factory disposal detach it too. Set alone
does not refresh level rules. Invalid logging settings still fault, preserving
the previously built filter until a valid replacement is ready. There is no
general options binder or Microsoft.Extensions.Primitives change-token API.

`FileLoggerProvider` now queues entries and implements the optional
`LoggingLifecycle` contract. `AddFile(path)` and `AddFile(configuration)` return the
owned provider handle; its `DroppedEntries` and `PendingEntries` expose queue state.
The breaking synchronous alternative is `SyncFileLoggerProvider` / `AddFileSync`.
Both preserve existing file bytes and use the Console line format with UTF-8 and
Environment.NewLine, without adding a BOM.

`Path` is resolved at construction, property access and entry acceptance. A queued
entry retains its formatted text and destination even if settings or caller state
change before writing. Configuration remains caller-owned. The adapter reads Path
from the supplied section (normally Logging:File); explicit registration is required.
Empty/NUL paths fault, relative paths use host resolution, and parents must exist.

The default queue retains at most 256 entries and 1 MiB of UTF-8 text, including the
entry in flight, with a 64 KiB per-entry limit. Constructors accept
`maxQueuedEntries`, `maxQueuedBytes`, `maxEntryBytes`; the configuration overload
reads optional `MaxQueuedEntries`, `MaxQueuedBytes`, `MaxEntryBytes` once at startup.
All must be positive; the entry limit must fit the byte budget and be at most 65536.
Queue bounds stay fixed while Path and logging thresholds follow reload. Entries
that do not fit are dropped before native admission and increment DroppedEntries
(saturating at Int64.MaxValue). Inspect that counter when delivery loss matters.

`Flush() -> Task<Result<Void, LogWriteError>>` captures an accepted-entry watermark.
It waits for those appends to close their handles; later entries do not extend it.
`Stop()` seals acceptance before returning its drain task. Repeated calls are safe.
A file failure, including native Busy, is sticky: later entries are disabled and
all affected barriers return `LogWriteError.File(path, error)`. Uncertain writes
are never retried. A full/oversized entry was never accepted, so barriers do not
claim to deliver it; its loss is reported through DroppedEntries instead.

`DefaultLoggerFactory` also implements LoggingLifecycle. It captures all barriers
(or seals all providers) before awaiting any, and waits for every participating
provider even when one fails. The first failure in registration order is returned.
Providers without this optional capability have no asynchronous completion promise.
Factory Stop disables its cached loggers; use the lifecycle before synchronous
factory/provider disposal.

Dispose never waits or pumps the owner queue. It discards queued entries; an already
started append is allowed to finish with native-owned inputs, then abandoned
barriers report Disposed. Always await Stop, handle its Result, then Dispose.
Synchronous file logging instead performs each append inline and faults on I/O
failure. Neither provider promises rolling, retention, fsync, multiwriter record
atomicity or scope rendering. The initial async implementation appends one record
per native operation; batching/persistent streams remain future optimizations.

The standalone FileLoggingIntro and Neo.Web samples explicitly await file delivery
before exit. A generic local file sink is a neoCLR extension; .NET's Azure App
Services file provider is a distinct service.
