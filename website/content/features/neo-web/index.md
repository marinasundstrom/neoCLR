# Neo.Web web framework

<a id="neo.web-experimental-web-framework"></a>

Neo.Web is neoCLR’s framework for building HTTP applications in Raven. You
connect an HTTP method and URL pattern to a Raven function called a handler.
Neo.Web passes values from the request to that function and sends its return
value back to the client.

## Build a greeting app

This program serves one route, `GET /hello/{name}`. For a request to
`/hello/Ada`, Neo.Web passes `"Ada"` to `Greet` and sends the greeting back
to the client.

```raven
{{NEO_WEB_HELLO_PROGRAM}}
```

[`MapGet`](/docs/api/Neo/Web/WebApplication/method_MapGet.html) connects the
route to `Greet`. [`RunAsync`](/docs/api/Neo/Web/WebApplication/method_RunAsync.html)
starts the listener and keeps the application running. The `?` operators let
`Main` report a startup failure through [`Error`](xref:T:System.Error).

[Download the web samples](/samples/neo-web.zip) and open the `hello` directory.
With `NeoClrBundleRoot` set to the absolute path of your macOS ARM64 SDK, build
and start the program in that directory:

```sh
python3 run.py
```

The sample’s `appsettings.toml` selects port 8080. In another terminal, try:

```sh
curl -H 'Accept: text/plain' http://127.0.0.1:8080/hello/Ada
```

The response is HTTP 200 with the body `Hello, Ada!`. Change `Ada` in the URL
to greet someone else. Press Ctrl-C in the server terminal when you are done.

## Try the features in WebDemo

