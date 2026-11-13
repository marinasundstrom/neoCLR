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
factory and snapshots the supplied `Logging` section. Any configuration provider
can supply it. `MinimumLevel: LogLevel` exposes the constructor fallback;
`SetFilter(filter: (string, string, LogLevel) -> bool)` replaces the filter for
existing and future categories. Callback arguments are provider type name,
category and level. Invalid severities and disposed factories remain disabled.

`Logging:LogLevel:Default` sets the global threshold; other children select
case-insensitive category prefixes. `Logging:Console:LogLevel` and
`Logging:File:LogLevel` set provider-specific rules; a provider's full runtime type
name also works. Provider-specific matches take precedence over global matches,
then the longest category wins, with the last rule winning equal specificity.
One `*` can match between a prefix and suffix. Levels are Trace, Debug,
Information, Warning, Error, Critical or None (case-insensitive), or integers 0–6.
Invalid levels and multiple wildcards fault before replacing the filter.
Filtering occurs before formatting. Custom alias attributes are not supported.
Reapply AddConfiguration after ConfigurationRoot.Reload to refresh cached loggers;
there are no change-token subscriptions or automatic options binding.

`FileLoggerProvider(path: string)` implements LoggerProvider and exposes
`Path: string`. `LoggerFactory.AddFile(path: string)` registers one;
`LoggerFactory.AddFile(configuration: Configuration)` from the optional adapter
reads a required `Path` from the supplied section, normally `Logging:File`.
Providers must be explicitly registered; a settings section alone creates none.
Missing/empty paths and embedded NUL fault. Relative paths use the working
directory. Parent directories must already exist.

The file provider appends UTF-8 without a BOM, with the same line format as
Console and Environment.NewLine after each entry. It opens/closes on each
synchronous write and creates the file lazily. Existing contents are preserved.
I/O failures terminate the logging call; disposal disables existing loggers.
There is no rolling, retention, queue, fsync guarantee, multiwriter record
atomicity or scope rendering. Serialized use is required. A generic local file
provider is a neoCLR extension, not a built-in Microsoft.Extensions.Logging
provider; .NET's Azure App Services file provider is a distinct service.

The tested [Neo.Web sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web)
uses appsettings.json and appsettings.Development.json with console/file rules.

### .NET comparison and scope

Rule selection follows .NET 10's [LoggerRuleSelector](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging/src/LoggerRuleSelector.cs)
and [configuration rules](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging.Configuration/src/LoggerFilterConfigureOptions.cs).
The bounded parser accepts defined severity values, rather than arbitrary numeric
enum values. Snapshot/reapply replaces .NET's options-monitor updates for this
foundation. Keeping the adapter separate avoids forcing configuration dependencies
on ordinary logging users. A synchronous append provider reuses typed storage
failure handling, at the cost of blocking the caller; asynchronous buffering and
rolling policy are deferred. See [.NET providers](https://learn.microsoft.com/en-us/dotnet/core/extensions/logging/providers)
and [focused qualification](validation/logging-configuration-20261113/README.md).
