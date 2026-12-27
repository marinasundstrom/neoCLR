# Neo.Web experimental web framework

Neo.Web builds on `System.Web.Http.HttpServer`. Use `WebApplicationBuilder` to
configure services, then register middleware and routes on the built application.
WebDemo uses a matching development SDK. [Run the reference application](/cases/neo-web/)

## Follow a greeting request

With WebDemo running from its base settings, request a greeting:

```sh
curl -i http://127.0.0.1:8080/hello/Ada
```

1. **Enter the middleware.** `LogRequest` writes `Request GET /hello/Ada` and
   awaits `next(context)`. The maintenance middleware reads the configuration
   and passes the request on. The cache middleware also passes it on because
   WebDemo opts only `/cached` into output caching.
2. **Bind the endpoint arguments.** The `/hello` group maps `GET /{name}` to
   `Greeting`. Neo.Web binds the captured `name` to the handler’s `visitor`
   parameter and resolves `GreetingService` from the request scope.
3. **Return the greeting.** The service reads `Greeting = "Hello"` from the
   base settings. The handler returns a typed OK result. The request logger
   resumes after `next` and writes `Request pipeline completed`. The client
   receives HTTP 200 with the plain-text body `Hello, Ada!`.

Here is the endpoint that handles the request:

```raven
{{NEO_WEB_GREETING}}
```

Set `Maintenance=true` before starting WebDemo and the same request takes a
shorter path. Maintenance middleware responds with HTTP 503 and
`Service unavailable`. The outer logger still resumes; the cache and greeting
endpoint are never called.

## Static files