The [WebDemo walkthrough](/cases/neo-web/) shows how to run the larger sample.
Follow the same greeting through middleware below, [request a greeting as JSON
or XML](#content-negotiation), or [compare handler executions on cached and
uncached requests](#response-caching-example).

## Follow a greeting request

The larger WebDemo application serves the same URL with a greeting service and
middleware. [Run WebDemo](/cases/neo-web/), then request a greeting with its base settings:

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

## Handle a form submission

The [shipping quote sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/shipping) posts a destination and parcel weight. Its handler awaits `context.Request.ReadForm()` and checks that each field occurs once before querying the tariff. For a multipart form, the same collection also exposes uploaded files as binary content. [ReadForm API reference](/docs/api/System/Web/Http/HttpServerRequest/method_ReadForm.html)

The same app serves a shipment at `GET /api/shipment?grams=1250`. Request
`application/json` or `application/xml` with `Accept` to see the same parcel
weight in each format. [Try the shipping API](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/shipping#request-a-shipment-representation)


A typed POST handler can also declare `attachment: HttpFormFile` to receive the file submitted by an HTML input named `attachment`. Use `[FromForm] copies: int` alongside it to read the requested number of copies. [Endpoint parameter binding](/docs/neo-web.html)

## Static files

Serve static assets with [`app.UseStaticFiles("public")!`](/docs/api/Neo/Web/WebApplication/method_UseStaticFiles.html). A GET for `/images/logo.png` serves the bytes in `public/images/logo.png`. A browser can revalidate a cached stylesheet with its ETag and receive a bodyless 304. Missing files continue through the pipeline. [Supported file types and limits](/docs/neo-web.html#static-files-development)

## Request localization

> **Availability** — Request localization is available in Preview 21 for macOS ARM64.

Enable request localization with [`UseRequestLocalization`](/docs/api/Neo/Web/WebApplication/method_UseRequestLocalization.html). An endpoint can choose its message with `context.UILanguage` and pass `context.Culture` to the selected localizer’s `Format` method. Applications configure the supported values and defaults for each. The [run-summary sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization) passes a `HumanizedInstant` and a `HumanizedDuration` to the selected template. An English reader gets a UTC timestamp and a clock duration. With `Accept-Language: fr-CH`, the French template produces “Début : il y a 3 heures. Durée : 2 heures et 5 minutes.” [API reference](/docs/neo-web.html#request-localization-development-after-preview-20)

The same sample binds `count` from the query string at `/inbox?count=21`. With `Accept-Language: en-US`, the English translation chooses `{0:digits}` and returns “Inbox: 21 files.” With `sv-SE`, the Swedish translation chooses `{0:words}` and returns “Inkorgen innehåller tjugoen filer.” Changing the query to `?count=1` produces “Inkorgen innehåller en fil.” The response reports `Content-Language: sv`. [Handler and catalogues](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization)

At `GET /inbox.json?count=21`, the handler returns a public `InboxMessage` record. Neo.Web serializes its count and display label. A request with `Accept: application/json` and `Accept-Language: sv-SE` returns the following body.

```json
{"count":21,"label":"Inkorgen innehåller tjugoen filer."}
```

With `en-US`, the label becomes “Inbox: 21 files.” Both responses carry the same numeric `count`.

## Start with one request handler

A [`RequestDelegate`](/docs/api/Neo/Web/RequestDelegate/) handles one [`HttpContext`](/docs/api/Neo/Web/HttpContext/) and returns a `Task<Result<unit, WebError>>`. Middleware receives its downstream handler as `next: RequestDelegate`.

Register [`app.Run(handler)`](/docs/api/Neo/Web/WebApplication/method_Run.html) and await `app.RunAsync()`. With no mapped routes,
the handler receives every valid request that reaches dispatch. It can read
[`context.Request`](/docs/api/Neo/Web/HttpContext/property_Request.html) and write [`context.Response`](/docs/api/Neo/Web/HttpContext/property_Response.html) directly. No endpoint table
entries or version policy are required.

Add routes when different requests need different handlers. [`MapContext`](/docs/api/Neo/Web/WebApplication/method_MapContext.html)
associates a method and path with a context callback. `MapGet` and [`MapPost`](/docs/api/Neo/Web/WebApplication/method_MapPost.html)
also bind function arguments and translate returned values into responses.
The same Run handler can still serve unmatched paths.

## Typed endpoint handlers

In the greeting app, the parameter `name` gets its value from the URL.
A handler can also accept query values, request content and services. Register
the function on the application or a route group. Registration fails if its
binding instructions conflict. [Handler signatures and results](/docs/neo-web.html) ·
[Endpoint registration errors](/docs/api/Neo/Web/EndpointRegistrationError/)

### Filter an endpoint

An endpoint filter runs after Neo.Web binds the handler arguments. The shipping
sample attaches a filter to the route that creates a shipment:

```raven
app.MapPost("/api/shipments", SubmitShipment)!.AddEndpointFilter(RequireSubmissionKey)!
```

If the request has a missing or invalid `Idempotency-Key`, the filter returns
HTTP 400 before the handler runs. With a valid key it calls `await next(invocation)`.
PostgreSQL enforces uniqueness, so two submissions with the same key and parcel
return the same shipment ID.

Filters can inspect or replace a bound argument before calling `next` and inspect
or replace the returned value afterward. When several filters are registered,
the first one runs first and resumes last. [Filter registration](/docs/api/Neo/Web/EndpointBuilder/method_AddEndpointFilter.html) · [Shipping filter source](https://github.com/marinasundstrom/neoclr/blob/main/samples/web/shipping/ShipmentSubmissions.rvn)

### Read the authenticated user

Register an authentication handler in dependency injection, then call
`app.UseAuthentication()` before middleware that needs the identity. An endpoint
can read [`context.User`](/docs/api/Neo/Web/HttpContext/property_User.html).
A test handler can supply the subject `customer-42` for one request and return
an anonymous result for the next. To require an identity on one route, register it with
`.RequireAuthorization()`:

```raven
app.MapGet("/private", Who)!.RequireAuthorization()!
```

Anonymous requests receive a 401 challenge. A verified user reaches `Who`.
Pass a policy to `RequireAuthorization(policy)` when the route has an additional
access rule. A denied user receives 403.
The [shipping sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/shipping#sign-in-to-the-customer-account) shows a public parcel quote that carries its destination and weight through form login. The customer confirms the shipment on a protected page and sees it in their account history.
[Authentication contract](/docs/neo-web.html#request-authentication)

## Routing and lifetime

A literal route such as `/hello/world` wins over `/hello/{name}`. If no route
matches, the application returns 404 unless you supplied a fallback. If the
path matches but the method does not, the response is 405 with an `Allow` header.

Name the handler parameter after its route capture or query key. Use
`FromRoute` or `FromQuery` for a different name, and `FromServices` to select
a dependency explicitly. Invalid integer text returns 400 before the handler
runs. For a POST, an unregistered object parameter normally receives the body.
See [content negotiation](#content-negotiation) for how the server reads it.

The request scope stays alive while an asynchronous handler runs. A streaming
response needs a body source that can outlive that scope. Await `RunAsync`
before disposing the application. Shutdown waits for started handlers, but can
close connections before in-flight responses finish.

To test a handler directly, call it with ordinary arguments and match its
returned result. See [how Neo.Web maps results](#map-handler-values-to-http-responses)
for a handler with more than one possible response.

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

<a id="typed-middleware-development"></a>

### Typed middleware

Register a middleware class in DI before building the application, then add it
to the pipeline with `UseMiddleware<T>()`. Its `InvokeAsync` method receives the
same context and continuation as a function passed to `Use`. Neo.Web resolves
the middleware when the request reaches that stage. WebDemo registers
`MaintenanceMiddleware` as scoped and retains its constructor for native activation.

## Response caching example

WebDemo maps two paths to the same handler. Each call to `Computed` increments
an execution counter and produces the same text. A third endpoint reads the counters.

```raven
{{NEO_WEB_CACHE_ENDPOINTS}}
```

WebDemo includes only `/cached` in its [OutputCacheMiddleware](/docs/api/Neo/Web/OutputCacheMiddleware/)
configuration. Start a fresh WebDemo process on port 8080. Suppress curl’s default
`Accept` header because requests with that header bypass the output cache.

```sh
for path in cached cached uncached uncached; do
  curl -si -H 'Accept:' "http://127.0.0.1:8080/$path"
  echo
  curl -s -H 'Accept:' http://127.0.0.1:8080/cache-stats
  echo
done
```

The counters start at zero. Each row shows the totals reported by
`/cache-stats` immediately after the request.

| Request | How the response is produced | Hits | Misses | Executions |
| --- | --- | ---: | ---: | ---: |
| First `GET /cached` | `Computed` runs and the middleware stores its response bytes. | 0 | 1 | 1 |
| Second `GET /cached` | The middleware serves the stored bytes. | 1 | 1 | 1 |
| First `GET /uncached` | `Computed` runs. | 1 | 1 | 2 |
| Second `GET /uncached` | `Computed` runs again. | 1 | 1 | 3 |

All four requests return `Computed 894`. WebDemo enables the `Cache-Status` header,
so the second response also reports `NeoWeb; hit`. Reading `/cache-stats` leaves
all three counters unchanged. The [benchmark](/benchmarks/neo-web/) measures
the cost of these two paths separately from startup.

## Request cancellation

An endpoint can take a `CancellationToken` and pass it to cancellable work.
Neo.Web supplies the token from `HttpContext.RequestAborted`. WebDemo’s
`GET /wait-for-abort` handler uses it to signal a promise when the client disconnects:

```raven
{{NEO_WEB_WAIT_FOR_ABORT}}
```

With WebDemo running, start the request in a second terminal:

```sh
curl http://127.0.0.1:8080/wait-for-abort
```

When the **server** prints `WAITING FOR REQUEST ABORT`, press Ctrl+C in the
**curl** terminal. Closing the connection cancels the token. The callback
completes the promise, the handler resumes and the server prints
`REQUEST ABORT OBSERVED`. The client has already disconnected when the handler
returns its result. While WebDemo is still running, a new request to
`/hello/Ada` receives the usual greeting.

Successful responses leave the request token uncancelled. Server shutdown
cancels tokens for active requests. Disconnect monitoring starts on demand,
and unread socket data can delay detection.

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

Start WebDemo from `samples/web` with no arguments. Its `appsettings.toml`
configures the listener:

```toml
{{NEO_WEB_SERVER_SETTINGS}}
```

With those settings, WebDemo prints `LISTENING http://127.0.0.1:8080`.
To change the port for one run, set the environment variable `Server__Port=8081`
when starting the app. It overrides the file’s `Server:Port` setting.

WebDemo also accepts a port as its first argument. It applies that argument
through an options callback:

```raven
{{NEO_WEB_PORT_OVERRIDE}}
```

| Start WebDemo with | Where to send a request |
| --- | --- |
| File settings only | `http://127.0.0.1:8080/hello/Ada` |
| `Server__Port=8081` | `http://127.0.0.1:8081/hello/Ada` |
| `Server__Port=8081` and port argument `0` | Append `/hello/Ada` to the printed URL. The operating system selects an available port. |

Neo.Web reads the `Server` section before applying `ConfigureWebServer`
callbacks in registration order. `Build()` captures the validated settings.
To move a running listener, stop the app and start it with the new settings.
[Server options API](/docs/neo-web.html#webserveroptions)

## Server selection and pipeline testing

Neo.Web resolves its `WebServer` through DI. The default provider runs an HTTP listener with the configured server options. A replacement
can invoke the same endpoint pipeline in-process without sockets: routing, middleware,
request scopes and response handling remain framework behavior. Server request and
response messages cross the provider boundary; the concrete listener does not.
See the [provider API](/docs/neo-web.html#server-providers-development-2026-11-14)
and the [in-process test](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Web/test/Neo.Web.Tests/ServerProviderTests.rvn).


<a id="result-mapping-development"></a>

## Map handler values to HTTP responses

WebDemo offers two ways to look up an item. On `GET /items/{id}`, the handler
chooses the HTTP response itself. Its return type lists all three possible results:

```raven
{{NEO_WEB_TYPED_ITEM}}
```

On `GET /mapped-items/{id}`, the handler returns an ordinary Raven outcome.
It can express a successful lookup, an absent item or a lookup error without
taking an HTTP context:

```raven
{{NEO_WEB_MAPPED_ITEM}}
```

With the base settings, clients see the same responses from both routes:

| ID | Typed result from `Item` | Domain outcome from `MappedItem` | HTTP response |
| --- | --- | --- | --- |
| `42` | `Ok("The answer")` | `Ok(Some("The answer"))` | 200 with the text `The answer` |
| `7` | `NotFound()` | `Ok(None)` | 404 with an empty body |
| `-1` | `BadRequest()` | `Failure(LookupError(...))` | 400 with an empty body |

For the domain outcome, Neo.Web unwraps the successful `Result` and then the
`Optional`. The built-in policy maps a present payload to 200, a missing value
to 404 and unit to 204. For a failure, WebDemo’s `LookupErrorMapper` returns
`BadRequest()`. The client receives no internal error message. An unmapped
failure defaults to an empty 500.

### Register a mapper for a type or method

The application registers its policies before building the host:

```raven
{{NEO_WEB_MAPPER_REGISTRATIONS}}
```

Neo.Web resolves mappers from the request scope. It looks for an exact-type
registration before unwrapping an ordinary outcome or consulting the method
default. A method-specific type registration can specialize the mapping further.
[Mapper selection and defaults](/docs/neo-web.html#result-mapping-middleware-development)

The POST default in this example assigns 201 to ordinary payloads.
`POST /mapped-payload` returns the string `Created payload`, so the client
receives 201 with that body. By contrast, `POST /api/2/items/42` returns an
explicit `Http.Ok<string>`; its status stays 200.

### Turn a domain object into a download

`GET /download` returns a `DownloadNote` carrying text and a filename.
The registered `DownloadNoteMapper` reads that object from `result.Value`,
sets `Content-Disposition` on the current response, and returns
`TypedResults.Ok(note.Text)`. Run `curl -i http://127.0.0.1:8080/download`
with WebDemo listening on its default port. The response has status 200 and
includes:

```http
Content-Disposition: attachment; filename=note.txt
Content-Type: text/plain; charset=utf-8

A domain object became a download
```

The endpoint supplies the file data; the mapper owns the attachment header and
choice of HTTP result. [WebDemo mapper implementations](https://github.com/marinasundstrom/neoCLR/blob/main/samples/web/src/WebDemo.Logic/ResultMapping.rvn)

<a id="route-groups-development"></a>

## Route groups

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
An empty child pattern maps the prefix itself. Calling `teams.MapGroup("/{team}")` repeats the parent capture. The call returns `InvalidRouteGroupPrefixError` with `Prefix == "/{team}"`. After registration closes, both group builders return `EndpointRegistrationClosedError`.

<a id="route-versions-development"></a>

## Route versions

WebDemo groups its item routes under `/api/{apiVersion}`. It maps GET in
version 1 and both GET and POST in version 2. A request to
`GET /api/1/items/42` returns `The answer`. The version 2 GET returns
`Version 2 item 42`. The version constraint belongs to the endpoint and is
also available to the document generator. [Route version API](/docs/neo-web.html#route-versions-development)

<a id="endpoint-metadata-development"></a>

## Describe an operation

Here is the complete registration for the two groups. Only the version 2 GET
is named and tagged, even though its POST uses the same handler:

```raven
{{NEO_WEB_VERSIONED_ITEMS}}
```

A helper that registers an endpoint and sets its metadata can expose one setup error contract.

```raven
func Configure(app: WebApplication) -> Result<EndpointBuilder, WebApplicationError> {
    let endpoint = app.MapGet("/items/{id}", Item)?
        .WithName("ReadItem")?
        .WithSummary("Read an item")?
        .WithDescription("Return the requested item")?
        .WithTags(["Items", "Public"])
    return endpoint
}
```

The two text setters can fail only after registration closes. Both report `EndpointRegistrationClosedError`. The tag setter shares that failure. While registration is open, a blank tag produces `BlankEndpointTagError` with its zero-based index and preserves the previous tags. An ambiguous route skips `WithName` and the later metadata calls. If registration succeeds and the name is already taken, the endpoint remains registered without that name. A caller can read `error.Message` for either failure. The original registration or naming error is available for recovery, including the rejected route or duplicate name.

`WithName` supplies the OpenAPI `operationId`. The summary, description and
tags become the corresponding fields of that operation. Names are unique
across the application. [Endpoint metadata API](/docs/neo-web.html#endpoint-metadata-development)

<a id="endpoint-discovery-development"></a>

## Inspect the registered endpoints

Run WebDemo with `--list-endpoints` to print the descriptors without opening a
listener. The version 2 GET appears as:

```text
GET /api/{apiVersion}/items/{id} version=2 200 name=ReadItemV2
```

The descriptor keeps the route template, version constraint, handler bindings
and declared response types. `app.GetEndpoints()` makes these available without
calling the handlers. During a request, `context.GetEndpoint()` identifies the
selected endpoint after routing. [Endpoint discovery](/docs/neo-web.html#endpoint-discovery-development)

<a id="openapi-development"></a>

## Compare the OpenAPI documents

WebDemo registers document generation with
`builder.Services.AddOpenApi("WebDemo", "1.0")` before building the app. It
then maps two document endpoints:

```raven
{{NEO_WEB_OPENAPI_ROUTES}}
```

| Document | `info.version` | `/api/1/items/{id}` | `/api/2/items/{id}` | Shared `/items/{id}` |
| --- | --- | --- | --- | --- |
| `/openapi/v1.json` | `"1.0"` | GET | GET, POST | GET |
| `/openapi/items-v2.json` | `"2"` | Absent | GET, POST | GET |

The default document URL contains `v1`, but its mapping has no version filter:
it includes both groups. The second mapping selects endpoints constrained to
`"2"` and includes shared endpoints. Both documents use OpenAPI 3.1.1.

With WebDemo listening on its default port, inspect the version 2 GET:

```sh
curl -fsS http://127.0.0.1:8080/openapi/items-v2.json |
  jq '.paths["/api/2/items/{id}"].get | {operationId, summary, description, tags}'
```

```json
{
  "operationId": "ReadItemV2",
  "summary": "Read an item",
  "description": "Return the item identifier and API version.",
  "tags": ["Items"]
}
```

The generated path has a literal `2` where the descriptor had `{apiVersion}`.
Only `id` remains as a required integer path parameter. The GET declares a
200 response. In the full document the version 1 GET declares 200, 400 and 404,
matching the alternatives of its `Item` handler.

WebDemo’s `--openapi` argument exports the full document without starting a
listener. [OpenAPI generation and schema limits](/docs/neo-web.html#openapi-development)

### Follow a shared schema reference

WebDemo’s `POST /greetings/echo` accepts a `GreetingInput` and returns that
same object in a 200 response. To see the contract from a client’s perspective,
download the document and inspect the two JSON schemas:

```sh
curl -fsS http://127.0.0.1:8080/openapi/v1.json > openapi.json
jq '.paths["/greetings/echo"].post |
  [.requestBody.content["application/json"].schema,
   .responses["200"].content["application/json"].schema]' openapi.json
```

```json
[
  {"$ref": "#/components/schemas/GreetingInput"},
  {"$ref": "#/components/schemas/GreetingInput"}
]
```

Each reference points to the same definition inside this document.
`jq '.components.schemas.GreetingInput' openapi.json` shows an object with a
string property named `Name`. Send `{"Name":"Ada"}` as JSON and the response
contains the same JSON object.

### Read Result and Optional in a response body

The second echo endpoint, `POST /outcomes/echo`, uses the `OutcomeMessage`
component for both its JSON request and its 200 response. Its `Outcome` property
is a `Result<int, string>` and its `Note` property is an `Optional<string>`.
WebDemo registers the wire contracts for these types before building the app:

```raven
{{NEO_WEB_UNION_CONTRACTS}}
```

Run `jq '.components.schemas.OutcomeMessage.properties' openapi.json` to see
the alternatives each property accepts:

```json
{
  "Outcome": {"anyOf": [{"type": "integer", "format": "int32"}, {"type": "string"}]},
  "Note": {"anyOf": [{"type": "string"}, {"type": "null"}]}
}
```

| JSON sent and returned | Raven values |
| --- | --- |
| `{"Outcome":42,"Note":null}` | `Ok(42)` and `None` |
| `{"Outcome":"missing","Note":"retry"}` | `Failure("missing")` and `Some("retry")` |

Both requests receive HTTP 200: the endpoint successfully echoed the message.
The inner `Result` describes a value in that message. Its case determines the
JSON value of `Outcome`; the handler’s outer `Http.Ok<OutcomeMessage>`
determines the response status. [JSON union contracts](/docs/json.html#json-union-contracts-development)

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
