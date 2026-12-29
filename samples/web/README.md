# Neo.Web reference application

Neo.Web is an experimental web framework built on top of
`System.Web.Http.HttpServer`. This is its reference application. Keep it
small and evolve it alongside hosting and generic minimal API handlers. It demonstrates
explicit configuration, logging, injected scoped services, singleton state, typed
buffered results, awaited work and joined shutdown. The follow-on implementation
requires the matching development compiler/runtime and is under qualification.

Composition and lifetime live in [Main.rvn](src/WebDemo/Main.rvn); the handler
functions and application services live in [Endpoints.rvn](src/WebDemo.Logic/Endpoints.rvn). Normal application code
imports `Neo.Web.*` and `Neo.Web.Http.*`; `System.Web.Http` is unnecessary here. `MapGet` and `MapPost`
accept function values through `T: func`, inspect `handler.Function` at registration,
and cache route/service bindings. The greeting handler receives `name: string` and
`GreetingService` directly. `Home` returns `Task<Neo.Web.Http.Ok<string>>`; `Item` declares
`Results<Neo.Web.Http.Ok<string>, BadRequest, NotFound>` and returns concrete outcomes directly. Result unions support two through six
alternatives and transparent type/deconstruction patterns.

The standalone [retry sample](retries/) pairs a Neo.Web endpoint that returns
503 and Retry-After with an HttpClient that waits and reads the report on its next attempt.

The [request localization sample](localization/Main.rvn) sends weighted Accept-Language headers over loopback and checks the message language, formatted duration and cache headers.

## Build and run

Use a matching development bundle containing Neo.Web. From this repository:

```sh
python3 scripts/validate-neo-web.py --bundle /path/to/verified-bundle \
  --codegen target/release/neoclr-codegen \
  --output target/neo-web-check --mode native
```

This creates a bundle with the source extension, runs the framework HTTP consumer,
and builds/runs this app against an independent HTTP peer. To build just this
project using that staged bundle:

```sh
python3 scripts/build-native-project.py --profile http \
  --bundle target/neo-web-check/bundle \
  --project samples/web/src/WebDemo/WebDemo.rvnproj \
  --aot target/neo-web-check/bundle/bin/neoclr-codegen \
  --output target/web-demo
(cd samples/web && ../../target/web-demo/app 8080 60)
```

The build tooling also has a `windows-http` profile and `.exe` executable names;
this Neo.Web slice is currently qualified on macOS ARM64, not Windows.
Arguments select port and run duration in seconds (1–3600). Port zero selects an
available port. Startup prints `LISTENING http://127.0.0.1:<port>`. The timer calls
Stop after the selected duration; Main awaits all started handlers before disposing
the application and printing `STOPPED`. The timer is sample policy, not a hosting
time limit. A production signal/lifetime adapter is separate work.

## Share a route prefix

WebDemo groups the two `/hello` routes. The literal `/current` still takes
precedence over `/{name}`. A second example binds a capture from a parent group
and a capture from the child route.

```raven
let teams = app.MapGroup("/teams/{team}")?
let items = teams.MapGroup("/items")?
items.MapGet("/{id}", TeamItem)?
```

