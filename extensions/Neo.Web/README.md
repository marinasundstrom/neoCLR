# Neo.Web

Neo.Web is an experimental web framework built on top of
`System.Web.Http.HttpServer`. It composes DI, configuration and logging, accepts
context and generic minimal API handlers, and supports function middleware plus
`UseMiddleware<T: Middleware>()`. Generic handlers currently bind context, named
string/int route values and scoped services through a registration-owned descriptor.
FromRoute and FromServices override inference during registration.
API names and assembly boundaries remain provisional.

Register `builder.Services.AddOpenApi()` before Build and call `app.MapOpenApi()`
to expose the [OpenAPI document](../../api-docs/neo-web.md#openapi-development)
at `/openapi/v1.json`. [WebDemo](../../samples/web/README.md#export-openapi)
also shows offline export.

Start with the [reference app](../../samples/web/README.md), which will evolve with
Neo.Web. Its application code imports `Neo.Web.*`; it does not need to import the
transport namespace. `Neo.Web.HttpContext` exposes request services, decoded route
values and buffered response methods. When lower-level code also imports `System.Web.Http.*`, add
`import Neo.Web.HttpContext` to select the framework context.

See the [API contract](../../api-docs/neo-web.md),
[design proposal](../../docs/design/neo-web.md) and
[validation record](../../docs/validation/neo-web-middleware-20261031/README.md).

## Build

Use a matching development compiler/runtime and source-built dependencies. The
combined hosting graph requires the source code generator with grouped type-shape
reflection; build it with `cargo build --release -p neoclr-codegen --bin neoclr-codegen`.

```sh
dotnet /path/to/rvnc.dll neoclr --project extensions/Neo.Web/src/Neo.Web/Neo.Web.rvnproj
```

`build-native-class-library.py --with-web` includes Neo.Web as an optional final
library in a development bundle. It is not added to published Preview 19 packages.
The focused validator builds it against a verified bundle and stages the extension,
framework tests and reference sample:

```sh
python3 scripts/validate-neo-web.py --bundle /path/to/bundle \
  --codegen target/release/neoclr-codegen \
  --output target/neo-web-check
```

Use `--mode native`, `--mode interpreter` or `--mode jit` to select execution modes.
Default is native; native executable compilation is shared across modes. The
framework consumer owns behavior assertions; the Python harness drives builds and
an independent HTTP peer against the reference app.

The framework and reference app are qualified in interpreter, JIT and native modes
with the matching development toolchain. The validation record identifies exact
builds and limitations. Native/JIT constructor activation uses the explicit retention
policies included with the tests and sample. Generic handler planning also requires
custom-attribute metadata retention for the handler type/module in native/JIT builds;
the sample policy includes its referenced logic module.

## Default application settings (development, 2026-11-13)

`WebApplication.CreateBuilder(environmentName: string? = null)` and
`WebApplicationBuilder(environmentName: string? = null)` expose the selected
`EnvironmentName: string`. An explicit argument wins; otherwise
DOTNET_ENVIRONMENT precedes ASPNETCORE_ENVIRONMENT, with Production as the
fallback (also for an empty selected name). Names containing a slash, backslash
or NUL fault. The default provider order is optional `appsettings.json`, optional
`appsettings.{ENVIRONMENT}.json`, then unprefixed environment variables. Later
sources override earlier keys; caller-added sources follow these defaults.
Files are relative to the working directory and are not watched implicitly.
Malformed existing JSON still faults. `Logging__File__Path` addresses
`Logging:File:Path`; dots in category names remain literal.

Build applies the root's Logging section to its owned default logging factory.
Providers remain explicit (AddConsole/AddFile); caller-supplied factory overrides
keep their own configuration policy. This changes the previous empty-source
builder default. Command-line configuration, user secrets, content-root resolution,
and options binding are outside this foundation. Logging filters now update
automatically when the configuration reloads; the default files still do not
watch for edits unless reloadOnChange is explicitly enabled.
The [reference sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web)
loads both JSON layers, logs to console and file, and reads its Greeting through
injected configuration. Environment selection follows the WebApplication ordering
in the [.NET hosting guide](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/environments?view=aspnetcore-10.0).

## Server options (development, 2026-11-14)

The endpoint-based WebApplication model uses Neo.Options for its transport settings.
`Server:Address`, `Server:Port` and `Server:Backlog` bind from configuration, followed
by ordered `builder.Services.ConfigureWebServer(options => { ... })` callbacks.
Build validates and captures startup values; reload does not rebind the listener.
The old mutable builder.Server property is removed. Neo.Options, its abstractions
and Configuration adapter are now dependencies; no separate WebHost/Startup layer
or general host abstraction is introduced. See the [API contract](../../api-docs/neo-web.md#webserveroptions).

## Selectable server providers (development)

WebApplication now resolves WebServer through DI. HttpWebServer is the default,
options-configured adapter around System.Web.Http.HttpServer. Register a replacement
WebServer before Build to use another transport or run the endpoint pipeline in
process. The provider receives a request/response callback; Neo.Web retains routing,
middleware and request scopes. See the [provider contract](../../api-docs/neo-web.md#server-providers-development-2026-11-14)
and [listener-free pipeline test](test/Neo.Web.Tests/ServerProviderTests.rvn).
No IIS or other production server implementation is included in this slice.