Development builds can serve assets with `app.UseStaticFiles("public")!`. A GET for `/images/logo.png` serves the bytes in `public/images/logo.png`. Missing files continue through the pipeline. [Supported file types and limits](/docs/neo-web.html#static-files-development)

## Request localization

Development after Preview 20 adds opt-in `UseRequestLocalization`. An endpoint can choose its message with `context.UILanguage` and format its values with `context.Culture`. Applications configure the supported values and defaults for each. The [elapsed-time sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization) loads English and French JSON catalogues at startup. The French template puts its duration first and uses the decimal separator selected for that request. [API reference](/docs/neo-web.html#request-localization-development-after-preview-20)

## Start with one request handler

Register `app.Run(handler)` and await `app.RunAsync()`. With no mapped routes,
the handler receives every valid request that reaches dispatch. It can read
`context.Request` and write `context.Response` directly. No endpoint table
entries or version policy are required.

Add routes when different requests need different handlers. `MapContext`
associates a method and path with a context callback. `MapGet` and `MapPost`
also bind function arguments and translate returned values into responses.
The same Run handler can still serve unmatched paths.

## Typed endpoint handlers

`MapGet` and `MapPost` accept ordinary Raven functions. Registering a function
establishes how its arguments will be supplied. On each request, route and query
values come from that request and scoped dependencies come from its provider.
An asynchronous handler can await work before returning its `HttpResult`; its
request scope stays alive. [Handler signatures and results](/docs/neo-web.html)

## Routing and lifetime

Routes support literal segments and named captures. Literal routes win over
capture routes. Ambiguous registrations fail. Invalid targets return 400.
Without a fallback, missing paths return 404. Unsupported methods return 405
with an Allow header. Named string/int/bool parameters bind from route
captures or query values. Registered services resolve from the request scope. Invalid integer text returns 400 before invocation.
`[FromRoute(Name: "name")]` selects a differently named capture; `[FromServices]`
explicitly selects a scoped dependency, overriding route-name inference. Binding
attributes and signatures are inspected once when the endpoint is registered.
Conflicting sources or missing capture names reject registration. Each request
still supplies fresh argument values and resolves its own services.

Await RunAsync for the application lifetime. Stop closes connections and waits,
through that task, for started handlers to settle. Dispose the application only
after the lifetime completes. Shutdown does not yet drain in-flight responses
gracefully. Buffered responses are independent of request services before scopes
are released; a streaming response needs an independently owned body source.

The [lower-level HTTP APIs](/features/web/) remain available independently.

Typed responses in `Neo.Web.Http` use `Ok<TValue>`, `Created<TValue>`, `BadRequest` and
`NotFound`. `Results<TResult1, …, TResult6>` supplies closed choices of two through
six `HttpResult` alternatives, with implicit conversions and direct exhaustive matching. Handlers
can return a concrete result, a result union, or its task form. `Result` exposes
the active outcome and `StatusCode` projects its status. Built-in payload writers
support UTF-8 strings and values supported by the bounded JSON serializer.
Handlers remain directly callable in tests with ordinary arguments.
WebDemo includes its own logic-test project; framework tests live under
`extensions/Neo.Web/test`.

Query parameters support required string/int/bool values and explicit `FromQuery(Name: ...)` aliases.
POST handlers infer request bodies for unregistered object parameters; `FromBody` selects a body explicitly. Body plans cache
constructors and writable properties at registration. Invalid input returns 400 and unsupported
media types return 415. Current JSON reader size/depth bounds apply; optional parameters,
array bodies and streaming remain gaps; JSON DTO output needs native reflection retention.


## Pipeline foundation

`Map(pattern, contextHandler)` handles all HTTP methods for a full route pattern.
`Run(contextHandler)` configures the terminal handler for otherwise unmatched
requests; `RunAsync` starts and joins the application lifetime. Both use the fixed
context-handler shape and per-request scope. Malformed targets and wrong-method
routes retain 400/405 handling. `Use` adds middleware around validation, routing and terminal handling. The first
registered middleware runs first and resumes last after awaiting next. It can also
short-circuit with a response. One request scope remains alive through the entire
pipeline, including middleware work after the endpoint returns. WebDemo installs its three middleware stages in this order:

```raven
{{NEO_WEB_MIDDLEWARE}}
```

### Typed middleware (development)

Register a middleware class in DI before building the application, then add it
to the pipeline with `UseMiddleware<T>()`. Its `InvokeAsync` method receives the
same context and continuation as a function passed to `Use`. Neo.Web resolves
the middleware when the request reaches that stage. WebDemo registers
`MaintenanceMiddleware` as scoped and retains its constructor for native activation.

## Response caching example

Development builds include [OutputCacheMiddleware](/docs/api/Neo/Web/OutputCacheMiddleware/).
Apps opt public paths in and invalidate a path when its source changes. The middleware applies HTTP
eligibility rules and owns response bytes. Applications can also use the generic
keyed cache independently of HTTP.

The [initial measurements](/benchmarks/neo-web/) show both saved handler executions
and cache overhead, with startup and warmed request times kept separate.

## Request cancellation

Development request cancellation binds `CancellationToken` to
`HttpContext.RequestAborted`. Peer closure/error and server shutdown cancel it;
successful response completion does not. Monitoring is lazy and nonconsuming,
although unread socket data delays disconnect detection. WebDemo's
`/wait-for-abort` endpoint demonstrates an awaited handler responding to client
closure; its logic test supplies an ordinary cancelled token without a server.

<a id="default-application-settings-development-2026-11-13"></a>

## Default application settings

`WebApplication.CreateBuilder(environmentName: string? = null)` and
`WebApplicationBuilder(environmentName: string? = null)` expose the selected
`EnvironmentName: string`. An explicit argument wins; otherwise
DOTNET_ENVIRONMENT precedes ASPNETCORE_ENVIRONMENT, with Production as the
fallback (also for an empty selected name). Names containing a slash, backslash
or NUL fault. The default provider order is optional `appsettings.toml`, optional
`appsettings.{ENVIRONMENT}.toml`, then unprefixed environment variables. Later
sources override earlier keys; caller-added sources follow these defaults.
Files are relative to the working directory and are not watched implicitly.
An existing settings file must contain valid TOML. `Logging__File__Path` addresses
`Logging:File:Path`; dots in category names remain literal.

Build applies the root's Logging section to its owned default logging factory.
Providers remain explicit (AddConsole/AddFile); caller-supplied factory overrides
keep their own configuration policy. Command-line configuration, user secrets, content-root resolution,
and options binding are outside this foundation. Logging filters now update
automatically when the configuration reloads; the default files still do not
watch for edits unless reloadOnChange is explicitly enabled.
The [reference sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web)
reads the TOML settings files, logs to console and file, and reads its Greeting through
injected configuration. Environment selection follows the WebApplication ordering
in the [.NET hosting guide](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/environments?view=aspnetcore-10.0).

## Server settings through options

Neo.Web reads `Address`, `Port` and `Backlog` from the `Server` configuration section, then applies ordered
`builder.Services.ConfigureWebServer(options => { ... })` callbacks. The framework
resolves typed options through DI and captures validated settings at Build. A reload
does not rebind a running listener.
See the [server options API](/docs/neo-web.html#webserveroptions) and the reference app.

## Server selection and pipeline testing

Neo.Web resolves its `WebServer` through DI. The default provider runs an HTTP listener with the configured server options. A replacement
can invoke the same endpoint pipeline in-process without sockets: routing, middleware,
request scopes and response handling remain framework behavior. Server request and
response messages cross the provider boundary; the concrete listener does not.
See the [provider API](/docs/neo-web.html#server-providers-development-2026-11-14)
and the [in-process test](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Web/test/Neo.Web.Tests/ServerProviderTests.rvn).


## Result mapping (development)

Built-in middleware maps ordinary handler values through request-scoped DI.
Payloads default to 200, unit to 204, Optional.None to 404 and unmapped Result
errors to an empty 500. Some and successful Result payloads unwrap, including
nested outcomes; null stays a present JSON null. Explicit HttpResult values keep
their response behavior. Strings use text/plain; other supported values use JSON.

Register HttpResultMapper by exact payload type with HttpResultMapperKey, by HTTP
method, or as the unkeyed default. Type registrations precede standard-outcome
unwrapping and method defaults. Awaited mapping and result execution finish before
outer middleware resumes and before request-scope disposal. The sample demonstrates
a domain error mapper and a POST default of 201.
See the [API contract](/docs/neo-web.html#result-mapping-middleware-development)
and [sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/web/src/WebDemo.Logic/ResultMapping.rvn).

## Route groups (development)

Use [MapGroup](/docs/neo-web.html#route-groups-development) when several
endpoints share a prefix. Groups can nest. In WebDemo, the parent supplies
`team` and the child supplies `id`.

```raven
let teams = app.MapGroup("/teams/{team}")?
let items = teams.MapGroup("/items")?
items.MapGet("/{id}", TeamItem)?
```

A request to `GET /teams/Blue%20Sky/items/42` returns `Blue Sky item 42`.
The endpoint descriptor shows the full pattern `/teams/{team}/items/{id}`.
Groups share the application's routing, precedence and duplicate checks.
An empty child pattern maps the prefix itself.

## Route versions (development)

WebDemo maps different handlers to the same template with
[WithApiVersion](/docs/neo-web.html#route-versions-development).

```raven
let api = app.MapGroup("/api/{apiVersion}")?
let first = api.WithApiVersion("1")?
let second = api.WithApiVersion("2")?
first.MapGet("/items/{id}", Item)?
second.MapGet("/items/{id}", VersionedItem)?
second.MapPost("/items/{id}", VersionedItem)?
```

`GET /api/1/items/42` returns `The answer`. `GET /api/2/items/42` returns
`Version 2 item 42`. Each endpoint descriptor carries the exact version.
Without an explicit constraint, `{apiVersion}` is an ordinary capture.

## Endpoint metadata (development)

Chain [endpoint metadata](/docs/neo-web.html#endpoint-metadata-development)
directly on a mapping call. WebDemo configures the version 2 GET above
with one final `?` to propagate any error.

```raven
second.MapGet("/items/{id}", VersionedItem)?
    .WithName("ReadItemV2")?
    .WithSummary("Read an item")?
    .WithDescription("Return the item identifier and API version.")?
    .WithTags(["Items"])?
```

Raven reads `?` before a continued dot as `?.`. A failure skips later
calls and their arguments. Earlier metadata stays in place. Only the
final `?` propagates the error to the enclosing function.

Names are unique across the application. Descriptors expose the name,
summary, description and tags. Replacing tags preserves their order and leaves
previously captured descriptors intact. Configuration freezes at startup.

## Endpoint discovery (development)

Run WebDemo with `--list-endpoints` to see the registered methods, paths and
declared response alternatives without opening a listener. For example,
`GET /items/{id} 200 400 404` reflects the handler's typed result union.
A question mark indicates that the actual status depends on runtime behavior.

Each descriptor describes a mapped endpoint and its handler.
[WebApplication.GetEndpoints](/docs/neo-web.html#endpoint-discovery-development)
exposes binding sources, parameter aliases and known payload types. OpenAPI
documents for different versions reuse the same frozen descriptor list. Mapping a
route or editing endpoint metadata makes the next read publish a new list. During a
request, `context.GetEndpoint()` describes the selected endpoint. It returns
null before routing and in the terminal fallback. Inspection does not call
handlers or resolve request services. See
[versioning proposals](/proposals/#endpoint-groups-and-api-versions).

## OpenAPI (development)

In the document, `POST /greetings/echo` uses the same
`#/components/schemas/GreetingInput` reference for the request body and
the typed HTTP 200 response. Inspect `components.schemas.GreetingInput`
to see the Name property.

WebDemo also shows `POST /outcomes/echo` with Result and Optional inside a
JSON message. OpenAPI describes their configured payload alternatives with
anyOf. Parsed JSON bodies can be queried with [JSONPath selectors](/docs/json.html#jsonpath-selection-development). [JSON union contracts](/docs/json.html#json-union-contracts-development).

WebDemo also serves `/openapi/items-v2.json`. Its `apiVersion: "2"` mapping
includes the version 2 item operations and every shared endpoint.

WebDemo calls `builder.Services.AddOpenApi("WebDemo", "1.0")` before Build and
`app.MapOpenApi()` during route setup. Fetch `/openapi/v1.json` or run WebDemo
with `--openapi` for offline export. Both describe the mapped endpoints,
including the named `ReadItemV2` operation at `/api/2/items/{id}`.
[OpenAPI 3.1.1 generation](/docs/neo-web.html#openapi-development) uses
provisional schemas and a default response for runtime outcomes.

<a id="negotiated-output-development"></a>

## Content negotiation

At `POST /greetings`, the client makes two choices. **Content-Type** describes
the bytes it sends. **Accept** describes the representations it can read back.
With WebDemo running on its default port and base settings, send an XML greeting
and ask for JSON:

```sh
curl -i http://127.0.0.1:8080/greetings \
  -H 'Content-Type: application/xml' \
  -H 'Accept: application/json' \
  --data '<GreetingInput><Name>Ada</Name></GreetingInput>'
```

The XML reader binds `Name` to `GreetingInput.Name`. The endpoint receives the
bound object and returns a greeting string with status 201:

```raven
{{NEO_WEB_CREATE_GREETING}}
```

The JSON formatter writes `"Hello, Ada!"`, including the quotation marks.
Repeat the request with only `Accept: application/xml` changed and the same
handler returns the same status, this time with an XML body.

| Request Content-Type | Request body | Accept | Response Content-Type | Body (HTTP 201) |
| --- | --- | --- | --- | --- |
| `application/xml` | `<GreetingInput><Name>Ada</Name></GreetingInput>` | `application/json` | `application/json; charset=utf-8` | `"Hello, Ada!"` |
| `application/xml` | Same XML | `application/xml` | `application/xml; charset=utf-8` | `<string>Hello, Ada!</string>` |
| `application/json` | `{"name":"Ada"}` | `application/xml` | `application/xml; charset=utf-8` | `<string>Hello, Ada!</string>` |
| `application/json` | Same JSON | Absent | `text/plain; charset=utf-8` | `Hello, Ada!` |

With no `Accept` header, strings default to plain text and objects to JSON.
When a client lists alternatives, Neo.Web considers quality weights, wildcards,
media parameters and the formatter’s ability to write the payload type.
An explicit content type on a payload result still has to satisfy `Accept`.
A custom `HttpResult` or context handler can write its response directly.
[Output formatter contract](/docs/neo-web.html#negotiated-output-formatting-development)

<a id="reading-request-bodies-development"></a>

### Enable XML input and output

JSON input and output are available by default. WebDemo registers the XML
reader and writer separately before building the app:

```raven
{{NEO_WEB_XML_FORMATTERS}}
```

The reader registration includes `GreetingInput`, the type the endpoint accepts.
The writer needs only scalar support here because the endpoint returns a string.
Applications can register other formatters the same way. To configure JSON for
one app, use `builder.Services.ConfigureHttpJsonOptions` before Build.
[Input formatters](/docs/neo-web.html#request-formatters-development) · [JSON settings](/docs/neo-web.html#application-json-settings-development)

### Diagnose an unsuccessful request

| What changes in the greeting request | HTTP status | Reason |
| --- | --- | --- |
| Omit Content-Type or send `text/csv` with the body | 415 | No supported reader is selected for the required input. |
| Send malformed XML with `Content-Type: application/xml` | 400 | The selected reader cannot bind the body. |
| Send valid JSON with `Accept: image/png` | 406 | No registered formatter can write the greeting in an acceptable representation. |

Neo.Web returns 400 for a malformed `Accept` header.

### XML output and current limits

WebDemo’s XML writer supports strings, 32-bit integers and booleans. To write
an object, register its type explicitly. Native builds need retained properties
for mapped objects and a public parameterless constructor for input.
Use the mapped element names when sending XML. The serialized document must
fit in 1,024 UTF-8 bytes after escaping. A write failure after XML has been
selected produces a generic 500 response. [XML mappings and limits](/docs/xml.html)