`TeamItem(team: string, id: int)` receives both arguments. Use an empty child
template to map a group prefix itself. See [RouteGroup](../../api-docs/neo-web.md#route-groups-development)
for joining rules and registration errors.

## Select an API version

```raven
let api = app.MapGroup("/api/{apiVersion}")?
let first = api.WithApiVersion("1")?
let second = api.WithApiVersion("2")?
first.MapGet("/items/{id}", Item)?
second.MapGet("/items/{id}", VersionedItem)?
second.MapPost("/items/{id}", VersionedItem)?
```

`GET /api/1/items/42` returns `The answer`. The same request under
`/api/2/items/42` returns `Version 2 item 42`. Version 2 also supports POST.
Version 1 returns 405 for POST. A request to `/api/3/items/42` reaches the
sample's unmatched handler. The listing prints `version=1` or `version=2`
after the shared pattern.

## Describe an endpoint

In `MapVersionedItems`, WebDemo chains metadata directly on the version 2
GET mapping above. The final `?` propagates errors from the whole chain.

```raven
second.MapGet("/items/{id}", VersionedItem)?
    .WithName("ReadItemV2")?
    .WithSummary("Read an item")?
    .WithDescription("Return the item identifier and API version.")?
    .WithTags(["Items"])?
```

Each `?` followed by a line break and a dot is conditional access.
Raven passes the successful builder to the next call and skips later
arguments and calls after a failure. Only the last `?` propagates
the error to the enclosing function. For example, replacing `"Items"`
with a blank string yields `BlankEndpointTagError` with `Index == 0`.
After startup, the tag setter returns `EndpointRegistrationClosedError`.

The listing now includes `GET /api/{apiVersion}/items/{id} version=2 200 name=ReadItemV2`.
A name identifies one registration, even when a handler serves several routes.
See [endpoint metadata](../../api-docs/neo-web.md#endpoint-metadata-development).

## JSON union payloads

POST `{"Outcome":42,"Note":null}` or `{"Outcome":"missing","Note":"retry"}`
to `/outcomes/echo` with Content-Type and Accept set to application/json.
The handler returns the same message in a typed HTTP 200 response.
Outcome is a Raven Result and Note is Optional. Inspect their anyOf schemas
in the OpenAPI document.

## Export OpenAPI

In the document, `POST /greetings/echo` uses the same
`#/components/schemas/GreetingInput` reference for the request body and
the typed HTTP 200 response. Inspect `components.schemas.GreetingInput`
to see the Name property.

WebDemo also serves `/openapi/items-v2.json`. Its `apiVersion: "2"` mapping
includes the version 2 item operations and every shared endpoint.

WebDemo opts in with `builder.Services.AddOpenApi("WebDemo", "1.0")` and
`app.MapOpenApi()`. Fetch `GET /openapi/v1.json` on the listening URL, or
export the same document without starting a server.

```sh
(cd samples/web && ../../target/web-demo/app --openapi) > openapi.json
```

Look for `ReadItemV2` under `/api/2/items/{id}` and the JSON and XML request
schemas for `POST /greetings`. See [projection limits](../../api-docs/neo-web.md#openapi-development).

## Inspect mapped endpoints

Run `(cd samples/web && ../../target/web-demo/app --list-endpoints)` to configure
the app, inspect `app.GetEndpoints()` and exit without starting the listener.
Selected lines from the listing follow.

```text
GET /teams/{team}/items/{id} 200
POST /greetings 201
GET /items/{id} 200 400 404
GET /number ?
* /echo/{value}
```

The question mark means the status depends on runtime mapping. An asterisk
matches all methods. Context handlers have no declared response alternatives.
The unmatched fallback is excluded. See the [API contract](../../api-docs/neo-web.md#endpoint-discovery-development).

## Try the routes

```sh
curl http://127.0.0.1:8080/
curl http://127.0.0.1:8080/hello/Ada
curl http://127.0.0.1:8080/hello/current
curl -X POST http://127.0.0.1:8080/visits
curl -X POST http://127.0.0.1:8080/visits
```

| Request | Response |
| --- | --- |
| `GET /` | 200, `Hello, neoCLR!` after queued asynchronous work |
| `GET /teams/Blue%20Sky/items/42` | 200, `Blue Sky item 42` |
| `GET /teams/Blue/items/nope` | 400, invalid integer capture |
| `POST /teams/Blue/items/42` | 405, only GET is mapped |
| `GET /hello/Ada` | 200, `Hello, Ada!` |
| `GET /hello/current` | 200, `The current visitor is neoCLR`; literal wins over `{name}` |
| First `POST /visits` | 201, `Visit 1`, with a log entry |
| Second `POST /visits` | 201, `Visit 2`; singleton state survives requests |
| `GET /visits` | 405 with `Allow: POST` |
| `GET /items/42` | 200, `The answer` |
| `GET /items/7` | Empty 404 |
| `GET /items/-1` | Empty 400 returned by the handler |
| `GET /items/nope` | 400; handler is not invoked |
| `GET /echo/hello` | 200, `GET:hello` |
| `POST /echo/hello` | 200, `POST:hello`; the same all-method route |
| Unknown path | 404, `No endpoint matched`, from the terminal handler |

Change the in-memory `Greeting` entry to change greeting text. Each greeting
request creates its own GreetingService, retained across await and disposed when
the handler settles. VisitStore is a container-owned singleton. Factories avoid
requiring constructor-reflection retention in this first sample. All responses are
buffered text; no service-dependent stream outlives a scope.

The listener is loopback-only by default. Request body binding is bounded as described below;
authentication and persistent storage are not provided in this slice. Visit state is local to one
process and uses the existing cooperative dispatcher model.

The handlers in `Endpoints.rvn` are ordinary functions with explicit arguments.
The sample's `test/WebDemo.Tests` project calls those functions without starting a
server and asserts the payloads and closed HTTP outcomes. Shared testing helpers
remain local to the sample. Framework behavior has its own NeoClr.Testing project
under `extensions/Neo.Web/test`.

Build the direct handler tests with the same bundle:

```sh
python3 scripts/build-native-project.py --profile http \
  --bundle target/neo-web-check/bundle \
  --project samples/web/test/WebDemo.Tests/WebDemo.Tests.rvnproj \
  --aot target/neo-web-check/bundle/bin/neoclr-codegen \
  --output target/web-demo-tests
./target/web-demo-tests/app
```

This reference to the sample project retains the actual handler implementations;
the tests do not copy them. No HTTP listener is started by these logic tests.

`Map("/echo/{value}", Echo)` demonstrates an all-method context endpoint.
`Run(Unmatched)` installs the unpatterned terminal stage, distinct from `RunAsync`.
Use(LogRequest) wraps routing and terminal handling with awaited before/after logging;
the sample's typed business handlers remain directly testable ordinary functions.

The host and test project both reference `src/WebDemo.Logic/WebDemo.Logic.rvnproj`.
This library owns the named handlers and application state; the executable owns
composition and lifetime. Native project references currently require library
outputs, so the tests reference this shared logic instead of the executable.

`HttpResult.StatusCode` is available when testing handler outputs directly:
WebDemo.Tests asserts the projected 200/201/400/404 status alongside exhaustive case
matches and payload checks. No HTTP listener or transport namespace import is
needed to inspect the result. The property also drives the framework response writer.

### Typed middleware (development)

`Use(handler)` and `UseMiddleware<T: Middleware>()` share the same
context/continuation pipeline. `Middleware` is an interface whose `InvokeAsync`
method awaits `next(context)` or short-circuits. Register its implementation with
DI before building the application. Resolution happens only when a request reaches
that stage; the request scope lives through the complete outer pipeline.

WebDemo combines `Use(LogRequest)` with `UseMiddleware<MaintenanceMiddleware>()`.
The latter receives Configuration through constructor injection; setting
`Maintenance` to `true` produces a 503 response. Its project retention file keeps
the constructor available in native/JIT builds. Query/body bindings use `FromQuery`,
`FromBody`, `FromRoute` and `FromServices` to override inference where needed.

`Use` and `UseMiddleware` return `Result<WebApplication, WebError>` with the same
application on success. Chaining is optional; WebDemo keeps route declarations
as separate statements with postfix `?` to propagate registration failures.
`Map*` retains its existing unit result in this slice.

The imported `Greeting` function demonstrates `[FromRoute(Name: "name")]` on a
parameter named `visitor`. Ordinary service parameters remain inferred; attributes
are overrides for ambiguity or an explicit external name, not required annotations. These attributes affect endpoint registration;
the sample test project continues calling both functions with ordinary arguments.
The route, parameter-source and result plans are cached per endpoint; request
arguments and scoped service instances are never shared between requests.

### Query values and JSON bodies (development)

`GET /search?q=Ada+Lovelace&page=2` binds an aliased query string, an inferred
integer query value and an inferred scoped GreetingService. `POST /greetings`
with `Content-Type: application/json` and `{"name":"Grace"}` binds GreetingInput
and the same service. `POST /body-text` uses explicit `FromBody` for a string.
The existing `/json-text` route also calls this handler. Direct tests call the
functions with ordinary arguments.

### Request formats

JSON input is enabled by default. WebDemo enables UTF-8 XML for scalar values
and GreetingInput before Build, independently of its output formatters.

```raven
_ = builder.Services.AddSingleton<XmlHttpInputFormatter>(XmlHttpInputFormatter([typeof(GreetingInput)]))!
_ = builder.Formatting.AddInput<XmlHttpInputFormatter>("application/xml")!
```

Send an XML request and ask for JSON in the response. Set PORT to the listening port.

```sh
curl -i "http://localhost:$PORT/greetings" \
  -H 'Content-Type: application/xml' \
  -H 'Accept: application/json' \
  --data '<GreetingInput><Name>Ada</Name></GreetingInput>'
```

With the default greeting, the response is 201 with the JSON string `"Hello, Ada!"`.
An XML request requires the exact root and property names. A malformed document
returns 400. Removing the two input registrations makes XML requests return 415
and leaves XML responses available. See [request format selection](../../api-docs/neo-web.md#request-formatters-development).

DTO constructor/property retention is in WebDemo.retention.json. Binding plans
are built at registration; malformed values fail before calling the handler.
The current JSON reader accepts at most 1024 UTF-8 bytes and four container levels.
Optional parameters, arrays and nullable DTO values remain gaps.

### Response caching example

WebDemo registers `Neo.Web.OutputCacheMiddleware` for the public `GET /cached`
computation. A hit gets fresh HTTP content over the stored bytes. `/uncached` runs
the same computation, and `/cache-stats` reports hits, misses and executions.
The demo enables the Cache-Status response header. The
[output cache contract](../../api-docs/neo-web.md#keyed-storage-and-output-caching-development)
describes the request and response eligibility rules and the 4096-byte default.

The [comparison harness](../../benchmarks/neo-web/README.md) measures cache enabled
and disabled with identical computation/payload, separately from the constant-body
HttpServer/context/generic comparison. It verifies execution counters as well as
HTTP responses so avoided handler work is observable.

`GET /wait-for-abort` demonstrates injected request cancellation: it waits until
the client disconnects, logs `REQUEST ABORT OBSERVED`, then returns a typed result
that cannot be delivered to the disconnected client. In real handlers, pass the
token to cancellable I/O. The sample logic tests invoke this function with an
already-cancelled token; the HTTP validator opens and closes a real TCP client.
Server shutdown also cancels active request tokens. Normal response completion
does not; unread socket data can delay EOF detection.

The development HTTP split gives Neo.Web handlers `HttpServerRequest` and
`HttpServerResponse` when those primitives are injected. `Neo.Web.HttpContext`
exposes the same server-owned pair. Incoming headers are read-only; response headers
support validated mutation. The `HttpClientRequest`/`HttpClientResponse` pair belongs
to HTTP consumers and is not an endpoint context contract. Both roles retain lazy
header views; separate representations do not yet imply a measured speedup.

## Configuration and logging

Run from samples/web so the optional settings files are found. appsettings.toml
sets Greeting=Hello and the file path web-demo.log. Selecting Development loads
appsettings.Development.toml next, changes Greeting to Welcome, enables Debug
file output and selects web-demo.development.log. Environment variables override
both files:

```sh
(cd samples/web && DOTNET_ENVIRONMENT=Development Greeting=Hi \
  Logging__File__Path=/tmp/web-demo.log ../../target/web-demo/app 8080 60)
```

This returns “Hi” in greeting responses and appends debug startup and visit
messages to /tmp/web-demo.log. Console and file providers are registered explicitly
in Main; levels and the file path come through the configuration API. Files are
created on first write, retain previous entries, and have no rotation. The
validation harness runs in an isolated directory and checks Development rules,
environment path/greeting overrides and actual appended HTTP visit messages.

File logging uses the asynchronous provider. The sample awaits its `Stop()` result
after the server lifetime completes, before disposing the application's services.

## Server settings

The checked-in `appsettings.toml` supplies a `Server` section with Address, Port and
Backlog. Environment-specific TOML and `Server__Port`/`Server__Backlog` environment
variables follow the normal configuration precedence. Without a port argument the
sample uses these settings. An explicit port argument is applied afterward through
`builder.Services.ConfigureWebServer(options => { options.Port = port })`.
The framework resolves Options<WebServerOptions> from DI at Build; endpoint mapping
is unchanged. Settings are captured at startup, so configuration reload does not
move the active listener. Stop and build a new application to change its listener.

## Domain values and result mapping

`GET /mapped-items/{id}` returns an ordinary
`Result<Optional<string>, LookupError>`: ID 42 produces text with 200, unknown IDs
produce 404, and a DI-registered LookupErrorMapper turns invalid IDs into 400.
`POST /mapped-payload` returns a string; the registered POST default selects 201.
Explicit HTTP results such as Visit's Created<string> retain their own behavior.

`GET /download` returns a plain DownloadNote object. DownloadNoteMapper adds
Content-Disposition and creates the text response. The endpoint does not implement
HttpResult or return a Result/Optional carrier. The mapper separates the domain
model from headers and response execution. See [ResultMapping.rvn](src/WebDemo.Logic/ResultMapping.rvn).
Applications can register mappers by exact value type, optionally by method, or
replace the method/global default. Registration uses ordinary DI lifetimes;
mappers resolve from the request scope and may await work before returning a result.

### Negotiated representations

`GET /number` returns JSON `42` by default. `Accept: application/xml` selects the
the `System.Data.Xml` serializer and returns `<int>42</int>` with
`application/xml; charset=utf-8`. The same header on `GET /items/42` selects
`<string>The answer</string>`. `Accept: image/png` returns 406.

WebDemo opts in before Build with the following registrations.

```raven
_ = builder.Services.AddSingleton<XmlHttpOutputFormatter>(XmlHttpOutputFormatter())!
_ = builder.Formatting.AddOutput<XmlHttpOutputFormatter>("application/xml; charset=utf-8")!
```

Remove both lines to disable XML output. Only the registered media type is advertised.
WebDemo enables scalar XML output only. Pass explicit type tokens to the formatter
constructor for [flat object mappings](../../api-docs/neo-web.md#negotiated-output-formatting-development)
and retain those properties in native builds. The [XML API](../../api-docs/xml.md)
is evolving and currently limits each document to 1,024 UTF-8 bytes after escaping.

The sample registers the service separately from `builder.Formatting.AddOutput`,
so format metadata remains inspectable without activating services. Request-body
selection is independent. Custom results can write preformatted content directly.

The text-only demo cache bypasses requests carrying Accept, allowing negotiation
and refusal to run normally. Its default-text cache entries retain Vary: Accept;
the demo opts in only the public text representation.

### Shipping quote form

The [shipping app](shipping/) serves an English or Swedish HTML form. Submitting a destination and weight returns a quote calculated from a PostgreSQL rate through an injected data service. The browser check exercises both translations with JavaScript disabled.

### File-backed Markdown pages

The [Markdown sample](html/Main.rvn) serves a trusted local directory on loopback.
[Open the sample folder in VS Code](html/README.md) to build, serve or verify it with your development SDK.
Start the built `HtmlPages` application with `[pages-directory] [port]`. The
defaults are `pages` beneath the working directory and an ephemeral port. The
sample prints its URL and runs until stopped. From the repository root with a
matching development bundle, for example:

```sh
python3 scripts/build-native-project.py --profile http \
  --bundle "$NeoClrBundleRoot" --aot target/release/neoclr-codegen \
  --project samples/web/html/HtmlPages.rvnproj --output target/html-pages
target/html-pages/app samples/web/html/pages 5080
```

The sample page can set its browser title in YAML front matter:

```markdown
---
title: About the sample
tags: [sample, web]
---
## How it works
```

A string `title` supplies both the browser title and the visible H1. Both are escaped. Start the page content at `##` for subsections. With no string title, the page name supplies the browser title and the Markdown body can supply its own H1. Other metadata stays out of the HTML. Pages without a header render directly, and malformed front matter produces 500.

Open `/about` to read `pages/about.md` as HTML. Each request renders the file as
it currently exists. The home page at `/` renders `pages/index.md` and links to the sample post at `/field-notes`. The shared HTML
wrapper links to `/site.css`, which static file middleware serves from
`pages/public`. A missing asset falls through to routing. A missing page
returns 404. Page names may contain lowercase
ASCII letters, digits and hyphens. The publisher supplies the directory and its
files, which must be valid UTF-8 and at most 64 KiB each.

Run the [loopback check](html/verify.py) on a disposable copy of the pages:

```sh
python3 samples/web/html/verify.py target/html-pages/app
```

For `neoclr run`, end the runtime arguments with `--` so the checker can append
the temporary directory and port as application arguments.

WebDemo’s `LogRequest` middleware awaits `next(context)` through a `RequestDelegate`. Generic route handlers such as `Greeting` retain their route and service parameters.
