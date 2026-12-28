# Logging: typed state and explicit providers

> **Preview availability** — The structured interpolation example requires a matching development SDK.

A logger names the source of an event. A provider decides where to write it.
For example, a command can send its progress to the console and a web service
can keep a file of warnings. Register a provider to see output. The default
minimum level is Information.

<a id="try-it"></a>

## Write a message to the console

The logging introduction registers one provider and chooses `Introduction` as
its category:

```raven
{{LOGGING_INTRO_SAMPLE}}
```

It prints `info: Introduction[0] Hello from logging`. For an injected
`Logger<GreetingService>`, the category comes from the service type. Use a
string category when the name should stay the same if the type is renamed.
[Run the logging introduction](https://github.com/marinasundstrom/neoCLR/tree/main/samples/extensions/src/LoggingIntro)

## Configuration and file logging

The file logging sample registers the file provider and sends three events to
one logger. Here is what appears in the file on each run:

| Event in call order | Default threshold (Information) | Threshold set to Debug |
| --- | --- | --- |
| Information: Hello from file logging | Written | Written |
| Debug: Filtered at the default Information level | Skipped | Written |
| Warning after configuration reload | Written | Written |

Run the sample from `samples/extensions` so it can find `filelogging.json`.
Set `NEOCLR_Logging__LogLevel__Default=Debug` to include the middle entry.
The sample keeps its logger across the reload. To give destinations different
thresholds, set `Logging:Console:LogLevel` or `Logging:File:LogLevel` for the
registered provider. [File logging sample and commands](https://github.com/marinasundstrom/neoCLR/blob/main/samples/extensions/README.md#file-logging)

`AddFile` queues asynchronous appends. Before the application exits, await
`factory.Stop()` and check its result for write failures. Inspect
`DroppedEntries` separately for entries the bounded queue could not accept.
Disposing the factory releases its providers. [File output and shutdown contract](/docs/logging.html#configuration-and-file-output-development-2026-11-13)

## Captured event fields

Pass an interpolation directly to
[`LogStructured`](/docs/api/Neo/Logging/LoggerExtensions/method_LogStructured.html) to keep its fields available to the provider:

```raven
{{LOGGING_STRUCTURED_SAMPLE}}
```

For `status = 7`, the provider can read the integer `7` or render the message
as `Status [  07]`. A disabled level skips evaluation of the interpolation
holes. An enabled call evaluates them once, from left to right, even if the
provider renders the event later. [Structured logging sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/structured-logging)
