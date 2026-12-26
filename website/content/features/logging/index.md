# Logging: typed state and explicit providers

Development (2026-10-28): `Neo.Logging` is an optional application-service
assembly built around the Microsoft.Extensions.Logging abstractions.

A Logger receives an event level, event identity, typed state, an optional Error
and a formatter. DefaultLoggerFactory filters before formatting and sends events
to the enabled providers. `Logger<T>` selects a category from the declared type;
string categories are available when a stable external name matters.

The default factory starts with an Information threshold and no providers.
AddConsole installs a synchronous UTF-8 console provider. Null loggers provide
reusable disabled implementations. AddLogging registers the factory and typed
loggers with Neo.DependencyInjection while preserving explicit overrides.

Providers can receive typed scope state and return disposable scope handles.
Ambient async scopes, message-template parsing, generated logging, options
binding and concurrent factory mutation remain future work. This foundation
requires serialized access and follows the runtime's terminal-fault behavior.

See the [logging API guide](/docs/logging.html) for signatures, ownership,
filtering, disposal and current differences from .NET.

Provider-neutral contracts and helpers live in `Neo.Logging.Abstractions`; the
default factory, console provider and DI registration live in `Neo.Logging`.
Logging and localization integration depend on `Neo.DependencyInjection.Abstractions`.
See the [integrated application sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md).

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

## Configuration and file logging

Development (2026-11-13): Neo.Logging.Configuration applies Logging:LogLevel and
provider-specific rules from any Neo.Configuration source. Console/File aliases,
category prefixes and one wildcard follow .NET's rule precedence. Registration is
explicit; successful configuration reloads automatically refresh cached loggers.
Development (2026-11-14): AddFile queues bounded UTF-8 output and appends through
asynchronous file I/O. Each entry captures its destination on admission. Await
factory.Stop() before disposal to drain accepted entries and inspect the Result;
Dispose itself does not wait. DroppedEntries reports capacity loss separately.
AddFileSync preserves explicit blocking output. No rolling, batching or durability
guarantee is provided. See the
[API contract](/docs/logging.html#configuration-and-file-output-development-2026-11-13)
and the [standalone file sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/FileLoggingIntro),
as well as the [tested web sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web).

## Captured event fields

In development after Preview 20, a Raven interpolation passed to
`LogStructured` carries the original field values into the sink. For
`"Status [${status,4:D2}]"`, the sink can record the integer status or
ask the text formatter for aligned, zero-padded output. Direct structured log calls skip all holes at disabled levels and evaluate enabled holes once in source order. The sink controls when to render it.
[Structured logging sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/structured-logging)
