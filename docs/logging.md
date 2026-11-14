# Neo.Logging foundation (development)

Neo.Logging is an optional assembly in
`extensions/Neo.Logging/src/Neo.Logging`, with Raven tests in the component's
`test/Neo.Logging.Tests` project. Its implementation references System.Runtime, Neo.Logging.Abstractions and
Neo.DependencyInjection.Abstractions. Provider-neutral contracts, typed/null adapters
and literal helpers live in the sibling Neo.Logging.Abstractions project, referencing
only System.Runtime. Configuration filtering is supplied by the optional Neo.Logging.Configuration
adapter; generic options binding remains future work.

## Baseline and decisions

The baseline is Microsoft.Extensions.Logging in .NET 10:
[ILogger](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging.Abstractions/src/ILogger.cs),
[LoggerFactory](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging/src/LoggerFactory.cs),
[Logger](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging/src/Logger.cs), and
[EventId](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging.Abstractions/src/EventId.cs).
The public boundary preserves generic `Log<TState>` and `BeginScope<TState>`.
The author explicitly chose compiler/runtime support over an object-state
provider workaround. Native dispatch therefore retains the method type arguments;
providers receive state and a formatter separately. Filtering precedes formatting.

A string-only contract would be smaller but lose structured state and force eager
formatting. An object-state contract would add boxing and erase the provider's
compile-time state type. Explicit generic state also leaves room for message
parsing and generated logging without committing to a parser now. Serilog's
[structured events](https://github.com/serilog/serilog/wiki/Writing-Log-Events) and
SLF4J's [lazy/key-value logging](https://slf4j.org/manual.html) support retaining
state separately from rendering; neither API is substituted for the .NET baseline.

Raven interfaces omit the I prefix: Logger, `Logger<T>`, LoggerProvider and
LoggerFactory. DefaultLoggerFactory is the concrete factory. It caches ordinal
category names, defaults to Information, and starts without providers. Adding a
provider updates existing loggers. Each registration is owned and disposed once
by the factory; duplicate registrations are intentionally not deduplicated.
NullLogger and `NullLogger<T>` are reusable, disabled singletons.

ConsoleLoggerProvider is an explicitly added, synchronous provider. It renders
UTF-8 text to Console.WriteLine or a supplied `(string) -> unit` sink. The sink
remains caller-owned. Optional `System.Error` diagnostics use FormatError, with
no implicit stack capture. EventId equality and hashing use only its numeric Id;
Name is descriptive. No global service or ambient logger is installed.

## Current gaps relative to .NET

- Factory and provider mutation require serialized owner-thread access. .NET's
  thread-safe factory and ambient async scope storage are not yet implemented.
- BeginScope forwards typed state and aggregates provider handles. The console
  provider has a no-op scope. There is no built-in ambient scope provider.
- Literal helpers do not parse message templates or provide generated logging.
  Structured callers use `Log<TState>` directly.
- Errors are neoCLR diagnostic Error values instead of CLR Exception values.
  Terminal provider faults follow the runtime's fail-fast behavior; the .NET
  factory's catch-and-aggregate provider exception behavior is not implemented.
- Typed categories use TypeInfo.DisplayName. Generic/nested names may differ from
  the .NET category formatting convention; stable public categories can be passed
  directly to CreateLogger(string).
- Disposing the default factory disables previously created aggregate loggers.
  Creating loggers or adding providers afterward faults. No provider disposal
  exceptions are recovered.
- Typed `Logger<T>` covariance, implicit EventId integer conversion and the CLR
  nullable-analysis notnull scope constraint remain API gaps.
- No configuration binding, per-category rules, filters by provider, reload,
  background queues or external providers are included in this foundation.

These are development gaps, not permanent replacements for the .NET contract.
See the [API guide](../api-docs/logging.md) for registration and ownership details.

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

### .NET comparison and scope

Rule selection follows .NET 10's [LoggerRuleSelector](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging/src/LoggerRuleSelector.cs)
and [configuration rules](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging.Configuration/src/LoggerFilterConfigureOptions.cs).
The bounded parser accepts defined severity values, rather than arbitrary numeric
enum values. Recurring owner-thread subscriptions provide automatic logging updates without
introducing the full .NET options-monitor/change-token system. Keeping the adapter separate avoids forcing configuration dependencies
on ordinary logging users. The explicit synchronous provider blocks the caller; the default provider uses
bounded native work and owner completion. Its nonblocking DropWrite admission
differs from .NET Console's default Wait policy because Logger.Log cannot await
capacity. Drop accounting and explicit awaited shutdown are the usability costs.
Rolling policy remains deferred. See [.NET providers](https://learn.microsoft.com/en-us/dotnet/core/extensions/logging/providers)
and [focused qualification](validation/logging-configuration-20261113/README.md).

### Automatic reload and next design topic

The author explicitly replaced the initial snapshot/reapply limitation with
automatic updates. [.NET ConfigurationRoot](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Configuration/src/ConfigurationRoot.cs)
raises change notifications after explicit reload and forwards provider changes.
The minimal neoCLR recurring callback contract preserves that behavior on the
owner thread; no general options binding or background synchronization is added.
The standalone FileLoggingIntro sample complements the web consumer.

The [async file logging design](design/asynchronous-file-logging.md) records the
.NET comparisons, earlier proposal and implemented append/provider slices. `Flush`
is a completion barrier, not a durability request, matching the distinction between
.NET [FlushAsync](https://learn.microsoft.com/en-us/dotnet/api/system.io.filestream.flushasync?view=net-10.0)
and [Flush(true)](https://learn.microsoft.com/en-us/dotnet/api/system.io.filestream.flush?view=net-10.0).
See [append qualification](validation/async-file-append-20261114/README.md) and
[queued-logger qualification](validation/async-file-logging-20261114/README.md).
