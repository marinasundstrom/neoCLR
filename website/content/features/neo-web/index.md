# Neo.Web experimental web framework

Neo.Web is an experimental web framework built on top of
`System.Web.Http.HttpServer`. It combines dependency injection, configuration and logging.
A WebApplicationBuilder composes the services; a WebApplication registers routes
and owns the server lifetime. Both [Preview 20 bundles](/try/) include Neo.Web.
Its APIs are experimental.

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

Generic `MapGet<T: func>` and `MapPost<T: func>` handlers support injected
request services and typed buffered results. Focused framework
HTTP tests pass in interpreter, JIT and native execution on macOS ARM64 with the
matching development compiler/runtime; the initial interpreter timeout is fixed.
These checks are not a throughput or cross-platform qualification. Registration inspects
`handler.Function` and caches the endpoint's binding plan. Normal application code
imports `Neo.Web.*`; request scopes remain alive across asynchronous work.

```raven
{{NEO_WEB_HOME}}
```

This handler comes from the [reference application](/cases/neo-web/), which also
shows configuration, logging and singleton state. Build instructions and complete
source accompany the case. The [API reference](/docs/neo-web.html) describes each
member, ownership and failure contract.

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
are released; streaming remains outside this slice.

The [lower-level HTTP APIs](/features/web/) remain available independently.

Development typed responses in `Neo.Web.Http` use `Ok<TValue>`, `Created<TValue>`, `BadRequest` and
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
Reflection planning is cached, but per-request argument arrays, checked invocation
and DI resolution remain costs to measure.

## Pipeline foundation

`Map(pattern, contextHandler)` handles all HTTP methods for a full route pattern.
`Run(contextHandler)` configures the terminal handler for otherwise unmatched
requests; `RunAsync` starts and joins the application lifetime. Both use the fixed
context-handler shape and per-request scope. Malformed targets and wrong-method
routes retain 400/405 handling. `Use` adds middleware around validation, routing and terminal handling. The first
registered middleware runs first and resumes last after awaiting next. It can also
short-circuit with a response. One request scope remains alive through the entire
pipeline, including middleware work after the endpoint returns. The sample logs
requests before and after next; explicit routing-stage placement and path-prefix
branches remain future work.

### Typed middleware (development)

`Use(handler)` and `UseMiddleware<T: Middleware>()` share the same
context/continuation pipeline. `Middleware` is an interface whose `InvokeAsync`
method awaits `next(context)` or short-circuits. Register its implementation with
DI before building the application. Resolution happens only when a request reaches
that stage; the request scope lives through the complete outer pipeline.

WebDemo combines `Use(LogRequest)` with `UseMiddleware<MaintenanceMiddleware>()`.
The latter receives Configuration through constructor injection; setting
`Maintenance` to `true` produces a 503 response. Its project retention file keeps
the constructor available in native/JIT builds. Endpoint source attributes are `FromRoute`, `FromQuery`, `FromBody` and `FromServices`.

`Use` and `UseMiddleware` return `Result<WebApplication, WebError>` with the same
application on success. Chaining is optional; WebDemo keeps route declarations
as separate statements with postfix `?` to propagate registration failures.
`Map*` retains its existing unit result in this slice.

## Response caching example

WebDemo's `DemoResponseCacheMiddleware` demonstrates short-circuiting the pipeline
with a cached response. It stores one small immutable public text result for
`GET /cached`; `/uncached` runs the same computation and `/cache-stats` exposes
hits, misses and executions. Cached content belongs to a singleton, while every
request retains its own context and scope. Requests carrying authentication,
cookies or cache-control headers bypass the example cache.

This application example has no expiration or general HTTP cache policy. Its
comparison harness measures the same endpoint with caching enabled and disabled
in interpreter, JIT and AOT, reporting first-request and warmed-request times
separately. See the [reference app](/cases/neo-web/) for source and limits.

The [initial measurements](/benchmarks/neo-web/) show both saved handler executions
and cache overhead, with startup and warmed request times kept separate.

## Request cancellation

Development request cancellation binds `CancellationToken` to
`HttpContext.RequestAborted`. Peer closure/error and server shutdown cancel it;
successful response completion does not. Monitoring is lazy and nonconsuming,
although unread socket data delays disconnect detection. WebDemo's
`/wait-for-abort` endpoint demonstrates an awaited handler responding to client
closure; its logic test supplies an ordinary cancelled token without a server.

The division between System.Networking, System.Web.Http and Neo.Web remains provisional. Later
platform work will revisit which primitives and abstractions belong at each level,
informed by real consumers; the current namespaces are not a permanent layering
commitment. Public APIs aim for familiar .NET structure and ergonomics, with
deliberate adaptations to neoCLR’s architecture.

## Default application settings (development, 2026-11-13)

`WebApplication.CreateBuilder(environmentName: string? = null)` and
`WebApplicationBuilder(environmentName: string? = null)` expose the selected
`EnvironmentName: string`. An explicit argument wins; otherwise
DOTNET_ENVIRONMENT precedes ASPNETCORE_ENVIRONMENT, with Production as the
fallback (also for an empty selected name). Names containing a slash, backslash
or NUL fault. The default provider order is optional `appsettings.toml`, optional
`appsettings.{ENVIRONMENT}.toml`, then unprefixed environment variables. Later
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

## Server settings through options

Development (2026-11-14): the existing endpoint-based application binds Address,
Port and Backlog from the `Server` configuration section, then applies ordered
`builder.Services.ConfigureWebServer(options => { ... })` callbacks. The framework
resolves typed options through DI and captures validated settings at Build. A reload
does not rebind a running listener. This uses the existing builder and endpoint model.
See the [server options API](/docs/neo-web.html#webserveroptions) and the reference app.

## Server selection and pipeline testing

Development: Neo.Web resolves a WebServer provider through DI. HttpWebServer wraps
the existing HttpServer by default and consumes typed server options. A replacement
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

## Negotiated output (development)

Payload results negotiate enabled representations using Accept. JSON is the default
for objects; strings retain their text default when Accept is absent. Quality weights,
wildcards and media parameters are supported. An explicit result ContentType constrains
selection and still honors Accept. Unsatisfied requests receive 406; malformed Accept
receives 400. Manual HttpResult/context responses can write HTML or other content directly.

Register a formatter service and add its representation through builder.Formatting.
The [reference sample](https://github.com/marinasundstrom/neoCLR/blob/main/samples/web/README.md#negotiated-representations)
opts into `XmlHttpOutputFormatter` for `application/xml`. Requesting that format
on `GET /number` returns `<int>42</int>` instead of JSON `42`. Formatter services resolve in the request scope and
remain alive through awaited writing. Static registration metadata can be inspected
without creating them. See the [API contract](/docs/neo-web.html#negotiated-output-formatting-development).

At build time Neo.Web freezes the registrations in order. Negotiation reuses
this list for each response. Earlier registrations win when quality and
preference are tied.

For JSON responses, call `builder.Services.ConfigureHttpJsonOptions` before Build.
Configure indentation or register converters on `options.SerializerOptions`.
Each app starts with independent compact defaults.
See [application JSON settings](/docs/neo-web.html#application-json-settings-development).

## Reading request bodies (development)

`Content-Type` selects the request reader. `Accept` selects the response format.
WebDemo can receive XML at `POST /greetings` and return JSON in the same request.
Send `<GreetingInput><Name>Ada</Name></GreetingInput>` with
`Content-Type: application/xml` and `Accept: application/json` to get
a 201 response containing `"Hello, Ada!"` with the default greeting.

JSON input is enabled by default. WebDemo opts into XML input before Build.

```raven
_ = builder.Services.AddSingleton<XmlHttpInputFormatter>(XmlHttpInputFormatter([typeof(GreetingInput)]))!
_ = builder.Formatting.AddInput<XmlHttpInputFormatter>("application/xml")!
```

[Input formatters](/docs/neo-web.html#request-formatters-development) resolve
from the request scope. Build freezes the ordered request registrations so OpenAPI
can inspect them across documents without copying the list. The built-in readers accept UTF-8. A required body with
a missing or unsupported Content-Type returns 415. Malformed JSON or XML returns
400 before the handler runs. The reader never guesses the format from the data.

### XML output and current limits

[System.Data.Xml](/docs/xml.html) is an evolving development API. Its supported
types, element names and limits may change. Check the generated XML before using
it as a long-lived wire format.

- The entire document must fit in **1,024 UTF-8 bytes**, including tags and escaped text.
- Both XML formatters handle strings, 32-bit integers and booleans.
  [Register additional supported types explicitly](/docs/neo-web.html#negotiated-output-formatting-development).
  DTO properties can also use [XML collection mappings](/docs/xml.html#collection-roots-and-properties), including arrays, lists and string-keyed maps. Native builds
  need retained properties and custom attributes, plus a public parameterless constructor for input.
  Missing metadata can cause a runtime fault.
- Collection items can be mapped DTOs. Null values and polymorphic items are unsupported.
- [XML DTO annotations](/docs/xml.html#dto-mapping-attributes) select root names,
  attribute or element members, and namespaces. For mixed content, build or parse
  an [editable XML element tree](/docs/xml.html#editable-element-trees-development).
  Element and attribute lookups accept expanded XML names, including namespace URIs.
  Query a parsed tree with [XPath child and descendant paths, nested child predicates and per-parent positions](/docs/xml.html#xpath-child-paths-and-attributes).
  The [contacts example](/docs/xml.html#editable-element-trees-development)
  constructs nested elements with text and attributes in one expression.
  Trees support 32 element levels. Use the
  [document API](/docs/xml.html#documents-nodes-and-declarations-development)
  to preserve an optional XML declaration. DTO binding still uses bare roots.
  Tree readers reject DTDs.

XML input requires exact element names and all mapped properties once.
Invalid request XML receives HTTP 400. A server-side DTO construction or setter
failure receives HTTP 500 with a generic response.
For output, if a type has no XML mapping, Neo.Web tries another acceptable representation
or returns 406. If a selected XML response exceeds the limit or contains invalid
characters, the client receives a generic 500. Enabling XML output leaves
request-body binding unchanged.
